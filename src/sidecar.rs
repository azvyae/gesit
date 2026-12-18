//! Speech engines, and the optional router's model (`route.rs`) and
//! embedder (`embed.rs`), that run as
//! their own program beside Gesit: downloaded
//! once as the release build their makers publish, started on a port of the
//! loopback interface, and spoken to like any OpenAI-compatible speech
//! service. Nothing of them is linked into Gesit, so an engine costs
//! nothing until it is chosen.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};

use crate::os::Quiet;
use crate::stt::{Expect, download};

pub const GGUF_MAGIC: &[u8] = b"GGUF";
const GZIP_MAGIC: &[u8] = &[0x1f, 0x8b];
const ZIP_MAGIC: &[u8] = b"PK\x03\x04";
/// Loading a model takes a few seconds; a cold disk can make it many.
const START_TIMEOUT: Duration = Duration::from_secs(120);

/// A program's file name on this system.
pub fn program_name(name: &str) -> String {
    format!("{name}{}", std::env::consts::EXE_SUFFIX)
}

/// Half the processor for the model, the rest for everything else.
pub fn threads() -> usize {
    let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
    (cores / 2).clamp(1, 8)
}

fn free_port() -> Result<u16> {
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0))
        .context("could not find a free port for the server")?;
    Ok(listener.local_addr()?.port())
}

/// How an archive must begin, by its name.
fn archive_magic(name: &str) -> &'static [u8] {
    if name.ends_with(".zip") {
        ZIP_MAGIC
    } else {
        GZIP_MAGIC
    }
}

/// Finds `program` in `home` or a few directories below it: archives differ
/// in how deep they put it.
pub fn find_program(home: &Path, program: &str) -> Option<PathBuf> {
    fn search(dir: &Path, program: &str, depth: u8) -> Option<PathBuf> {
        let direct = dir.join(program);
        if direct.is_file() {
            return Some(direct);
        }
        if depth == 0 {
            return None;
        }
        let mut below: Vec<PathBuf> = std::fs::read_dir(dir)
            .ok()?
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.is_dir())
            .collect();
        below.sort();
        below.iter().find_map(|dir| search(dir, program, depth - 1))
    }
    search(home, program, 3)
}

/// Where Gesit keeps an engine's server: the ordinary build, and the build
/// for the graphics card where its makers publish that as another.
pub struct Homes {
    pub plain: PathBuf,
    pub gpu: Option<PathBuf>,
}

impl Homes {
    /// Where the build for the graphics card, or the ordinary one, goes.
    pub fn of(&self, gpu: bool) -> &Path {
        match (&self.gpu, gpu) {
            (Some(home), true) => home,
            _ => &self.plain,
        }
    }

    /// The program to run: Gesit's own copy, or one the user installed.
    /// For the graphics card only a build that can use it counts, so a
    /// missing one is offered as a download. Without it any build will do:
    /// the one for the graphics card also runs on the processor when told.
    pub fn program(&self, name: &str, gpu: bool) -> Option<PathBuf> {
        let file = program_name(name);
        let own = |home: &Path| find_program(home, &file);
        let installed = || crate::setup::which(name);
        if gpu {
            own(self.of(true)).or_else(installed)
        } else {
            own(&self.plain)
                .or_else(installed)
                .or_else(|| self.gpu.as_deref().and_then(own))
        }
    }
}

/// Downloads a release archive and unpacks it as `home`, which then holds
/// `program` somewhere inside. `sha256` is checked where the release is a
/// fixed one. An earlier copy is replaced only once the new one is whole.
pub async fn install_program(
    http: &reqwest::Client,
    url: &str,
    sha256: Option<&str>,
    home: &Path,
    program: &str,
    progress: &mut impl FnMut(u64, Option<u64>),
) -> Result<()> {
    let parent = home.parent().context("the engine has no directory")?;
    tokio::fs::create_dir_all(parent)
        .await
        .with_context(|| format!("could not create {}", parent.display()))?;
    let packed = home.with_extension("download");
    let expect = Expect {
        magic: archive_magic(url),
        sha256,
    };
    download(http, url, &packed, expect, progress).await?;

    let fresh = home.with_extension("unpacking");
    let _ = tokio::fs::remove_dir_all(&fresh).await;
    tokio::fs::create_dir_all(&fresh).await?;
    // The tar of Linux, macOS and Windows 10 or later all tell the kind
    // of archive by themselves, zip included on Windows.
    let unpacked = tokio::process::Command::new("tar")
        .arg("-xf")
        .arg(&packed)
        .arg("-C")
        .arg(&fresh)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .quiet()
        .status()
        .await
        .context("could not run tar to unpack the download")?;
    let _ = tokio::fs::remove_file(&packed).await;
    if !unpacked.success() || find_program(&fresh, program).is_none() {
        let _ = tokio::fs::remove_dir_all(&fresh).await;
        bail!("the download did not unpack into {program}");
    }
    let _ = tokio::fs::remove_dir_all(home).await;
    tokio::fs::rename(&fresh, home).await?;
    Ok(())
}

/// What Gesit writes down about the speech server it started: enough to
/// find it again, and to be sure it is the same program before using or
/// stopping it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Record {
    pub pid: u32,
    pub port: u16,
    pub program: String,
    /// The arguments it was started with, as they would read for port 0:
    /// which model, and where it runs.
    pub shape: Vec<String>,
}

impl Record {
    /// Where the record is kept: with Gesit's socket, in a directory only
    /// the user can reach and that a restart of the computer empties.
    pub fn path() -> PathBuf {
        crate::config::runtime_dir().join("speech-server.json")
    }

    fn load(path: &Path) -> Option<Self> {
        serde_json::from_slice(&std::fs::read(path).ok()?).ok()
    }

    fn save(&self, path: &Path) -> Result<()> {
        if let Some(dir) = path.parent() {
            crate::private::runtime_folder(dir)?;
        }
        crate::private::write(path, serde_json::to_vec(self)?)
    }

    /// It is the server `program` would be with these arguments.
    pub fn serves(&self, program: &Path, shape: &[String]) -> bool {
        self.program == program.to_string_lossy() && self.shape == shape
    }

    /// A process's command line is this server's: its program, on its
    /// port. A process number is used again once its process is gone, so
    /// nothing is stopped on the number alone.
    pub fn is_command_line(&self, line: &str) -> bool {
        let name = Path::new(&self.program)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        // Windows tells only the program's name.
        let port = format!("--port {}", self.port);
        !name.is_empty() && line.contains(&name) && (cfg!(windows) || line.contains(&port))
    }

    /// The process the record names is still that server.
    fn runs(&self) -> bool {
        command_line(self.pid).is_some_and(|line| self.is_command_line(&line))
    }
}

/// How a running process was started, as far as the system tells.
fn command_line(pid: u32) -> Option<String> {
    if cfg!(target_os = "linux") {
        let raw = std::fs::read(format!("/proc/{pid}/cmdline")).ok()?;
        let words: Vec<String> = raw
            .split(|byte| *byte == 0)
            .map(|word| String::from_utf8_lossy(word).into_owned())
            .collect();
        return Some(words.join(" ").trim().to_string());
    }
    let mut command = if cfg!(windows) {
        let mut command = std::process::Command::new("tasklist");
        command.args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"]);
        command
    } else {
        let mut command = std::process::Command::new("ps");
        command.args(["-p", &pid.to_string(), "-o", "args="]);
        command
    };
    let output = command.stdin(Stdio::null()).quiet().output().ok()?;
    let line = String::from_utf8_lossy(&output.stdout).trim().to_string();
    (!line.is_empty()).then_some(line)
}

/// Ends a process that is not Gesit's child, by its number.
fn end(pid: u32) {
    // 0 would be every process of this group, and 1 the system's first.
    if pid <= 1 {
        return;
    }
    let mut command = if cfg!(windows) {
        let mut command = std::process::Command::new("taskkill");
        command.args(["/PID", &pid.to_string(), "/F"]);
        command
    } else {
        let mut command = std::process::Command::new("kill");
        command.args(["-KILL", &pid.to_string()]);
        command
    };
    let _ = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .quiet()
        .status();
}

/// Stops the speech server the record names, if it still runs, and drops
/// the record. For a server nobody holds any more: one a Gesit that was
/// killed left behind, or one the settings no longer ask for. True when a
/// server was stopped.
pub fn reap() -> bool {
    reap_at(&Record::path())
}

/// The same for the server whose record is at `path`.
pub fn reap_at(path: &Path) -> bool {
    let Some(record) = Record::load(path) else {
        return false;
    };
    let ran = record.runs();
    if ran {
        end(record.pid);
    }
    let _ = std::fs::remove_file(path);
    ran
}

/// How a server shows that its model is loaded.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ready {
    /// `/health` answers with success, as llama.cpp's and CrispASR's do.
    Health,
    /// It turns a word into a vector. clap.cpp has no `/health`.
    Embeds,
}

impl Ready {
    async fn holds(self, http: &reqwest::Client, port: u16) -> bool {
        let asked = match self {
            Ready::Health => http
                .get(format!("http://127.0.0.1:{port}/health"))
                .timeout(Duration::from_secs(2)),
            Ready::Embeds => http
                .post(format!("http://127.0.0.1:{port}/v1/embeddings"))
                .json(&serde_json::json!({"input": ["ready"], "encoding_format": "float"}))
                // The first one is the slow one.
                .timeout(Duration::from_secs(10)),
        };
        asked
            .send()
            .await
            .is_ok_and(|response| response.status().is_success())
    }
}

/// A running speech server. It stops when this is dropped, unless it was
/// left for the next Gesit.
pub struct Server {
    /// The process, when this Gesit started it. None for a server that was
    /// running already and is used as it is.
    child: Option<tokio::process::Child>,
    pid: u32,
    port: u16,
    /// The model name sent with each request. The server holds one model
    /// and uses it whatever it is called.
    model: &'static str,
    /// Where its record is, for a server that may outlast this process.
    record: Option<PathBuf>,
    left: std::sync::atomic::AtomicBool,
}

impl Drop for Server {
    fn drop(&mut self) {
        if *self.left.get_mut() {
            return;
        }
        match &mut self.child {
            Some(child) => {
                let _ = child.start_kill();
            }
            None => {
                let known = self.record.as_deref().and_then(Record::load);
                if known.is_some_and(|record| record.pid == self.pid && record.runs()) {
                    end(self.pid);
                }
            }
        }
        // Only its own record: a newer server's is not this one's to drop.
        if let Some(path) = &self.record
            && Record::load(path).is_some_and(|record| record.pid == self.pid)
        {
            let _ = std::fs::remove_file(path);
        }
    }
}

impl Server {
    /// Starts `program` and waits until its `/health` says the model is
    /// loaded. `args` is given the port to listen on. `name` is what the
    /// engine is called in messages, `model` in requests, and `files` is
    /// where its downloads are.
    ///
    /// With `lasting` the server is written down, and one that is written
    /// down and running already is used instead of a second one: the model
    /// is in memory once, and a Gesit that starts over hears again at
    /// once. A server of another kind that was left running is stopped
    /// first. Without `lasting` it is this call's alone.
    pub async fn start(
        http: &reqwest::Client,
        program: &Path,
        args: impl Fn(u16) -> Vec<String>,
        names: (&str, &'static str),
        files: &Path,
        lasting: bool,
    ) -> Result<Self> {
        let record = lasting.then(Record::path);
        Self::start_at(http, program, args, names, files, record).await
    }

    /// `start`, with the record where the caller says, if anywhere.
    async fn start_at(
        http: &reqwest::Client,
        program: &Path,
        args: impl Fn(u16) -> Vec<String>,
        names: (&str, &'static str),
        files: &Path,
        record: Option<PathBuf>,
    ) -> Result<Self> {
        let server = Self::launch(http, program, args, names, files, record).await?;
        // The first request is the slow one. Spend it on silence.
        let _ = server
            .transcribe(http, &[0i16; crate::voice::SAMPLE_RATE as usize])
            .await;
        Ok(server)
    }

    /// Any server that says on `/health` when it is ready, and nothing asked
    /// of it yet. `record` is where it is written down, if anywhere: one file
    /// for each kind of server, since a file holds one.
    pub async fn launch(
        http: &reqwest::Client,
        program: &Path,
        args: impl Fn(u16) -> Vec<String>,
        names: (&str, &'static str),
        files: &Path,
        record: Option<PathBuf>,
    ) -> Result<Self> {
        Self::launch_until(http, program, args, names, files, record, Ready::Health).await
    }

    /// `launch`, for a server that shows in another way that it is ready.
    pub async fn launch_until(
        http: &reqwest::Client,
        program: &Path,
        args: impl Fn(u16) -> Vec<String>,
        (name, model): (&str, &'static str),
        files: &Path,
        record: Option<PathBuf>,
        ready: Ready,
    ) -> Result<Self> {
        if let Some(path) = &record
            && let Some(known) = Record::load(path)
        {
            if known.serves(program, &args(0))
                && known.runs()
                && ready.holds(http, known.port).await
            {
                crate::log!("the {name} server was running already: using it");
                return Ok(Self {
                    child: None,
                    pid: known.pid,
                    port: known.port,
                    model,
                    record,
                    left: false.into(),
                });
            }
            if reap_at(path) {
                crate::log!("stopped a server that was left running");
            }
        }

        let port = free_port()?;
        let mut command = tokio::process::Command::new(program);
        command
            .args(args(port))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .quiet();
        // Release builds keep their libraries beside the program. Windows
        // looks there by itself; the others have to be told.
        if let Some(home) = program.parent() {
            for variable in ["LD_LIBRARY_PATH", "DYLD_LIBRARY_PATH"] {
                let mut paths = vec![home.to_path_buf()];
                if let Some(existing) = std::env::var_os(variable) {
                    paths.extend(std::env::split_paths(&existing));
                }
                if let Ok(joined) = std::env::join_paths(paths) {
                    command.env(variable, joined);
                }
            }
        }
        let child = command
            .spawn()
            .with_context(|| format!("could not start {}", program.display()))?;
        let pid = child.id().unwrap_or_default();
        // From here on dropping it stops the program, also on the ways out
        // of this function.
        let mut server = Self {
            child: Some(child),
            pid,
            port,
            model,
            record,
            left: false.into(),
        };
        if let Some(path) = &server.record {
            let written = Record {
                pid,
                port,
                program: program.to_string_lossy().into_owned(),
                shape: args(0),
            };
            if let Err(e) = written.save(path) {
                // It still works; it just cannot be found again.
                crate::log!("{e:#}");
                server.record = None;
            }
        }

        let deadline = Instant::now() + START_TIMEOUT;
        loop {
            let ended = match &mut server.child {
                Some(child) => child.try_wait()?,
                None => None,
            };
            if let Some(status) = ended {
                bail!(
                    "the {name} server stopped as it started ({status}): it may be out of memory, or its files may be damaged; delete {} to download them again",
                    files.display()
                );
            }
            if ready.holds(http, port).await {
                break;
            }
            if Instant::now() > deadline {
                bail!("the {name} server did not get ready in time");
            }
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
        Ok(server)
    }

    /// Leaves the server running when this is dropped, for the Gesit that
    /// is about to start in this one's place. Only a server that is
    /// written down can be found again, so any other still stops.
    pub fn leave(&self) {
        if self.record.is_some() {
            self.left.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }

    pub fn base_url(&self) -> String {
        format!("http://127.0.0.1:{}/v1", self.port)
    }

    /// Turns 16 kHz mono audio into text, with nothing said about it: the
    /// language is the server's to work out. Qwen3-ASR is asked in its own
    /// way, in `qwen.rs`.
    pub async fn transcribe(&self, http: &reqwest::Client, samples: &[i16]) -> Result<String> {
        let base = self.base_url();
        let endpoint = crate::voice::Endpoint {
            base: &base,
            model: self.model,
            language: "",
            // Neither Parakeet nor Fun-ASR takes a hint.
            prompt: "",
            key: None,
        };
        endpoint.transcribe(http, samples).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_archive_is_checked_as_the_kind_its_name_says() {
        assert_eq!(
            archive_magic("https://x/llama-b1-bin-win-cpu-x64.zip"),
            ZIP_MAGIC
        );
        assert_eq!(
            archive_magic("https://x/crispasr-linux-x86_64.tar.gz"),
            GZIP_MAGIC
        );
    }

    #[test]
    fn the_program_is_found_however_deep_the_archive_put_it() {
        let home = std::env::temp_dir().join(format!("gesit-sidecar-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        let deep = home.join("llama-b1").join("bin");
        std::fs::create_dir_all(&deep).unwrap();
        assert_eq!(find_program(&home, "server"), None);
        std::fs::write(deep.join("server"), b"x").unwrap();
        assert_eq!(find_program(&home, "server"), Some(deep.join("server")));
        std::fs::write(home.join("server"), b"x").unwrap();
        assert_eq!(find_program(&home, "server"), Some(home.join("server")));
        assert_eq!(find_program(&home.join("missing"), "server"), None);
        std::fs::remove_dir_all(&home).unwrap();
    }

    #[test]
    fn the_build_for_the_graphics_card_is_kept_apart() {
        let root = std::env::temp_dir().join(format!("gesit-homes-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let homes = Homes {
            plain: root.join("plain"),
            gpu: Some(root.join("gpu")),
        };
        // A name no system has on its PATH.
        let (name, file) = (
            "gesit-test-no-such-server",
            program_name("gesit-test-no-such-server"),
        );
        assert_eq!(homes.of(false), root.join("plain"));
        assert_eq!(homes.of(true), root.join("gpu"));
        assert_eq!(homes.program(name, false), None);

        std::fs::create_dir_all(root.join("gpu")).unwrap();
        std::fs::write(root.join("gpu").join(&file), b"x").unwrap();
        // Its build also runs on the processor, so nothing more is fetched.
        assert_eq!(
            homes.program(name, true),
            Some(root.join("gpu").join(&file))
        );
        assert_eq!(
            homes.program(name, false),
            Some(root.join("gpu").join(&file))
        );

        std::fs::create_dir_all(root.join("plain")).unwrap();
        std::fs::write(root.join("plain").join(&file), b"x").unwrap();
        assert_eq!(
            homes.program(name, false),
            Some(root.join("plain").join(&file))
        );
        assert_eq!(
            homes.program(name, true),
            Some(root.join("gpu").join(&file))
        );

        // Where one build serves both, the ordinary one is not enough
        // reason to download again.
        let one = Homes {
            plain: root.join("plain"),
            gpu: None,
        };
        assert_eq!(one.of(true), root.join("plain"));
        assert_eq!(
            one.program(name, true),
            Some(root.join("plain").join(&file))
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_program_is_named_as_this_system_names_programs() {
        let name = program_name("crispasr");
        assert!(name.starts_with("crispasr"));
        assert_eq!(name.ends_with(".exe"), cfg!(windows));
    }

    fn record(pid: u32, port: u16) -> Record {
        Record {
            pid,
            port,
            program: "/opt/llama.cpp/llama-server".into(),
            shape: vec![
                "--model".into(),
                "/m/a.gguf".into(),
                "--port".into(),
                "0".into(),
            ],
        }
    }

    #[test]
    fn a_server_is_known_by_its_program_and_what_it_was_started_with() {
        let known = record(7, 4321);
        let program = Path::new("/opt/llama.cpp/llama-server");
        assert!(known.serves(program, &known.shape.clone()));
        // Another model, or another build of the program, is another server.
        let mut other = known.shape.clone();
        other[1] = "/m/b.gguf".into();
        assert!(!known.serves(program, &other));
        assert!(!known.serves(Path::new("/opt/vulkan/llama-server"), &known.shape.clone()));
    }

    #[test]
    #[cfg(not(windows))]
    fn a_process_number_alone_is_not_taken_for_the_server() {
        let known = record(7, 4321);
        assert!(known.is_command_line(
            "/opt/llama.cpp/llama-server --model /m/a.gguf --host 127.0.0.1 --port 4321"
        ));
        // The number went to something else, or to a server on another port.
        assert!(!known.is_command_line("/usr/bin/firefox --port 4321"));
        assert!(!known.is_command_line("/opt/llama.cpp/llama-server --port 9999"));
        assert!(!known.is_command_line(""));
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("gesit-sidecar-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_record_of_a_server_that_is_gone_is_only_dropped() {
        let dir = scratch("gone");
        let path = dir.join("speech-server.json");
        assert!(!reap_at(&path), "nothing written down");
        // This very process: alive, and no speech server. It must live.
        record(std::process::id(), 4321).save(&path).unwrap();
        assert_eq!(Record::load(&path), Some(record(std::process::id(), 4321)));
        assert!(!reap_at(&path));
        assert!(!path.exists());
        std::fs::write(&path, "not a record").unwrap();
        assert!(!reap_at(&path));
        let _ = std::fs::remove_dir_all(dir);
    }

    /// A process that reads as a speech server on `port` and does nothing
    /// but wait for input that never comes.
    #[cfg(unix)]
    fn stand_in(port: u16) -> std::process::Child {
        std::process::Command::new("sh")
            .args(stand_in_args(port))
            .stdin(Stdio::piped())
            .spawn()
            .unwrap()
    }

    #[cfg(unix)]
    fn stand_in_args(port: u16) -> Vec<String> {
        ["-c", "read wait", "sh", "--port", &port.to_string()]
            .map(String::from)
            .to_vec()
    }

    #[cfg(unix)]
    fn gone(child: &mut std::process::Child) -> bool {
        for _ in 0..100 {
            if child.try_wait().unwrap().is_some() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        false
    }

    #[test]
    #[cfg(unix)]
    fn a_server_left_behind_is_stopped() {
        let dir = scratch("left");
        let path = dir.join("speech-server.json");
        let mut child = stand_in(4242);
        let written = Record {
            pid: child.id(),
            port: 4242,
            program: "sh".into(),
            shape: stand_in_args(0),
        };
        written.save(&path).unwrap();
        // The program can take a moment to become what it was started as.
        for _ in 0..50 {
            if written.runs() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(reap_at(&path));
        assert!(gone(&mut child));
        assert!(!path.exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Answers every request with 200, as a healthy server's `/health`.
    #[cfg(unix)]
    async fn healthy_port() -> u16 {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
            .await
            .unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                tokio::spawn(async move {
                    let mut request = [0u8; 2048];
                    let _ = stream.read(&mut request).await;
                    let _ = stream
                        .write_all(
                            b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}",
                        )
                        .await;
                });
            }
        });
        port
    }

    #[tokio::test]
    #[cfg(unix)]
    async fn a_running_server_is_used_and_goes_when_gesit_closes() {
        let dir = scratch("used");
        let path = dir.join("speech-server.json");
        let http = crate::providers::http_client().unwrap();
        let port = healthy_port().await;
        let mut child = stand_in(port);
        let written = Record {
            pid: child.id(),
            port,
            program: "sh".into(),
            shape: stand_in_args(0),
        };
        written.save(&path).unwrap();
        for _ in 0..50 {
            if written.runs() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }

        let start = || {
            Server::start_at(
                &http,
                Path::new("sh"),
                stand_in_args,
                ("Stand-in", "stand-in"),
                &dir,
                Some(path.clone()),
            )
        };
        // Starting over: the server is taken as it is, no second one, and
        // left for the next Gesit.
        let server = start().await.unwrap();
        assert!(server.child.is_none(), "a second server was started");
        assert_eq!((server.pid, server.port), (child.id(), port));
        server.leave();
        drop(server);
        assert!(written.runs() && path.exists());

        // Closing: it goes with Gesit, and so does its record.
        let server = start().await.unwrap();
        assert!(server.child.is_none());
        drop(server);
        assert!(gone(&mut child));
        assert!(!path.exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[tokio::test]
    #[cfg(unix)]
    async fn a_server_of_another_kind_is_replaced_and_its_own_stops_with_it() {
        let dir = scratch("replaced");
        let path = dir.join("speech-server.json");
        let http = crate::providers::http_client().unwrap();
        let port = healthy_port().await;
        // Left running with another model.
        let mut old = stand_in(port);
        let written = Record {
            pid: old.id(),
            port,
            program: "sh".into(),
            shape: vec!["another".into(), "model".into()],
        };
        written.save(&path).unwrap();
        for _ in 0..50 {
            if written.runs() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        // The new one ends at once (it has nothing to wait for), so
        // starting fails; what matters is what is left running after.
        let started = tokio::time::timeout(
            Duration::from_secs(2),
            Server::start_at(
                &http,
                Path::new("sh"),
                stand_in_args,
                ("Stand-in", "stand-in"),
                &dir,
                Some(path.clone()),
            ),
        )
        .await;
        assert!(!matches!(started, Ok(Ok(_))), "it cannot have started");
        assert!(gone(&mut old), "the server of another kind was kept");
        // Given up on: its process is stopped and its record dropped.
        for _ in 0..100 {
            if !path.exists() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert!(!path.exists());
        let _ = std::fs::remove_dir_all(dir);
    }
}

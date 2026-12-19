//! The embedder: Gesit's decision step, on this computer, which compares
//! the sound of what was said with the commands at hand. An embedding model
//! turns the recording into a vector, and each command into one made from a
//! sentence about it; a command is named when its vector is close enough
//! and clearly ahead of the next one. Everything else is left to the user's
//! own AI. It never writes and never drops talk.
//!
//! It is downloaded the first time it is needed; until it is here and
//! running, and whenever it fails, everything goes to the user's AI.
//!
//! Two runners, each a server on the loopback interface (`sidecar.rs`):
//! clap.cpp for LAION's CLAP2 models, one fixed release with checksums, and
//! llama.cpp's server (`llama.rs`) for Google's EmbeddingGemma 2. The build
//! for the graphics card is always tried, and the processor works where the
//! card cannot be used.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use futures_util::future::BoxFuture;
use serde_json::{Value, json};

use crate::config::{self, Routing};
use crate::llama;
use crate::route::{Attached, Decision, Route, RouteState, Router, offered};
use crate::sidecar::{self, GGUF_MAGIC, Ready, Server};
use crate::stt::{Expect, download};

/// What `router.embedder` is when nothing is written.
pub const DEFAULT: &str = "clap2-xs";

/// How long the first questions may take, which are asked before anybody
/// waits.
const WARM_UP: Duration = Duration::from_secs(60);
/// The most command sentences kept with their vectors. Past it they are all
/// asked for again.
const MOST_ANCHORS: usize = 256;

// The wording of the sentences and the limits below were measured together,
// on the same 40 recordings. Measure again when either changes.

/// How CLAP2 is told of a command.
const CLAP_ANCHOR: &str = "A person says \"{}\".";
/// How EmbeddingGemma 2 is told of a command.
const GEMMA_ANCHOR: &str = "A person says the voice command \"{}\"";
/// From what similarity a command is run, and by how much it has to lead the
/// next one.
const CLAP_SOUND: Limits = Limits {
    least: 0.25,
    margin: 0.02,
};
const GEMMA_SOUND: Limits = Limits {
    least: 0.70,
    margin: 0.02,
};
/// EmbeddingGemma 2 on the words, where there is no recording.
const GEMMA_WORDS: Limits = Limits {
    least: 0.71,
    margin: 0.0,
};
/// CLAP2 on the words. A first guess, not measured: EmbeddingGemma 2's limit
/// on the words (0.71) scaled to CLAP2's lower similarities (0.25 against
/// 0.70 on the sound) comes to about 0.25. A little above that, and with the
/// lead its sound needs, since its numbers lie closer together. Measure with
/// `gesit route "<words>" --commands ...` before trusting it.
const CLAP_WORDS: Limits = Limits {
    least: 0.26,
    margin: 0.02,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    /// The similarity the best command must have.
    pub least: f32,
    /// How far ahead of the second one it must be.
    pub margin: f32,
}

// --- What can be downloaded -----------------------------------------------------

/// One fixed file: where it is, its size and checksum.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct File {
    pub name: &'static str,
    pub url: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
}

const CLAP_XXS: File = File {
    name: "clap2-xxs-audioxl-s1B-f16.gguf",
    url: "https://huggingface.co/gorse-io/clap2-xxs-audioxl-s1B-GGUF/resolve/10af08b48a52f1d884b4910dfd1b847999efab6d/clap2-xxs-audioxl-s1B-f16.gguf",
    bytes: 56_267_296,
    sha256: "b822b43af42161f82e01eb6ce3aef194ce63e31afeda4d0feb8698f7724d9e3c",
};
const CLAP_XS: File = File {
    name: "clap2-xs-audioxl-s1B-f16.gguf",
    url: "https://huggingface.co/gorse-io/clap2-xs-audioxl-s1B-GGUF/resolve/247778b9a2673a1953016a0429e3f7469539ddc1/clap2-xs-audioxl-s1B-f16.gguf",
    bytes: 98_337_632,
    sha256: "60e2465c6eef30a17470d07a0d9148cc76f978417e75a534f884ef0b1fe5883f",
};
const CLAP_SMALL: File = File {
    name: "clap2-small-audioxl-s1B-f16.gguf",
    url: "https://huggingface.co/gorse-io/clap2-small-audioxl-s1B-GGUF/resolve/4db7921a8e680d13d1982be04e145b502e0f90a8/clap2-small-audioxl-s1B-f16.gguf",
    bytes: 209_595_040,
    sha256: "6036e0fb4675acfa34b55432537622379876b19bc4537ef4499c58cc4cde0cb5",
};
const CLAP_MEDIUM: File = File {
    name: "clap2-medium-audioxl-s1B-f16.gguf",
    url: "https://huggingface.co/gorse-io/clap2-medium-audioxl-s1B-GGUF/resolve/565002d017872ed5a3872411ec41280d129d4844/clap2-medium-audioxl-s1B-f16.gguf",
    bytes: 307_387_296,
    sha256: "35cdf000f1788f2d7c413674dd8e416e8991dcc926c30706f39980cf572125ea",
};
const GEMMA: [File; 2] = [
    File {
        name: "embeddinggemma-2-Q8_0.gguf",
        url: "https://huggingface.co/ggml-org/embeddinggemma-2-GGUF/resolve/6ea3e3a309d12a4779cfda98b8c19800d2d5da71/embeddinggemma-2-Q8_0.gguf",
        bytes: 309_855_456,
        sha256: "2188ac1deca4b77dffefd603c2776a9d76d9d74ec01841392982ebb840b09135",
    },
    File {
        name: "mmproj-embeddinggemma-2-Q8_0.gguf",
        url: "https://huggingface.co/ggml-org/embeddinggemma-2-GGUF/resolve/6ea3e3a309d12a4779cfda98b8c19800d2d5da71/mmproj-embeddinggemma-2-Q8_0.gguf",
        bytes: 554_821_056,
        sha256: "0531309472a6bc6f4b146c3736eee7795ec9db1903c25490d3c937490cef6dd8",
    },
];

/// clap.cpp, one fixed release: one program for each system.
const CLAP_RELEASE: &str = "https://github.com/gorse-io/clap.cpp/releases/download/v0.1.2";
pub const RUNNER_TITLE: &str = "clap.cpp v0.1.2 (Apache 2.0)";

/// How a program of each system begins.
const ELF: &[u8] = b"\x7fELF";
const MACH_O: &[u8] = &[0xcf, 0xfa, 0xed, 0xfe];
const PE: &[u8] = b"MZ";

/// One build of clap.cpp.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Runner {
    pub name: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
    magic: &'static [u8],
}

/// The build of clap.cpp for this system and processor, for the graphics
/// card or not. None where its makers publish none.
pub fn runner(os: &str, arch: &str, gpu: bool) -> Option<Runner> {
    let (name, bytes, sha256, magic) = match (os, arch, gpu) {
        ("linux", "x86_64", false) => (
            "clap-linux-amd64-cpu",
            6_346_176,
            "2fc4aebbb079e237c517f3b7b8d131015fa9bc3b82e2921f8bfea6d7911a5eb3",
            ELF,
        ),
        ("linux", "x86_64", true) => (
            "clap-linux-amd64-vulkan",
            39_220_336,
            "750d0158beb4c01e80d6aa6012e1f888b1dc4f4327c09a03d343ea421e14f648",
            ELF,
        ),
        ("linux", "aarch64", false) => (
            "clap-linux-arm64-cpu",
            5_711_952,
            "32f9aa95bf25502873aa0f19012331b3bedd6507b5a7f9205d42ec0be947b165",
            ELF,
        ),
        ("linux", "aarch64", true) => (
            "clap-linux-arm64-vulkan",
            38_530_120,
            "7aae4ce67d3526e0b9778751a131263150396e57baacd6cbc10020ec828f0862",
            ELF,
        ),
        // One build, which knows Metal.
        ("macos", "aarch64", _) => (
            "clap-macos-arm64",
            10_879_912,
            "3f8e86e37528651f6b4f2386f95f20eae15dba5e6671227b0cb17cb2b676df19",
            MACH_O,
        ),
        ("windows", "x86_64", false) => (
            "clap-windows-amd64-cpu.exe",
            4_437_504,
            "ac9ead86ecdfdbd56a389319bc901404a84c90fa88f7a6ab3cddd2bb954b6fe5",
            PE,
        ),
        ("windows", "x86_64", true) => (
            "clap-windows-amd64-vulkan.exe",
            45_916_672,
            "22bffae35a503e5d117e69d0b1f4ab7430d727adfea0c22b5f7f11203be7f153",
            PE,
        ),
        // No build for the graphics card here.
        ("windows", "aarch64", _) => (
            "clap-windows-arm64-cpu.exe",
            4_488_704,
            "79e74e95917e67341300b7a1dc38f5143afaca379e46d60588049df0c2df29e1",
            PE,
        ),
        _ => return None,
    };
    Some(Runner {
        name,
        bytes,
        sha256,
        magic,
    })
}

fn here(gpu: bool) -> Result<Runner> {
    let (os, arch) = (std::env::consts::OS, std::env::consts::ARCH);
    runner(os, arch, gpu).context("there is no build of clap.cpp for this system")
}

/// The embedding models on offer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Embedder {
    Clap2Xxs,
    Clap2Xs,
    Clap2Small,
    Clap2Medium,
    Gemma2,
}

impl Embedder {
    pub const ALL: [Embedder; 5] = [
        Embedder::Clap2Xxs,
        Embedder::Clap2Xs,
        Embedder::Clap2Small,
        Embedder::Clap2Medium,
        Embedder::Gemma2,
    ];

    /// The one `router.embedder` names. Any other name is refused, with the
    /// list of those there are.
    pub fn named(name: &str) -> Result<Self> {
        let name = name.trim();
        match Self::ALL
            .into_iter()
            .find(|one| one.name().eq_ignore_ascii_case(name))
        {
            Some(one) => Ok(one),
            None => {
                let known: Vec<&str> = Self::ALL.iter().map(|one| one.name()).collect();
                bail!(
                    "router.embedder \"{name}\" is not one of {}",
                    known.join(", ")
                )
            }
        }
    }

    /// How the settings file writes it.
    pub fn name(self) -> &'static str {
        match self {
            Embedder::Clap2Xxs => "clap2-xxs",
            Embedder::Clap2Xs => "clap2-xs",
            Embedder::Clap2Small => "clap2-small",
            Embedder::Clap2Medium => "clap2-medium",
            Embedder::Gemma2 => "embeddinggemma-2",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Embedder::Clap2Xxs => "CLAP2 XXS",
            Embedder::Clap2Xs => "CLAP2 XS",
            Embedder::Clap2Small => "CLAP2 Small",
            Embedder::Clap2Medium => "CLAP2 Medium",
            Embedder::Gemma2 => "EmbeddingGemma 2",
        }
    }

    /// One line beside its name.
    pub fn note(self) -> &'static str {
        match self {
            Embedder::Clap2Xxs => "27M, the quickest, English commands",
            Embedder::Clap2Xs => "48M, English commands",
            Embedder::Clap2Small => "104M, English commands",
            Embedder::Clap2Medium => "153M, English commands",
            Embedder::Gemma2 => "740M, slower, many languages, best with the graphics card",
        }
    }

    /// Who made it, and its licence.
    pub fn licence(self) -> &'static str {
        if self.is_clap() {
            "by LAION, Apache 2.0; its text side knows English only"
        } else {
            "by Google, Apache 2.0"
        }
    }

    pub fn licence_url(self) -> &'static str {
        match self {
            Embedder::Clap2Xxs => "https://huggingface.co/laion/clap2-xxs-audioxl-s1B",
            Embedder::Clap2Xs => "https://huggingface.co/laion/clap2-xs-audioxl-s1B",
            Embedder::Clap2Small => "https://huggingface.co/laion/clap2-small-audioxl-s1B",
            Embedder::Clap2Medium => "https://huggingface.co/laion/clap2-medium-audioxl-s1B",
            Embedder::Gemma2 => "https://huggingface.co/google/embeddinggemma-2",
        }
    }

    pub fn is_clap(self) -> bool {
        self != Embedder::Gemma2
    }

    /// Its files: the model, and for EmbeddingGemma 2 the part that hears.
    pub fn files(self) -> &'static [File] {
        match self {
            Embedder::Clap2Xxs => std::slice::from_ref(&CLAP_XXS),
            Embedder::Clap2Xs => std::slice::from_ref(&CLAP_XS),
            Embedder::Clap2Small => std::slice::from_ref(&CLAP_SMALL),
            Embedder::Clap2Medium => std::slice::from_ref(&CLAP_MEDIUM),
            Embedder::Gemma2 => &GEMMA,
        }
    }

    /// The sentence a command is turned into.
    fn anchor(self, command: &str) -> String {
        let form = if self.is_clap() {
            CLAP_ANCHOR
        } else {
            GEMMA_ANCHOR
        };
        form.replacen("{}", command, 1)
    }

    /// The limits for a recording, or for the words where there is none.
    /// Every embedder has both; CLAP2's for the words are a guess
    /// ([`CLAP_WORDS`]).
    fn limits(self, sound: bool) -> Option<Limits> {
        match (self.is_clap(), sound) {
            (true, true) => Some(CLAP_SOUND),
            (true, false) => Some(CLAP_WORDS),
            (false, true) => Some(GEMMA_SOUND),
            (false, false) => Some(GEMMA_WORDS),
        }
    }
}

fn dir() -> PathBuf {
    config::data_dir().join("embed")
}

/// Where a file of this embedder is, or goes.
fn file_path(file: &File) -> PathBuf {
    dir().join(file.name)
}

/// The program that runs it, where it is here. On the processor clap.cpp's
/// build for the graphics card will do when the other is missing: it is told
/// which device to use.
fn runner_path(embedder: Embedder, gpu: bool) -> Option<(PathBuf, bool)> {
    if !embedder.is_clap() {
        return llama::server_path(gpu).map(|path| (path, gpu));
    }
    let own = |gpu: bool| {
        let path = dir().join(here(gpu).ok()?.name);
        path.is_file().then_some((path, gpu))
    };
    if gpu {
        own(true)
    } else {
        own(false).or_else(|| own(true))
    }
}

pub fn has_model(embedder: Embedder) -> bool {
    embedder
        .files()
        .iter()
        .all(|file| file_path(file).is_file())
}

pub fn has_runner(embedder: Embedder) -> bool {
    runner_path(embedder, false).is_some()
}

/// The bytes `gesit setup --embedder` still has to download.
pub fn missing_bytes(embedder: Embedder, gpu: bool) -> u64 {
    let mut bytes = runner_bytes(embedder, gpu);
    for file in embedder.files() {
        if !file_path(file).is_file() {
            bytes += file.bytes;
        }
    }
    bytes
}

fn runner_bytes(embedder: Embedder, gpu: bool) -> u64 {
    if embedder.is_clap() {
        match here(gpu) {
            Ok(build) if !dir().join(build.name).is_file() => build.bytes,
            _ => 0,
        }
    } else if llama::server_path(gpu).is_none() {
        llama::server_bytes(gpu)
    } else {
        0
    }
}

/// Downloads what the embedder needs that is not here. `progress` gets the
/// bytes so far and the total.
pub async fn install(
    http: &reqwest::Client,
    embedder: Embedder,
    gpu: bool,
    mut progress: impl FnMut(u64, u64),
) -> Result<()> {
    let total = missing_bytes(embedder, gpu);
    let mut before = 0;
    let size = runner_bytes(embedder, gpu);
    if size > 0 {
        if embedder.is_clap() {
            let build = here(gpu)?;
            let path = dir().join(build.name);
            download(
                http,
                &format!("{CLAP_RELEASE}/{}", build.name),
                &path,
                Expect::exactly(build.magic, build.sha256),
                |done, _| progress(done.min(total), total),
            )
            .await
            .with_context(|| format!("could not download {}", build.name))?;
            runnable(&path)?;
        } else {
            llama::install_server(http, gpu, &mut |done, _| progress(done.min(size), total))
                .await?;
        }
        before = size;
    }
    for file in embedder.files() {
        let path = file_path(file);
        if path.is_file() {
            continue;
        }
        download(
            http,
            file.url,
            &path,
            Expect::exactly(GGUF_MAGIC, file.sha256),
            |done, _| progress((before + done).min(total), total),
        )
        .await
        .with_context(|| format!("could not download {}", file.name))?;
        before += file.bytes;
    }
    Ok(())
}

/// Downloads what the embedder lacks, the first time it is needed: the
/// build for the graphics card, which runs on the processor too, and where
/// that cannot be had, the processor's.
async fn fetch(http: &reqwest::Client, embedder: Embedder) -> Result<()> {
    let missing = missing_bytes(embedder, true);
    if missing == 0 {
        return Ok(());
    }
    log!(
        "downloading {} ({} MB)",
        embedder.title(),
        missing.div_ceil(1_000_000)
    );
    let Err(e) = install(http, embedder, true, |_, _| {}).await else {
        return Ok(());
    };
    if has_model(embedder) && has_runner(embedder) {
        log!("the embedder's build for the graphics card was not downloaded: {e:#}");
        return Ok(());
    }
    log!(
        "the embedder's build for the graphics card was not downloaded, the processor's is tried: {e:#}"
    );
    install(http, embedder, false, |_, _| {}).await
}

/// A downloaded program may be run.
fn runnable(path: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))
            .with_context(|| format!("could not make {} runnable", path.display()))?;
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

// --- The server -----------------------------------------------------------------

/// What clap.cpp is started with. `gpu` lets it pick the device.
fn clap_args(model: &Path, port: u16, threads: usize, gpu: bool) -> Vec<String> {
    [
        "serve",
        "--model",
        &model.to_string_lossy(),
        // Only this machine may talk to it.
        "--host",
        "127.0.0.1",
        "--port",
        &port.to_string(),
        "--threads",
        &threads.to_string(),
        "--device",
        if gpu { "auto" } else { "cpu" },
    ]
    .iter()
    .map(|arg| arg.to_string())
    .collect()
}

/// What llama.cpp's server is started with for EmbeddingGemma 2.
fn gemma_args(model: &Path, projector: &Path, port: u16, threads: usize, gpu: bool) -> Vec<String> {
    let mut args: Vec<String> = [
        "--model",
        &model.to_string_lossy(),
        "--mmproj",
        &projector.to_string_lossy(),
        "--embedding",
        "--host",
        "127.0.0.1",
        "--port",
        &port.to_string(),
        "--threads",
        &threads.to_string(),
        "--gpu-layers",
        if gpu { "all" } else { "0" },
    ]
    .iter()
    .map(|arg| arg.to_string())
    .collect();
    if !gpu {
        args.push("--no-mmproj-offload".into());
    }
    args
}

/// Where the embedder's server is written down, apart from the others.
pub fn record_path() -> PathBuf {
    config::runtime_dir().join("embed-server.json")
}

/// Stops an embedder's server that nobody holds any more.
pub fn reap() -> bool {
    sidecar::reap_at(&record_path())
}

async fn start_server(
    http: &reqwest::Client,
    embedder: Embedder,
    gpu: bool,
    record: Option<PathBuf>,
) -> Result<Server> {
    let (program, on_card) = runner_path(embedder, gpu).with_context(|| {
        let build = if gpu {
            "build for the graphics card"
        } else {
            "program"
        };
        format!(
            "the {build} that runs {} is not here: run `gesit setup --embedder`",
            embedder.title()
        )
    })?;
    // A build for the graphics card that stands in for the other is told
    // to keep to the processor.
    let gpu = gpu && on_card;
    let files = embedder.files();
    let model = file_path(&files[0]);
    let threads = sidecar::threads();
    if embedder.is_clap() {
        let args = |port| clap_args(&model, port, threads, gpu);
        let names = ("embedding", "embed");
        Server::launch_until(http, &program, args, names, &dir(), record, Ready::Embeds).await
    } else {
        let projector = file_path(&files[1]);
        let args = |port| gemma_args(&model, &projector, port, threads, gpu);
        Server::launch(http, &program, args, ("embedding", "embed"), &dir(), record).await
    }
}

// --- Requests -------------------------------------------------------------------

fn clap_text(sentences: &[String]) -> Value {
    json!({"input": sentences, "encoding_format": "float"})
}

/// A whole WAV file, in base64 without a `data:` prefix.
fn clap_sound(wav: &str) -> Value {
    json!({
        "input": [{"content": [{"type": "input_audio", "input_audio": {"data": wav}}]}],
        "encoding_format": "float",
    })
}

fn gemma_text(sentences: &[String]) -> Value {
    json!({"input": sentences})
}

/// `marker` stands where the recording goes, as the server's `/props` says.
fn gemma_sound(marker: &str, wav: &str) -> Value {
    json!({"input": {"prompt_string": marker, "multimodal_data": [wav]}})
}

/// The vectors in an answer, in the order they were asked for, each of
/// length one.
fn vectors(reply: &Value, wanted: usize) -> Option<Vec<Vec<f32>>> {
    let data = reply["data"].as_array()?;
    if data.len() != wanted {
        return None;
    }
    let mut found: Vec<(u64, Vec<f32>)> = Vec::with_capacity(data.len());
    for (at, item) in data.iter().enumerate() {
        let index = item["index"].as_u64().unwrap_or(at as u64);
        let numbers = item["embedding"].as_array()?;
        let vector: Option<Vec<f32>> = numbers
            .iter()
            .map(|n| n.as_f64().map(|n| n as f32))
            .collect();
        found.push((index, unit(vector?)?));
    }
    found.sort_by_key(|(index, _)| *index);
    Some(found.into_iter().map(|(_, vector)| vector).collect())
}

/// The vector scaled to length one. None for one that has no direction.
fn unit(mut vector: Vec<f32>) -> Option<Vec<f32>> {
    let length = vector.iter().map(|x| x * x).sum::<f32>().sqrt();
    if vector.is_empty() || !length.is_normal() {
        return None;
    }
    vector.iter_mut().for_each(|x| *x /= length);
    Some(vector)
}

fn similarity(one: &[f32], other: &[f32]) -> f32 {
    one.iter().zip(other).map(|(a, b)| a * b).sum()
}

/// What the similarities come to: the best command when it is close enough
/// and, with more than one at hand, clearly ahead of the second.
pub fn matched(scores: &[(String, f32)], limits: Limits) -> Decision {
    let mut ranked: Vec<&(String, f32)> = scores.iter().collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
    let Some((best, score)) = ranked.first().map(|(c, s)| (c, *s)) else {
        return Decision {
            route: Route::Think,
            confidence: 0.0,
        };
    };
    let ahead = ranked
        .get(1)
        .is_none_or(|(_, second)| score - second >= limits.margin);
    let confidence = score.clamp(0.0, 1.0);
    let route = if score >= limits.least && ahead {
        Route::Direct(best.clone())
    } else {
        Route::Think
    };
    Decision { route, confidence }
}

/// The similarity of what was said with each command, best first, and the
/// limits that hold for it.
pub struct Scores {
    pub ranked: Vec<(String, f32)>,
    pub limits: Limits,
}

/// Asks the server at `base` (without `/v1`) for `wanted` vectors.
async fn post(
    http: &reqwest::Client,
    base: &str,
    body: Value,
    wanted: usize,
) -> Result<Vec<Vec<f32>>> {
    let response = http
        .post(format!("{base}/v1/embeddings"))
        .json(&body)
        .send()
        .await
        .context("its server could not be reached")?;
    // What else a server says may repeat what was asked: not for the log.
    let status = response.status();
    if !status.is_success() {
        bail!("its server answered {status}");
    }
    let reply: Value = response
        .json()
        .await
        .context("its answer was not readable")?;
    vectors(&reply, wanted).context("its answer had no usable vectors")
}

/// An embedding model on this computer.
pub struct Embed {
    http: reqwest::Client,
    /// The server, without `/v1`.
    base: String,
    embedder: Embedder,
    /// Where llama.cpp's server wants the recording in a prompt.
    marker: String,
    /// The vector of each command sentence asked for so far. Shared with the
    /// request that makes them, which is finished also when the question it
    /// was for ran out of time: else a slow first question would be asked
    /// again, and run out of time again, every time.
    anchors: Arc<Mutex<HashMap<String, Arc<Vec<f32>>>>>,
    /// Stops with this.
    _server: Option<Server>,
}

impl Embed {
    /// Downloads what is not here yet, starts the server, on the graphics
    /// card first, and has it embed a sentence and a moment of silence: the
    /// first of each is the slow one.
    pub async fn open(
        config: &Routing,
        http: &reqwest::Client,
        record: Option<PathBuf>,
    ) -> Result<Self> {
        let embedder = Embedder::named(&config.embedder)?;
        fetch(http, embedder)
            .await
            .with_context(|| format!("{} could not be downloaded", embedder.title()))?;
        let server = match start_server(http, embedder, true, record.clone()).await {
            Ok(server) => server,
            Err(e) => {
                log!("the embedder does not run on the graphics card: {e:#}");
                start_server(http, embedder, false, record).await?
            }
        };
        let base = server.base_url();
        let base = base.trim_end_matches("/v1").to_string();
        let mut embed = Self {
            http: http.clone(),
            base,
            embedder,
            marker: String::new(),
            anchors: Arc::default(),
            _server: Some(server),
        };
        tokio::time::timeout(WARM_UP, embed.warm_up())
            .await
            .context("the embedder does not answer")?
            .context("the embedder cannot be used")?;
        Ok(embed)
    }

    async fn warm_up(&mut self) -> Result<()> {
        if !self.embedder.is_clap() {
            let props: Value = self
                .http
                .get(format!("{}/props", self.base))
                .send()
                .await
                .context("its server could not be reached")?
                .json()
                .await
                .context("its server did not say how it takes a recording")?;
            self.marker = props["media_marker"]
                .as_str()
                .filter(|marker| !marker.is_empty())
                .context("its server takes no recordings")?
                .to_string();
        }
        self.post(self.text_body(&["ready".to_string()]), 1).await?;
        let silence = Attached::new(crate::voice::wav(
            &[0i16; crate::voice::SAMPLE_RATE as usize / 2],
        ));
        self.post(self.sound_body(&silence), 1).await?;
        Ok(())
    }

    fn text_body(&self, sentences: &[String]) -> Value {
        if self.embedder.is_clap() {
            clap_text(sentences)
        } else {
            gemma_text(sentences)
        }
    }

    fn sound_body(&self, audio: &Attached) -> Value {
        let wav = audio.base64();
        if self.embedder.is_clap() {
            clap_sound(&wav)
        } else {
            gemma_sound(&self.marker, &wav)
        }
    }

    async fn post(&self, body: Value, wanted: usize) -> Result<Vec<Vec<f32>>> {
        post(&self.http, &self.base, body, wanted).await
    }

    /// The vectors of these commands' sentences: those asked for before, and
    /// the others in one request.
    async fn anchors(&self, commands: &[String]) -> Result<Vec<Arc<Vec<f32>>>> {
        let sentences: Vec<String> = commands
            .iter()
            .map(|command| self.embedder.anchor(command))
            .collect();
        let missing: Vec<String> = {
            let known = self.anchors.lock().unwrap();
            let mut missing: Vec<String> = Vec::new();
            for sentence in &sentences {
                if !known.contains_key(sentence) && !missing.contains(sentence) {
                    missing.push(sentence.clone());
                }
            }
            missing
        };
        if !missing.is_empty() {
            let (http, base) = (self.http.clone(), self.base.clone());
            let (body, known) = (self.text_body(&missing), self.anchors.clone());
            let making = tokio::spawn(async move {
                let made = post(&http, &base, body, missing.len()).await?;
                let mut known = known.lock().unwrap();
                if known.len() + missing.len() > MOST_ANCHORS {
                    known.clear();
                }
                for (sentence, vector) in missing.into_iter().zip(made) {
                    known.insert(sentence, Arc::new(vector));
                }
                anyhow::Ok(())
            });
            making
                .await
                .context("the command vectors were not made")??;
        }
        let known = self.anchors.lock().unwrap();
        sentences
            .iter()
            .map(|sentence| known.get(sentence).cloned())
            .collect::<Option<Vec<_>>>()
            .context("a command's vector went missing")
    }

    /// How close what was said is to each command. None where there is
    /// nothing to compare: no command, or neither a recording nor words this
    /// model can go by.
    pub async fn scores(&self, state: &RouteState) -> Result<Option<Scores>> {
        let commands = offered(state);
        let words = state.transcript.trim();
        let limits = self.embedder.limits(state.audio.is_some());
        let Some(limits) = limits.filter(|_| !commands.is_empty()) else {
            return Ok(None);
        };
        let body = match &state.audio {
            Some(audio) => self.sound_body(audio),
            None if words.is_empty() => return Ok(None),
            None => self.text_body(&[words.to_string()]),
        };
        let anchors = self.anchors(&commands).await?;
        let said = self.post(body, 1).await?.remove(0);
        if anchors.iter().any(|anchor| anchor.len() != said.len()) {
            bail!("its vectors differ in size");
        }
        let mut ranked: Vec<(String, f32)> = commands
            .into_iter()
            .zip(&anchors)
            .map(|(command, anchor)| (command, similarity(anchor, &said)))
            .collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
        Ok(Some(Scores { ranked, limits }))
    }

    async fn ask(&self, state: &RouteState) -> Result<Decision> {
        Ok(match self.scores(state).await? {
            Some(scores) => matched(&scores.ranked, scores.limits),
            None => Decision {
                route: Route::Think,
                confidence: 0.0,
            },
        })
    }
}

impl Router for Embed {
    fn decide<'a>(&'a self, state: &'a RouteState) -> BoxFuture<'a, Result<Decision>> {
        Box::pin(self.ask(state))
    }

    /// It holds the similarity against limits of its own.
    fn is_sure(&self) -> bool {
        true
    }

    fn hears(&self) -> bool {
        true
    }
}

/// `gesit route`: asks the embedder named in the settings about a
/// recording, or about words where there is none, and prints what it would
/// do. Nothing is carried out.
pub fn command(file: Option<&Path>, state: RouteState) -> Result<()> {
    let config = config::Config::load()?.router;
    let audio = match file {
        Some(file) => {
            let wav = std::fs::read(file)
                .with_context(|| format!("could not read {}", file.display()))?;
            if !wav.starts_with(b"RIFF") {
                bail!("{} is not a WAV file", file.display());
            }
            Some(Attached::new(wav))
        }
        None => None,
    };
    let state = RouteState { audio, ..state };
    let http = crate::providers::http_client()?;
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()?
        .block_on(async {
            let loading = Instant::now();
            let embed = Embed::open(&config, &http, None).await?;
            eprintln!(
                "embedder: {}, ready after {} ms",
                embed.embedder.name(),
                loading.elapsed().as_millis()
            );
            let commands = offered(&state);
            if commands.is_empty() {
                println!("no commands at hand: think");
                return Ok(());
            }
            let started = Instant::now();
            embed.anchors(&commands).await?;
            eprintln!(
                "{} commands made into vectors in {} ms",
                commands.len(),
                started.elapsed().as_millis()
            );
            let started = Instant::now();
            let scores = embed
                .scores(&state)
                .await?
                .context("nothing to compare: give it words, or a recording with --sound")?;
            let ms = started.elapsed().as_millis();
            for (command, score) in scores.ranked.iter().take(2) {
                println!("  {command}: similarity {score:.3}");
            }
            let decision = matched(&scores.ranked, scores.limits);
            let route = match &decision.route {
                Route::Direct(command) => format!("direct \"{command}\""),
                other => other.name().to_string(),
            };
            println!(
                "{route}, similarity {:.2}, {ms} ms (limits: at least {:.2}, {:.2} ahead of the second)",
                decision.confidence, scores.limits.least, scores.limits.margin
            );
            if ms > u128::from(config.timeout_ms) {
                println!(
                    "that is over router.timeout_ms ({}): the user's AI would decide",
                    config.timeout_ms
                );
            }
            Ok(())
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::fake;

    fn scores(pairs: &[(&str, f32)]) -> Vec<(String, f32)> {
        pairs.iter().map(|(c, s)| (c.to_string(), *s)).collect()
    }

    fn direct(command: &str, confidence: f32) -> Decision {
        Decision {
            route: Route::Direct(command.into()),
            confidence,
        }
    }

    #[test]
    fn each_name_gives_one_fixed_file_and_others_are_refused() {
        let mut seen = Vec::new();
        for one in Embedder::ALL {
            assert_eq!(Embedder::named(one.name()).unwrap(), one);
            for file in one.files() {
                assert!(file.url.ends_with(file.name), "{}", file.url);
                assert!(file.url.contains("/resolve/") && !file.url.contains("/main/"));
                assert_eq!(file.sha256.len(), 64);
                assert!(file.bytes > 1_000_000);
                assert!(!seen.contains(&file.name), "{} twice", file.name);
                seen.push(file.name);
            }
        }
        assert_eq!(Embedder::named(DEFAULT).unwrap(), Embedder::Clap2Xs);
        assert_eq!(
            Embedder::named(" CLAP2-Small ").unwrap(),
            Embedder::Clap2Small
        );
        assert_eq!(Embedder::Gemma2.files().len(), 2);
        for wrong in ["", "clap2", "clap3-xs", "gemma"] {
            let refused = format!("{:#}", Embedder::named(wrong).unwrap_err());
            assert!(refused.contains("clap2-xxs, clap2-xs"), "{refused}");
        }
    }

    #[test]
    fn each_system_gets_its_own_build_of_clap_cpp() {
        let name = |os, arch, gpu| runner(os, arch, gpu).map(|build| build.name);
        assert_eq!(name("linux", "x86_64", false), Some("clap-linux-amd64-cpu"));
        assert_eq!(
            name("linux", "x86_64", true),
            Some("clap-linux-amd64-vulkan")
        );
        assert_eq!(
            name("linux", "aarch64", true),
            Some("clap-linux-arm64-vulkan")
        );
        assert_eq!(
            name("macos", "aarch64", true),
            name("macos", "aarch64", false)
        );
        assert_eq!(
            name("windows", "x86_64", true),
            Some("clap-windows-amd64-vulkan.exe")
        );
        // No build for the graphics card: the ordinary one.
        assert_eq!(
            name("windows", "aarch64", true),
            Some("clap-windows-arm64-cpu.exe")
        );
        for (os, arch) in [
            ("macos", "x86_64"),
            ("freebsd", "x86_64"),
            ("linux", "riscv64"),
        ] {
            assert_eq!(name(os, arch, false), None, "{os} {arch}");
        }
        assert_eq!(runner("windows", "x86_64", false).unwrap().magic, PE);
    }

    #[test]
    fn the_servers_stay_on_this_machine_and_on_the_processor_when_told() {
        let model = Path::new("/m/clap.gguf");
        let args = clap_args(model, 4321, 4, false).join(" ");
        assert!(args.starts_with("serve --model /m/clap.gguf"), "{args}");
        for needed in [
            "--host 127.0.0.1",
            "--port 4321",
            "--threads 4",
            "--device cpu",
        ] {
            assert!(args.contains(needed), "{args}");
        }
        assert!(
            clap_args(model, 1, 4, true)
                .join(" ")
                .ends_with("--device auto")
        );

        let (model, projector) = (Path::new("/m/eg.gguf"), Path::new("/m/mmproj.gguf"));
        let args = gemma_args(model, projector, 4321, 4, false).join(" ");
        for needed in [
            "--model /m/eg.gguf",
            "--mmproj /m/mmproj.gguf",
            "--embedding",
            "--host 127.0.0.1",
            "--port 4321",
            "--gpu-layers 0",
            "--no-mmproj-offload",
        ] {
            assert!(args.contains(needed), "{args}");
        }
        let card = gemma_args(model, projector, 4321, 4, true).join(" ");
        assert!(card.contains("--gpu-layers all"), "{card}");
        assert!(!card.contains("--no-mmproj-offload"), "{card}");
    }

    #[test]
    fn each_runner_is_asked_in_its_own_way() {
        let sentences = ["A person says \"new tab\".".to_string()];
        assert_eq!(
            clap_text(&sentences),
            json!({"input": ["A person says \"new tab\"."], "encoding_format": "float"})
        );
        let sound = clap_sound("UklGRg==");
        assert_eq!(
            sound["input"][0]["content"][0],
            json!({"type": "input_audio", "input_audio": {"data": "UklGRg=="}})
        );
        assert_eq!(sound["encoding_format"], "float");
        assert_eq!(gemma_text(&sentences)["input"][0], sentences[0].as_str());
        assert_eq!(
            gemma_sound("<__media__>", "UklGRg=="),
            json!({"input": {"prompt_string": "<__media__>", "multimodal_data": ["UklGRg=="]}})
        );
        // The base64 of the whole file, without a prefix.
        let audio = Attached::new(b"RIFF".to_vec());
        assert_eq!(audio.base64(), "UklGRg==");
        assert_eq!(
            Embedder::Clap2Xs.anchor("new tab"),
            "A person says \"new tab\"."
        );
        assert_eq!(
            Embedder::Gemma2.anchor("new tab"),
            "A person says the voice command \"new tab\""
        );
    }

    #[test]
    fn vectors_come_back_in_order_and_of_length_one() {
        let reply = json!({"data": [
            {"index": 1, "embedding": [0.0, 2.0]},
            {"index": 0, "embedding": [3.0, 4.0]},
        ]});
        let found = vectors(&reply, 2).unwrap();
        assert_eq!(found, vec![vec![0.6, 0.8], vec![0.0, 1.0]]);
        assert_eq!(vectors(&reply, 1), None);
        for junk in [
            json!({}),
            json!({"data": [{"embedding": [0.0, 0.0]}]}),
            json!({"data": [{"embedding": []}]}),
            json!({"data": [{"embedding": ["a"]}]}),
        ] {
            assert_eq!(vectors(&junk, 1), None, "{junk}");
        }
    }

    #[test]
    fn a_command_is_named_when_close_enough_and_clearly_ahead() {
        let limits = CLAP_SOUND;
        let two =
            |best, second| matched(&scores(&[("close tab", second), ("new tab", best)]), limits);
        assert_eq!(two(0.35, 0.22), direct("new tab", 0.35));
        // Not close enough, or not far enough ahead.
        assert_eq!(two(0.24, 0.1).route, Route::Think);
        assert_eq!(two(0.30, 0.29).route, Route::Think);
        assert_eq!(two(0.30, 0.29).confidence, 0.30);
        // With one command at hand only the first limit holds.
        assert_eq!(
            matched(&scores(&[("mute", 0.26)]), limits),
            direct("mute", 0.26)
        );
        assert_eq!(
            matched(&scores(&[("mute", 0.2)]), limits).route,
            Route::Think
        );
        // With none there is nothing to name.
        assert_eq!(matched(&[], limits).route, Route::Think);
        // A negative similarity is no confidence at all.
        assert_eq!(matched(&scores(&[("mute", -0.3)]), limits).confidence, 0.0);
        // The words alone need no lead.
        let words = matched(&scores(&[("copy", 0.72), ("paste", 0.72)]), GEMMA_WORDS);
        assert!(matches!(words.route, Route::Direct(_)));
    }

    #[test]
    fn every_embedder_goes_by_the_words_too() {
        assert_eq!(Embedder::Clap2Xs.limits(false), Some(CLAP_WORDS));
        assert_eq!(Embedder::Clap2Xxs.limits(false), Some(CLAP_WORDS));
        // Lower than EmbeddingGemma 2's, as CLAP2's numbers are.
        const { assert!(CLAP_WORDS.least < GEMMA_WORDS.least) };
        assert_eq!(Embedder::Clap2Xs.limits(true), Some(CLAP_SOUND));
        assert_eq!(Embedder::Gemma2.limits(true), Some(GEMMA_SOUND));
        assert_eq!(Embedder::Gemma2.limits(false), Some(GEMMA_WORDS));
    }

    #[test]
    fn a_recording_cannot_be_printed() {
        let state = RouteState {
            audio: Some(Attached::new(b"RIFF-the-voice".to_vec())),
            ..RouteState::default()
        };
        let printed = format!("{state:?}");
        assert!(printed.contains("14 bytes"), "{printed}");
        assert!(!printed.contains("voice") && !printed.contains("UklG"));
    }

    fn answer(vectors: &[&[f32]]) -> (u16, String) {
        let data: Vec<Value> = vectors
            .iter()
            .enumerate()
            .map(|(index, v)| json!({"index": index, "embedding": v}))
            .collect();
        (200, json!({"data": data}).to_string())
    }

    fn embed(base: String, embedder: Embedder) -> Embed {
        Embed {
            http: crate::providers::http_client().unwrap(),
            base,
            embedder,
            marker: "<__media__>".into(),
            anchors: Arc::default(),
            _server: None,
        }
    }

    fn heard(commands: &[&str]) -> RouteState {
        RouteState {
            commands: commands.iter().map(|c| c.to_string()).collect(),
            audio: Some(crate::route::recording(&[500; 1600])),
            ..RouteState::default()
        }
    }

    async fn asked(answers: Vec<(u16, String)>, pause: Duration) -> (Decision, Vec<String>) {
        let (base, mut seen) = fake::slow_server(answers, pause).await;
        let embed = embed(base, Embedder::Clap2Xs);
        let config = Routing {
            timeout_ms: if pause.is_zero() { 10_000 } else { 50 },
            ..Routing::default()
        };
        let decision =
            crate::route::decide(&embed, &heard(&["new tab", "close tab"]), &config).await;
        let mut requests = Vec::new();
        while let Ok(request) = seen.try_recv() {
            requests.push(request);
        }
        (decision, requests)
    }

    #[tokio::test]
    async fn a_recording_close_to_a_command_starts_it() {
        let anchors = answer(&[&[1.0, 0.0, 0.0], &[0.0, 1.0, 0.0]]);
        let sound = answer(&[&[0.4, 0.1, 0.9]]);
        let (decision, requests) = asked(vec![anchors, sound], Duration::ZERO).await;
        assert_eq!(decision.route, Route::Direct("new tab".into()));
        assert!(
            (decision.confidence - 0.4 / 0.98f32.sqrt()).abs() < 0.01,
            "{decision:?}"
        );
        assert_eq!(requests.len(), 2);
        // The commands in one request, then the recording.
        assert!(
            requests[0].contains("A person says \\\"close tab\\\"."),
            "{}",
            requests[0]
        );
        assert!(requests[1].contains("input_audio"));
    }

    #[tokio::test]
    async fn the_commands_are_asked_for_once() {
        let (base, mut seen) = fake::server(vec![
            answer(&[&[1.0, 0.0], &[0.0, 1.0]]),
            answer(&[&[1.0, 0.1]]),
            answer(&[&[0.1, 1.0]]),
        ])
        .await;
        let embed = embed(base, Embedder::Clap2Xs);
        let state = heard(&["new tab", "close tab"]);
        let first = embed.ask(&state).await.unwrap();
        assert_eq!(first.route, Route::Direct("new tab".into()));
        let second = embed.ask(&state).await.unwrap();
        assert_eq!(second.route, Route::Direct("close tab".into()));
        let mut count = 0;
        while seen.try_recv().is_ok() {
            count += 1;
        }
        assert_eq!(count, 3);
    }

    #[tokio::test]
    async fn an_error_or_a_slow_server_leaves_it_to_the_model() {
        let anchors = answer(&[&[1.0, 0.0], &[0.0, 1.0]]);
        for (answers, pause) in [
            (vec![(500, "{}".to_string())], Duration::ZERO),
            (vec![(200, "not json".to_string())], Duration::ZERO),
            (
                vec![anchors.clone(), answer(&[&[1.0, 0.0, 0.0]])],
                Duration::ZERO,
            ),
            (
                vec![anchors.clone(), answer(&[&[1.0, 0.0]])],
                Duration::from_secs(5),
            ),
        ] {
            let shown = format!("{answers:?}");
            let (decision, _) = asked(answers, pause).await;
            assert_eq!(decision.route, Route::Think, "{shown}");
        }
    }

    #[tokio::test]
    async fn command_vectors_that_came_too_late_are_kept_for_the_next_time() {
        let (base, mut seen) = fake::slow_server(
            vec![answer(&[&[1.0, 0.0], &[0.0, 1.0]]), answer(&[&[0.1, 1.0]])],
            Duration::from_millis(150),
        )
        .await;
        let embed = embed(base, Embedder::Clap2Xs);
        let config = Routing {
            timeout_ms: 50,
            ..Routing::default()
        };
        let state = heard(&["new tab", "close tab"]);
        let first = crate::route::decide(&embed, &state, &config).await;
        assert_eq!(first.route, Route::Think, "too slow the first time");
        tokio::time::sleep(Duration::from_millis(300)).await;
        // The vectors were made all the same: only the recording is asked.
        let second = embed.ask(&state).await.unwrap();
        assert_eq!(second.route, Route::Direct("close tab".into()));
        let anchors = seen.recv().await.unwrap();
        assert!(anchors.contains("close tab"), "{anchors}");
        assert!(seen.recv().await.unwrap().contains("input_audio"));
    }

    #[tokio::test]
    async fn with_nothing_to_compare_the_server_is_not_asked() {
        let (base, mut seen) = fake::server(vec![]).await;
        let clap = embed(base.clone(), Embedder::Clap2Xs);
        let none = clap.ask(&heard(&[])).await.unwrap();
        assert_eq!(none.route, Route::Think);
        // Neither words nor a recording.
        let empty = RouteState {
            commands: vec!["new tab".into()],
            ..RouteState::default()
        };
        assert_eq!(clap.ask(&empty).await.unwrap().route, Route::Think);
        assert!(seen.try_recv().is_err());
    }

    #[tokio::test]
    async fn clap2_may_go_by_the_words_too() {
        let (base, mut seen) = fake::server(vec![
            answer(&[&[1.0, 0.0], &[0.0, 1.0]]),
            answer(&[&[0.0, 1.0]]),
        ])
        .await;
        let clap = embed(base, Embedder::Clap2Xs);
        let words = RouteState {
            transcript: "close the tab".into(),
            commands: vec!["new tab".into(), "close tab".into()],
            ..RouteState::default()
        };
        assert_eq!(clap.ask(&words).await.unwrap(), direct("close tab", 1.0));
        let anchors = seen.recv().await.unwrap();
        assert!(anchors.contains("A person says"), "{anchors}");
        let said = seen.recv().await.unwrap();
        assert!(said.contains("close the tab"), "{said}");
    }

    #[tokio::test]
    async fn embeddinggemma_may_go_by_the_words() {
        let (base, mut seen) = fake::server(vec![
            answer(&[&[1.0, 0.0], &[0.0, 1.0]]),
            answer(&[&[0.0, 1.0]]),
        ])
        .await;
        let gemma = embed(base, Embedder::Gemma2);
        let words = RouteState {
            transcript: "close the tab".into(),
            commands: vec!["new tab".into(), "close tab".into()],
            ..RouteState::default()
        };
        let decision = gemma.ask(&words).await.unwrap();
        assert_eq!(decision, direct("close tab", 1.0));
        let anchors = seen.recv().await.unwrap();
        assert!(anchors.contains("the voice command"), "{anchors}");
        let said = seen.recv().await.unwrap();
        assert!(
            said.contains("close the tab") && !said.contains("multimodal"),
            "{said}"
        );
    }
}

//! NVIDIA's Parakeet Unified English 0.6B on this machine: a speech-to-text
//! engine for English only, with punctuation and capitals, and quicker than
//! a Whisper model of its accuracy. It runs in CrispASR's server (a
//! whisper.cpp relative that reads this model), which Gesit starts for
//! itself and talks to over the loopback interface, as it does for
//! Qwen3-ASR.
//!
//! Choosing it means a one-time download of that server and one model file,
//! about 450 MB together. The server is one fixed release, checked against
//! the checksum its makers published: the model file written for an earlier
//! release of it gave nonsense, so the two are kept in step here.
//!
//! On the graphics card it is the server's Vulkan build that runs, kept
//! beside the ordinary one. A Mac's one build already knows Metal.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::config;
use crate::sidecar::{self, GGUF_MAGIC};
use crate::stt::{Expect, download};

const MODEL_URL: &str = "https://huggingface.co/cstr/parakeet-unified-en-0.6b-GGUF/resolve/46f450132502b425990f780146cdfd0f0ec98e05/parakeet-unified-en-0.6b-q4_k.gguf";
const MODEL_FILE: &str = "parakeet-unified-en-0.6b-q4_k.gguf";
const MODEL_BYTES: u64 = 398_622_016;
const MODEL_SHA256: &str = "3b4aa8a23fcfbaefb5c0cbaf7b3f79a62be637d95188e044c7f56428df143310";
const RELEASE: &str = "https://github.com/CrispStrobe/CrispASR/releases/download/v0.8.60";
const PROGRAM: &str = "crispasr";

/// One build of the server: its archive, size and checksum.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Build {
    pub archive: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
}

/// The server's own build for the graphics card, where its makers publish
/// one for this system and kind of processor.
pub fn gpu_build(os: &str, arch: &str) -> Option<Build> {
    let (archive, bytes, sha256) = match (os, arch) {
        ("linux", "x86_64") => (
            "crispasr-linux-x86_64-vulkan.tar.gz",
            73_249_261,
            "eb41ae6b455bce01e4e238260b29c3697b9e0c0e65af4b2e97856cc17abb8ab5",
        ),
        ("windows", "x86_64") => (
            "crispasr-windows-x86_64-vulkan.zip",
            38_215_129,
            "2cc6efa693eb5bec9cc9bce2d46f4c9e88c6af8d851b571d1f2839358fccdb3d",
        ),
        _ => return None,
    };
    Some(Build {
        archive,
        bytes,
        sha256,
    })
}

/// The server build for this system and kind of processor, if there is one.
pub fn build(os: &str, arch: &str) -> Option<Build> {
    let (archive, bytes, sha256) = match (os, arch) {
        ("linux", "x86_64") => (
            "crispasr-linux-x86_64.tar.gz",
            45_880_356,
            "f1b5c0d8908a40c2ac7671c1bd8cdae185edd303148fecbd167bd8cefdc874ef",
        ),
        ("linux", "aarch64") => (
            "crispasr-linux-arm64.tar.gz",
            30_837_206,
            "187aab59f04cffca9891bbe28a9daa585a9bc4b806ed19d13753cb333187e6b7",
        ),
        ("macos", "aarch64") => (
            "crispasr-macos-arm64.tar.gz",
            19_385_104,
            "025cdb693e4ddfde8e2fb8a43bf07320572039992a4e4071a5481a42afbffd19",
        ),
        ("macos", "x86_64") => (
            "crispasr-macos-x86_64.tar.gz",
            19_974_679,
            "4e14d27f7b0b22bb4a4d5310287f87c4535a960c16b5bb12cd4ea5eebd3272f5",
        ),
        ("windows", "x86_64") => (
            "crispasr-windows-x86_64-cpu.zip",
            10_014_052,
            "fb8627056e18729c10128e542eb64792ccf77083c2a4f66a14999b37f1d19cbb",
        ),
        _ => return None,
    };
    Some(Build {
        archive,
        bytes,
        sha256,
    })
}

/// The build to download here: the one for the graphics card with `gpu`,
/// where that is another, and the ordinary one otherwise.
fn this_build(gpu: bool) -> Option<Build> {
    let (os, arch) = (std::env::consts::OS, std::env::consts::ARCH);
    gpu.then(|| gpu_build(os, arch))
        .flatten()
        .or_else(|| build(os, arch))
}

pub fn dir() -> PathBuf {
    config::data_dir().join("parakeet")
}

fn model_path() -> PathBuf {
    dir().join(MODEL_FILE)
}

fn homes() -> sidecar::Homes {
    let (os, arch) = (std::env::consts::OS, std::env::consts::ARCH);
    sidecar::Homes {
        plain: dir().join("crispasr"),
        gpu: gpu_build(os, arch).map(|_| dir().join("crispasr-vulkan")),
    }
}

/// CrispASR: the copy Gesit downloaded, or one already installed. With
/// `gpu`, one that can use the graphics card.
pub fn server_path(gpu: bool) -> Option<PathBuf> {
    homes().program(PROGRAM, gpu)
}

/// Everything the engine needs is on this machine.
pub fn ready(gpu: bool) -> bool {
    server_path(gpu).is_some() && model_path().is_file()
}

/// The engine can run here, or be made to with a download.
pub fn available(gpu: bool) -> bool {
    ready(gpu) || this_build(gpu).is_some()
}

/// The bytes still to download before the engine can run.
pub fn missing_bytes(gpu: bool) -> u64 {
    let mut bytes = 0;
    if server_path(gpu).is_none() {
        bytes += this_build(gpu).map_or(0, |build| build.bytes);
    }
    if !model_path().is_file() {
        bytes += MODEL_BYTES;
    }
    bytes
}

/// Downloads whatever the engine still lacks. `progress` gets the bytes so
/// far and the total, over both files together. With `gpu` the server is
/// the build for the graphics card.
pub async fn install(
    http: &reqwest::Client,
    gpu: bool,
    mut progress: impl FnMut(u64, u64),
) -> Result<()> {
    let total = missing_bytes(gpu);
    let mut before = 0;
    tokio::fs::create_dir_all(dir())
        .await
        .with_context(|| format!("could not create {}", dir().display()))?;

    if server_path(gpu).is_none() {
        let (os, arch) = (std::env::consts::OS, std::env::consts::ARCH);
        let Some(build) = this_build(gpu) else {
            bail!(
                "CrispASR has no ready-made build for {os} on {arch} processors: install it yourself so that crispasr is on your PATH"
            );
        };
        sidecar::install_program(
            http,
            &format!("{RELEASE}/{}", build.archive),
            Some(build.sha256),
            homes().of(gpu),
            &sidecar::program_name(PROGRAM),
            &mut |done, _| progress(done.min(build.bytes).min(total), total),
        )
        .await
        .context("could not install CrispASR")?;
        before = build.bytes;
    }
    if !model_path().is_file() {
        download(
            http,
            MODEL_URL,
            &model_path(),
            Expect::exactly(GGUF_MAGIC, MODEL_SHA256),
            |done, _| progress((before + done.min(MODEL_BYTES)).min(total), total),
        )
        .await
        .context("could not download the Parakeet model")?;
    }
    progress(total, total);
    Ok(())
}

/// The arguments CrispASR's server is started with. `gpu` is the graphics
/// card to use, counted from 0; without one the model stays on the
/// processor, also in a build that would use the card by itself.
pub fn server_args(model: &Path, port: u16, threads: usize, gpu: Option<u32>) -> Vec<String> {
    let mut args = vec![
        "--server".into(),
        "-m".into(),
        model.to_string_lossy().into_owned(),
        // Only this machine may talk to it.
        "--host".into(),
        "127.0.0.1".into(),
        "--port".into(),
        port.to_string(),
        "-t".into(),
        threads.to_string(),
    ];
    match gpu {
        Some(card) => args.extend(["--device".into(), card.to_string()]),
        None => args.push("--no-gpu".into()),
    }
    args
}

/// Starts CrispASR's server with the Parakeet model loaded, on the graphics
/// card `gpu` when one is named.
pub async fn start(
    http: &reqwest::Client,
    gpu: Option<u32>,
    lasting: bool,
) -> Result<sidecar::Server> {
    let program = server_path(gpu.is_some()).context("crispasr is not installed")?;
    sidecar::Server::start(
        http,
        &program,
        |port| server_args(&model_path(), port, sidecar::threads(), gpu),
        ("Parakeet", "parakeet"),
        &dir(),
        lasting,
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_build_names_an_archive_with_a_whole_checksum() {
        let known = [
            ("linux", "x86_64"),
            ("linux", "aarch64"),
            ("macos", "aarch64"),
            ("macos", "x86_64"),
            ("windows", "x86_64"),
        ];
        for (os, arch) in known {
            let build = build(os, arch).unwrap();
            assert!(build.archive.starts_with("crispasr-"), "{os} {arch}");
            assert!(build.archive.contains(os), "{os} {arch}");
            assert!(build.bytes > 1_000_000);
            assert_eq!(build.sha256.len(), 64);
            assert!(build.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
        }
        for (os, arch) in [("linux", "x86_64"), ("windows", "x86_64")] {
            let build = gpu_build(os, arch).unwrap();
            assert!(build.archive.contains("vulkan"), "{os} {arch}");
            assert!(build.archive.contains(os), "{os} {arch}");
            assert_eq!(build.sha256.len(), 64);
            assert!(build.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
            assert_ne!(Some(build), super::build(os, arch));
        }
        // A Mac's one build already uses the graphics card.
        assert_eq!(gpu_build("macos", "aarch64"), None);
        assert_eq!(gpu_build("linux", "aarch64"), None);
        assert_eq!(build("windows", "aarch64"), None);
        assert_eq!(build("freebsd", "x86_64"), None);
        assert_eq!(MODEL_SHA256.len(), 64);
        assert!(MODEL_URL.ends_with(MODEL_FILE));
    }

    #[test]
    fn the_server_listens_only_on_this_machine() {
        let line = server_args(Path::new("/m/p.gguf"), 4321, 6, None).join(" ");
        assert_eq!(
            line,
            "--server -m /m/p.gguf --host 127.0.0.1 --port 4321 -t 6 --no-gpu"
        );
    }

    #[test]
    fn the_graphics_card_is_used_only_when_asked_for() {
        let on = server_args(Path::new("/m/p.gguf"), 1, 1, Some(1)).join(" ");
        assert!(
            on.ends_with("--device 1") && !on.contains("--no-gpu"),
            "{on}"
        );
    }
}

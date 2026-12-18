//! llama.cpp's server, which runs EmbeddingGemma 2 for the embedder
//! (`embed.rs`). Gesit downloads the official release build the first time
//! it is needed and starts it for itself on the loopback interface, so
//! nothing is linked into Gesit.
//!
//! On the graphics card it is llama.cpp's Vulkan build that runs, kept
//! beside the ordinary one; it runs on the processor too. A Mac needs no
//! other build: there the ordinary one already knows Metal.

use std::path::PathBuf;

use anyhow::{Context, Result, bail};

use crate::config;
use crate::sidecar;

const SERVER_BYTES: u64 = 24_000_000;
const GPU_SERVER_BYTES: u64 = 37_000_000;
/// Names the llama.cpp build its maintainers point to as current.
const TAG_URL: &str =
    "https://github.com/ggml-org/llama.cpp/releases/latest/download/nightly-tag.txt";
const RELEASES: &str = "https://github.com/ggml-org/llama.cpp/releases/download";
/// What GitHub says about a release, the checksum of each file included.
const ABOUT_RELEASE: &str = "https://api.github.com/repos/ggml-org/llama.cpp/releases/tags";
const PROGRAM: &str = "llama-server";

/// Where Gesit keeps its copies. Qwen3-ASR, which Gesit had until 0.6, had
/// them first, so they stay in its folder: a copy that is there already is
/// not downloaded again.
fn dir() -> PathBuf {
    config::data_dir().join("qwen")
}

/// llama.cpp publishes a build of its own for the graphics card here.
pub fn has_gpu_build(os: &str) -> bool {
    matches!(os, "linux" | "windows")
}

/// Where Gesit keeps its copies of llama.cpp: the ordinary build, and the
/// one for the graphics card where that is another.
fn homes() -> sidecar::Homes {
    sidecar::Homes {
        plain: dir().join("llama.cpp"),
        gpu: has_gpu_build(std::env::consts::OS).then(|| dir().join("llama.cpp-vulkan")),
    }
}

/// llama.cpp's server: the copy Gesit downloaded, or one already installed.
/// With `gpu`, one that can use the graphics card.
pub fn server_path(gpu: bool) -> Option<PathBuf> {
    homes().program(PROGRAM, gpu)
}

/// About how much llama.cpp's server is to download.
pub fn server_bytes(gpu: bool) -> u64 {
    if gpu && has_gpu_build(std::env::consts::OS) {
        GPU_SERVER_BYTES
    } else {
        SERVER_BYTES
    }
}

/// A release tag is a short plain word; anything else is not put in a URL.
pub fn valid_tag(tag: &str) -> bool {
    (1..=32).contains(&tag.len())
        && tag
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

/// The release archive for this system and kind of processor, if llama.cpp
/// builds one. With `gpu` it is the Vulkan build, where there is one.
pub fn archive_name(tag: &str, os: &str, arch: &str, gpu: bool) -> Option<String> {
    let arch = match arch {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        _ => return None,
    };
    match (os, gpu) {
        ("linux", false) => Some(format!("llama-{tag}-bin-ubuntu-{arch}.tar.gz")),
        ("linux", true) => Some(format!("llama-{tag}-bin-ubuntu-vulkan-{arch}.tar.gz")),
        ("macos", _) => Some(format!("llama-{tag}-bin-macos-{arch}.tar.gz")),
        ("windows", false) => Some(format!("llama-{tag}-bin-win-cpu-{arch}.zip")),
        ("windows", true) => Some(format!("llama-{tag}-bin-win-vulkan-{arch}.zip")),
        _ => None,
    }
}

/// The SHA-256 GitHub recorded for a file when it was put on a release,
/// from its answer about that release.
pub fn recorded_sha256(about: &serde_json::Value, archive: &str) -> Option<String> {
    let digest = about["assets"]
        .as_array()?
        .iter()
        .find(|asset| asset["name"] == archive)?["digest"]
        .as_str()?
        .strip_prefix("sha256:")?;
    (digest.len() == 64 && digest.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| digest.to_string())
}

/// Downloads llama.cpp's server.
pub async fn install_server(
    http: &reqwest::Client,
    gpu: bool,
    progress: &mut impl FnMut(u64, Option<u64>),
) -> Result<()> {
    let tag = http
        .get(TAG_URL)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .context("could not ask which llama.cpp release is current")?
        .text()
        .await?;
    let tag = tag.trim();
    if !valid_tag(tag) {
        bail!(
            "llama.cpp named an odd release: {}",
            crate::actions::shorten(tag, 40)
        );
    }
    let (os, arch) = (std::env::consts::OS, std::env::consts::ARCH);
    let Some(archive) = archive_name(tag, os, arch, gpu) else {
        bail!(
            "llama.cpp has no ready-made build for {os} on {arch} processors: install llama.cpp yourself so that llama-server is on your PATH"
        );
    };
    let about: serde_json::Value = http
        .get(format!("{ABOUT_RELEASE}/{tag}"))
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .context("could not ask GitHub for llama.cpp's checksum; try again in a while")?
        .json()
        .await?;
    let sha256 = recorded_sha256(&about, &archive)
        .with_context(|| format!("GitHub has no checksum for {archive}"))?;
    sidecar::install_program(
        http,
        &format!("{RELEASES}/{tag}/{archive}"),
        Some(&sha256),
        homes().of(gpu),
        &sidecar::program_name(PROGRAM),
        progress,
    )
    .await
    .context("could not install llama.cpp")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_checksum_is_the_one_github_names_for_that_file() {
        let sha = "ab".repeat(32);
        let about = serde_json::json!({"assets": [
            {"name": "other.zip", "digest": format!("sha256:{}", "cd".repeat(32))},
            {"name": "llama.tar.gz", "digest": format!("sha256:{sha}")},
            {"name": "old.zip", "digest": null},
            {"name": "odd.zip", "digest": "sha256:xyz"},
        ]});
        assert_eq!(recorded_sha256(&about, "llama.tar.gz"), Some(sha));
        for missing in ["old.zip", "odd.zip", "nothing.zip"] {
            assert_eq!(recorded_sha256(&about, missing), None, "{missing}");
        }
        assert_eq!(recorded_sha256(&serde_json::json!({}), "x"), None);
    }

    #[test]
    fn the_archive_is_named_for_the_system_and_processor() {
        assert_eq!(
            archive_name("b12977", "linux", "x86_64", false).as_deref(),
            Some("llama-b12977-bin-ubuntu-x64.tar.gz")
        );
        assert_eq!(
            archive_name("b1", "linux", "aarch64", false).as_deref(),
            Some("llama-b1-bin-ubuntu-arm64.tar.gz")
        );
        assert_eq!(
            archive_name("b1", "macos", "aarch64", false).as_deref(),
            Some("llama-b1-bin-macos-arm64.tar.gz")
        );
        assert_eq!(
            archive_name("b1", "windows", "x86_64", false).as_deref(),
            Some("llama-b1-bin-win-cpu-x64.zip")
        );
        assert_eq!(archive_name("b1", "linux", "riscv64", false), None);
        assert_eq!(archive_name("b1", "freebsd", "x86_64", true), None);
    }

    #[test]
    fn the_graphics_card_takes_the_vulkan_build_where_there_is_one() {
        assert_eq!(
            archive_name("b12977", "linux", "x86_64", true).as_deref(),
            Some("llama-b12977-bin-ubuntu-vulkan-x64.tar.gz")
        );
        assert_eq!(
            archive_name("b1", "windows", "aarch64", true).as_deref(),
            Some("llama-b1-bin-win-vulkan-arm64.zip")
        );
        // A Mac's one build already uses the graphics card.
        assert_eq!(
            archive_name("b1", "macos", "aarch64", true),
            archive_name("b1", "macos", "aarch64", false)
        );
        assert!(has_gpu_build("linux") && has_gpu_build("windows"));
        assert!(!has_gpu_build("macos"));
    }

    #[test]
    fn only_a_plain_word_is_taken_as_a_release() {
        assert!(valid_tag("b12977"));
        assert!(valid_tag("v1.1.1"));
        for odd in ["", "b1/../x", "b1 b2", "<html>", &"b".repeat(40)] {
            assert!(!valid_tag(odd), "{odd:?}");
        }
    }
}

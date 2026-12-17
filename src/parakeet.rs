//! NVIDIA's Parakeet Unified English 0.6B on this machine: a speech-to-text
//! engine for English only, with punctuation and capitals, and quicker than
//! a Whisper model of its accuracy. It runs in CrispASR's server, which Gesit
//! starts for itself and talks to over the loopback interface (`crisp.rs`),
//! as it does for Qwen3-ASR.
//!
//! Choosing it means a one-time download of that server and one model file,
//! about 450 MB together. The model file is the one that fits the server's
//! release: one written for an earlier release gave nonsense.

use anyhow::Result;

use crate::crisp::Model;
use crate::sidecar;

const MODEL: Model = Model {
    name: "Parakeet",
    id: "parakeet",
    folder: "parakeet",
    url: "https://huggingface.co/cstr/parakeet-unified-en-0.6b-GGUF/resolve/46f450132502b425990f780146cdfd0f0ec98e05/parakeet-unified-en-0.6b-q4_k.gguf",
    bytes: 398_622_016,
    sha256: "3b4aa8a23fcfbaefb5c0cbaf7b3f79a62be637d95188e044c7f56428df143310",
};

/// Everything the engine needs is on this machine.
pub fn ready(gpu: bool) -> bool {
    MODEL.ready(gpu)
}

/// The engine can run here, or be made to with a download.
pub fn available(gpu: bool) -> bool {
    MODEL.available(gpu)
}

/// The bytes still to download before the engine can run.
pub fn missing_bytes(gpu: bool) -> u64 {
    MODEL.missing_bytes(gpu)
}

/// Downloads whatever the engine still lacks: see [`Model::install`].
pub async fn install(
    http: &reqwest::Client,
    gpu: bool,
    progress: impl FnMut(u64, u64),
) -> Result<()> {
    MODEL.install(http, gpu, progress).await
}

/// Starts CrispASR's server with the Parakeet model loaded, on the graphics
/// card `gpu` when one is named.
pub async fn start(
    http: &reqwest::Client,
    gpu: Option<u32>,
    lasting: bool,
) -> Result<sidecar::Server> {
    MODEL.start(http, gpu, &[], lasting).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_model_is_one_fixed_file() {
        assert_eq!(MODEL.file(), "parakeet-unified-en-0.6b-q4_k.gguf");
        assert_eq!(MODEL.sha256.len(), 64);
        assert!(MODEL.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
        assert!(!MODEL.url.contains("/main/"));
    }
}

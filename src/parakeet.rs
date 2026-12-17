//! NVIDIA's Parakeet Unified English 0.6B on this machine: the speech-to-text
//! engine Gesit starts with. English only, with punctuation and capitals. It
//! runs in CrispASR's server, which Gesit starts for itself and talks to over
//! the loopback interface (`crisp.rs`), as it does for Qwen3-ASR.
//!
//! It takes a one-time download of that server and one model file, about
//! 450 MB together. The model file is the one that fits the server's
//! release: one written for an earlier release gave nonsense.

use crate::crisp::Model;

pub const MODEL: Model = Model {
    name: "Parakeet",
    id: "parakeet",
    folder: "parakeet",
    url: "https://huggingface.co/cstr/parakeet-unified-en-0.6b-GGUF/resolve/46f450132502b425990f780146cdfd0f0ec98e05/parakeet-unified-en-0.6b-q4_k.gguf",
    bytes: 398_622_016,
    sha256: "3b4aa8a23fcfbaefb5c0cbaf7b3f79a62be637d95188e044c7f56428df143310",
};

/// The one language it knows.
pub const LANGUAGES: [&str; 1] = ["en"];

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

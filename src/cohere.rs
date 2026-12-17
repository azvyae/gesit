//! Cohere Transcribe 2.0 on this machine: a speech-to-text engine for 14
//! languages, Indonesian not among them, in two sizes. It runs in CrispASR's
//! server (`crisp.rs`), the one Parakeet runs in, through its `cohere_v2`
//! part, which CrispASR has since release 0.8.57.
//!
//! The files are the conversions CrispASR's maker publishes. For the small
//! model it is the one they recommend, Q8_0; for the large one the smallest
//! they recommend, Q5_K. Both are fixed by commit, size and checksum.
//!
//! Language: the model is told one of its languages or works it out by
//! itself among all 14. It cannot be held to a few of them, so it is told
//! one whenever only one of the user's languages is known to it.
//!
//! Names to expect make it lean towards those spellings as it writes
//! (CrispASR's hotwords). The server takes them for this model only when it
//! starts and ignores them in a request, so the user's names and the
//! applications' reach it, and the words of live commands do not.

use std::path::{Path, PathBuf};

use anyhow::Result;

use crate::config::{self, CohereSize};
use crate::crisp::Model;
use crate::sidecar;

/// The languages the model knows, by their ISO 639-1 codes.
pub const LANGUAGES: [&str; 14] = [
    "ar", "de", "el", "en", "es", "fr", "it", "ja", "ko", "nl", "pl", "pt", "vi", "zh",
];

/// Whether the model knows a language, by its ISO 639-1 code.
pub fn knows(code: &str) -> bool {
    let code = code.trim();
    LANGUAGES
        .iter()
        .any(|known| known.eq_ignore_ascii_case(code))
}

/// What a size is called.
pub fn title(size: CohereSize) -> &'static str {
    model(size).name
}

const fn model(size: CohereSize) -> Model {
    match size {
        CohereSize::Nano => Model {
            name: "Cohere Transcribe 2.0 Nano",
            id: "cohere-transcribe",
            folder: "cohere",
            url: "https://huggingface.co/cstr/cohere-transcribe-2.0-nano-GGUF/resolve/e6ea048e799a67d0d41085ccb48d72f34a6aaecb/cohere-transcribe-2-nano-q8_0.gguf",
            bytes: 504_498_240,
            sha256: "190d17c4cc5eb57cea55d4b8dae41ec1c033c6f7e8a7bd1efcd526d0cc4e9037",
        },
        CohereSize::Large => Model {
            name: "Cohere Transcribe 2.0 2B",
            id: "cohere-transcribe",
            folder: "cohere",
            url: "https://huggingface.co/cstr/cohere-transcribe-2.0-GGUF/resolve/22225efed010d41d55c7b6e188111088fab07be4/cohere-transcribe-2-q5_k.gguf",
            bytes: 1_517_371_360,
            sha256: "f13ebce25f139a2cff7055b185a54238bc63f47f849ca41cedc5592a9761bb41",
        },
    }
}

/// Everything the engine needs to run this size is on this machine.
pub fn ready(size: CohereSize, gpu: bool) -> bool {
    model(size).ready(gpu)
}

/// The engine can run here, or be made to with a download.
pub fn available(size: CohereSize, gpu: bool) -> bool {
    model(size).available(gpu)
}

/// The bytes still to download before the engine can run.
pub fn missing_bytes(size: CohereSize, gpu: bool) -> u64 {
    model(size).missing_bytes(gpu)
}

/// Downloads whatever the engine still lacks: see [`Model::install`].
pub async fn install(
    http: &reqwest::Client,
    size: CohereSize,
    gpu: bool,
    progress: impl FnMut(u64, u64),
) -> Result<()> {
    model(size).install(http, gpu, progress).await
}

/// The language the model is told, out of the ones the user speaks: the
/// only one it knows, or none when it knows several of them or not one.
pub fn language(spoken: &[String]) -> String {
    let mut known = spoken.iter().filter(|code| knows(code));
    match (known.next(), known.next()) {
        (Some(one), None) => one.trim().to_ascii_lowercase(),
        _ => String::new(),
    }
}

/// What the user has to know before relying on this engine: which of their
/// languages it does not understand. None when it knows them all.
pub fn gap(spoken: &[String]) -> Option<String> {
    let missing: Vec<&str> = spoken
        .iter()
        .filter(|code| !knows(code))
        .map(|code| crate::qwen::language_name(code).unwrap_or(code))
        .collect();
    let (last, rest) = missing.split_last()?;
    let names = if rest.is_empty() {
        (*last).to_string()
    } else {
        format!("{} or {last}", rest.join(", "))
    };
    let it = if rest.is_empty() { "it" } else { "them" };
    Some(format!(
        "Does not know {names}: what you say in {it} comes out wrong."
    ))
}

/// The names to expect, one on each line, as CrispASR reads them. A `^`
/// would give a name a weight and a comma ends it, so neither is let
/// through; a single letter would pull at every word that begins with it.
pub fn hotwords(hint: &str) -> String {
    let mut names: Vec<String> = Vec::new();
    for name in hint.trim().trim_end_matches('.').split([',', '\n']) {
        let name: String = name
            .chars()
            .filter(|c| *c != '^' && !c.is_control())
            .collect();
        let name = name.trim();
        let letters = name.chars().filter(|c| c.is_alphanumeric()).count();
        if letters >= 2 && !names.iter().any(|known| known == name) {
            names.push(name.to_string());
        }
    }
    names.join("\n")
}

const HOTWORDS: &str = "speech-names-";

/// The file the names are handed over in. They are the user's own words, so
/// they go into a file only the user can read and not into the arguments,
/// which every program on the computer can see. Its name says what is in it:
/// a server that runs with other names is not taken for the one wanted.
fn hotwords_file(dir: &Path, names: &str) -> PathBuf {
    let digest = ring::digest::digest(&ring::digest::SHA256, names.as_bytes());
    let mark = crate::stt::hex(&digest.as_ref()[..8]);
    dir.join(format!("{HOTWORDS}{mark}.txt"))
}

/// Writes the names down and drops what an earlier start left.
fn write_hotwords(dir: &Path, names: &str) -> Result<PathBuf> {
    crate::private::runtime_folder(dir)?;
    let file = hotwords_file(dir, names);
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let old = entry.file_name().to_string_lossy().starts_with(HOTWORDS);
        if old && entry.path() != file {
            let _ = std::fs::remove_file(entry.path());
        }
    }
    crate::private::write(&file, names)?;
    Ok(file)
}

/// What this engine adds to the server's arguments.
fn own_args(names: Option<&Path>) -> Vec<String> {
    let mut args = vec!["--backend".to_string(), "cohere_v2".to_string()];
    if let Some(file) = names {
        args.push("--hotwords-file".into());
        args.push(file.to_string_lossy().into_owned());
    }
    args
}

/// Starts CrispASR's server with this size of the model loaded, on the
/// graphics card `gpu` when one is named. `hint` is the names to expect.
pub async fn start(
    http: &reqwest::Client,
    size: CohereSize,
    hint: &str,
    gpu: Option<u32>,
    lasting: bool,
) -> Result<sidecar::Server> {
    let names = hotwords(hint);
    let file = if names.is_empty() {
        None
    } else {
        match write_hotwords(&config::runtime_dir(), &names) {
            Ok(file) => Some(file),
            Err(e) => {
                // It still hears; it just does not know the names.
                crate::log!("the names to expect were not passed on: {e:#}");
                None
            }
        }
    };
    let args = own_args(file.as_deref());
    model(size).start(http, gpu, &args, lasting).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn codes(list: &str) -> Vec<String> {
        config::languages(list)
    }

    #[test]
    fn it_knows_fourteen_languages_and_indonesian_is_not_one() {
        assert_eq!(LANGUAGES.len(), 14);
        for code in ["en", "EN", " de ", "zh", "vi", "el"] {
            assert!(knows(code), "{code}");
        }
        for code in ["id", "ms", "ru", "hi", "th", "tr", "", "english"] {
            assert!(!knows(code), "{code}");
        }
    }

    #[test]
    fn it_is_told_a_language_only_when_that_is_the_one_possible() {
        assert_eq!(language(&codes("en")), "en");
        // It can write only one of these, so it is not left to guess.
        assert_eq!(language(&codes("id,en")), "en");
        assert_eq!(language(&codes("en,fr")), "");
        assert_eq!(language(&codes("id")), "");
        assert_eq!(language(&codes("")), "");
    }

    #[test]
    fn a_language_it_lacks_is_named_plainly() {
        assert_eq!(gap(&codes("")), None);
        assert_eq!(gap(&codes("en,fr")), None);
        assert_eq!(
            gap(&codes("en,id")).unwrap(),
            "Does not know Indonesian: what you say in it comes out wrong."
        );
        assert_eq!(
            gap(&codes("id,ms,en,jv")).unwrap(),
            "Does not know Indonesian, Malay or jv: what you say in them comes out wrong."
        );
    }

    #[test]
    fn the_names_to_expect_are_one_on_a_line() {
        assert_eq!(
            hotwords("Azvya, Gesit^9, Google Chrome, Zed, X, Zed."),
            "Azvya\nGesit9\nGoogle Chrome\nZed"
        );
        assert_eq!(hotwords(" . "), "");
        assert_eq!(hotwords(""), "");
    }

    #[test]
    fn other_names_make_another_file_and_the_old_one_goes() {
        let dir = std::env::temp_dir().join(format!("gesit-cohere-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let first = write_hotwords(&dir, "Azvya").unwrap();
        assert_eq!(write_hotwords(&dir, "Azvya").unwrap(), first);
        let second = write_hotwords(&dir, "Azvya\nGesit").unwrap();
        assert_ne!(first, second);
        assert!(!first.exists());
        assert_eq!(std::fs::read_to_string(&second).unwrap(), "Azvya\nGesit");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_server_is_told_which_kind_of_model_it_gets() {
        assert_eq!(own_args(None), ["--backend", "cohere_v2"]);
        let args = own_args(Some(Path::new("/run/names.txt")));
        assert_eq!(args[2..], ["--hotwords-file", "/run/names.txt"]);
    }

    #[test]
    fn both_sizes_are_fixed_files() {
        for size in CohereSize::ALL {
            let model = model(size);
            assert_eq!(model.sha256.len(), 64);
            assert!(model.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
            assert!(model.file().ends_with(".gguf"));
            assert!(!model.url.contains("/main/"));
        }
        assert!(model(CohereSize::Nano).bytes < 600_000_000);
        assert_ne!(
            model(CohereSize::Nano).path(),
            model(CohereSize::Large).path()
        );
    }
}

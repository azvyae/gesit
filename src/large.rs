//! The larger speech models, `voice.engine = "large"`: offered only on a
//! computer that can run them (`fits`), and absent everywhere else. Both run
//! in llama.cpp's server, the one Qwen3-ASR has, started the same way and with
//! its memory bounded the same way (`qwen::server_args`).
//!
//! - VibeVoice-ASR by Microsoft (MIT), 8.3B: made for transcribing. It writes
//!   a JSON list of who said what and when; Gesit keeps the words.
//! - Qwen3-Omni 30B-A3B Instruct by Alibaba's Qwen team (Apache 2.0): a model
//!   that hears, asked through the chat endpoint to write what was said.
//!
//! Neither has been run by Gesit: none of them fits the computer it is made
//! on. How each is asked follows its makers and llama.cpp's own preset for it,
//! and what each needs is worked out from its files, not measured.

use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use base64::Engine as _;
use serde_json::{Value, json};

use crate::config::{self, LargeAsr};
use crate::embed::File;
use crate::hardware::{self, Fit, Machine, Need};
use crate::qwen;
use crate::sidecar::{self, GGUF_MAGIC};
use crate::stt::{Expect, download};

/// What the server is asked for by; it has one model and ignores the name.
const MODEL_NAME: &str = "large-asr";

/// The model and the part that hears, at a fixed revision, with the sizes
/// and SHA-256 the Hub lists for them.
pub fn files(model: LargeAsr) -> [File; 2] {
    match model {
        LargeAsr::VibeVoice => [
            File {
                name: "VibeVoice-ASR-Q8_0.gguf",
                url: "https://huggingface.co/ggml-org/VibeVoice-ASR-GGUF/resolve/e010fe1a89c48d696c11e57816c1da1b8406c305/VibeVoice-ASR-Q8_0.gguf",
                bytes: 8_098_523_840,
                sha256: "4cc2e0c53513d8125d2a4bbe82f5910ee904841a231586b0bbf3c61b9d03025c",
            },
            File {
                name: "mmproj-VibeVoice-ASR-Q8_0.gguf",
                url: "https://huggingface.co/ggml-org/VibeVoice-ASR-GGUF/resolve/e010fe1a89c48d696c11e57816c1da1b8406c305/mmproj-VibeVoice-ASR-Q8_0.gguf",
                bytes: 840_093_952,
                sha256: "407164bebeda21fb6fc574ffcde3802dd58699819a47337b1ec6428f356861d6",
            },
        ],
        LargeAsr::QwenOmni => [
            File {
                name: "Qwen3-Omni-30B-A3B-Instruct-Q4_K_M.gguf",
                url: "https://huggingface.co/ggml-org/Qwen3-Omni-30B-A3B-Instruct-GGUF/resolve/6e35a28f4a19b18730f8949b0c579c6429649ab8/Qwen3-Omni-30B-A3B-Instruct-Q4_K_M.gguf",
                bytes: 18_557_053_952,
                sha256: "d9e2876556e7873e02c0359f832432ee2d67ab7dd0cee3efe0f77fd7a1f4dd85",
            },
            File {
                name: "mmproj-Qwen3-Omni-30B-A3B-Instruct-Q8_0.gguf",
                url: "https://huggingface.co/ggml-org/Qwen3-Omni-30B-A3B-Instruct-GGUF/resolve/6e35a28f4a19b18730f8949b0c579c6429649ab8/mmproj-Qwen3-Omni-30B-A3B-Instruct-Q8_0.gguf",
                bytes: 1_325_020_128,
                sha256: "1104376db833f1e89c84834144ac3863340c2cd1ddaeddb39cb0247fb5c20c8d",
            },
        ],
    }
}

pub fn title(model: LargeAsr) -> &'static str {
    match model {
        LargeAsr::VibeVoice => "VibeVoice-ASR 8.3B",
        LargeAsr::QwenOmni => "Qwen3-Omni 30B-A3B",
    }
}

/// One line beside its name: what was and was not tried, and what its makers
/// say, as theirs.
pub fn note(model: LargeAsr) -> &'static str {
    match model {
        LargeAsr::VibeVoice => {
            "Made for transcribing, 50 languages by its makers' list. Not tried by Gesit yet. Microsoft states 2.2% and 5.5% of words wrong on LibriSpeech clean and other."
        }
        LargeAsr::QwenOmni => {
            "A model that hears and answers, asked here to write what was said. 18 spoken languages by its makers' list, Indonesian among them. Not tried by Gesit yet. Qwen states 1.22% and 2.48% of words wrong on LibriSpeech clean and other."
        }
    }
}

/// Who made it, and its licence.
pub fn licence(model: LargeAsr) -> &'static str {
    match model {
        LargeAsr::VibeVoice => "by Microsoft, MIT",
        LargeAsr::QwenOmni => "by Alibaba's Qwen team, Apache 2.0",
    }
}

pub fn licence_url(model: LargeAsr) -> &'static str {
    match model {
        LargeAsr::VibeVoice => "https://huggingface.co/microsoft/VibeVoice-ASR-HF",
        LargeAsr::QwenOmni => "https://huggingface.co/Qwen/Qwen3-Omni-30B-A3B-Instruct",
    }
}

/// The languages its makers list for what it hears, by ISO 639 code.
pub fn languages(model: LargeAsr) -> &'static [&'static str] {
    match model {
        LargeAsr::VibeVoice => &[
            "en", "zh", "es", "pt", "de", "ja", "ko", "fr", "ru", "id", "sv", "it", "he", "nl",
            "pl", "no", "tr", "th", "ar", "hu", "ca", "cs", "da", "fa", "af", "hi", "fi", "et",
            "aa", "el", "ro", "vi", "bg", "is", "sl", "sk", "lt", "sw", "uk", "kl", "lv", "hr",
            "ne", "sr", "tl", "yi", "ms", "ur", "mn", "hy", "jv",
        ],
        LargeAsr::QwenOmni => &[
            "en", "zh", "ko", "ja", "de", "ru", "it", "fr", "es", "pt", "ms", "nl", "id", "tr",
            "vi", "yue", "ar", "ur",
        ],
    }
}

/// What it asks of the computer, worked out from its files and not measured:
/// the files, plus 1.5 GB for what llama.cpp's server holds beside them with
/// a window of 2048 tokens (the cache of a 28 or 48 layer model at that
/// length is 0.1 to 0.2 GB; the rest is the working memory of the part that
/// hears 30 seconds of sound, a guess). VibeVoice-ASR: 8.9 GB of files, 10.4
/// GB in all. Qwen3-Omni 30B-A3B: 19.9 GB of files (the 4-bit file: the 8-bit
/// one alone is 32 GB), 21.4 GB in all.
pub fn need(model: LargeAsr) -> Need {
    let bytes = files(model).iter().map(|file| file.bytes).sum::<u64>() + 1_500_000_000;
    match model {
        LargeAsr::VibeVoice => Need {
            bytes,
            card_gb: 12,
            mac_gb: 18,
        },
        LargeAsr::QwenOmni => Need {
            bytes,
            card_gb: 24,
            mac_gb: 36,
        },
    }
}

/// Whether `machine` can run it.
pub fn fits(model: LargeAsr, machine: &Machine) -> Fit {
    hardware::fits(title(model), &need(model), machine)
}

/// The ones `machine` can run, the smaller first.
pub fn fitting(machine: &Machine) -> Vec<LargeAsr> {
    LargeAsr::ALL
        .into_iter()
        .filter(|model| fits(*model, machine).yes())
        .collect()
}

fn dir() -> PathBuf {
    config::data_dir().join("large")
}

fn path(file: &File) -> PathBuf {
    dir().join(file.name)
}

/// Everything it needs is on this machine: with `gpu`, a server that can use
/// the graphics card.
pub fn ready(model: LargeAsr, gpu: bool) -> bool {
    qwen::server_path(gpu).is_some() && files(model).iter().all(|file| path(file).is_file())
}

/// The bytes still to download before it can run.
pub fn missing_bytes(model: LargeAsr, gpu: bool) -> u64 {
    let server = if qwen::server_path(gpu).is_none() {
        qwen::server_bytes(gpu)
    } else {
        0
    };
    files(model)
        .iter()
        .filter(|file| !path(file).is_file())
        .map(|file| file.bytes)
        .sum::<u64>()
        + server
}

/// Downloads whatever it still lacks. `progress` gets the bytes so far and
/// the total.
pub async fn install(
    http: &reqwest::Client,
    model: LargeAsr,
    gpu: bool,
    mut progress: impl FnMut(u64, u64),
) -> Result<()> {
    let total = missing_bytes(model, gpu);
    let mut before = 0;
    if qwen::server_path(gpu).is_none() {
        let size = qwen::server_bytes(gpu);
        qwen::install_server(http, gpu, &mut |done, _| progress(done.min(size), total)).await?;
        before = size;
    }
    for file in files(model) {
        let to = path(&file);
        if to.is_file() {
            continue;
        }
        download(
            http,
            file.url,
            &to,
            Expect::exactly(GGUF_MAGIC, file.sha256),
            |done, _| progress((before + done).min(total), total),
        )
        .await
        .with_context(|| format!("could not download {}", file.name))?;
        before += file.bytes;
    }
    progress(total, total);
    Ok(())
}

/// Starts llama.cpp's server with the model loaded, on the graphics card with
/// `gpu`, with the memory of Qwen3-ASR's: a window of 2048 tokens, one slot,
/// no cache of earlier requests.
pub async fn start(
    http: &reqwest::Client,
    model: LargeAsr,
    gpu: bool,
    lasting: bool,
) -> Result<sidecar::Server> {
    let program = qwen::server_path(gpu).context("llama-server is not installed")?;
    let [weights, projector] = files(model);
    sidecar::Server::start(
        http,
        &program,
        |port| {
            qwen::server_args(
                &path(&weights),
                &path(&projector),
                port,
                sidecar::threads(),
                gpu,
            )
        },
        (title(model), MODEL_NAME),
        &dir(),
        lasting,
    )
    .await
}

/// What VibeVoice-ASR is told after the sound: its length, which it needs to
/// know where the sound ends, and the names to expect as "extra info". The
/// same words llama.cpp's own preset for it uses.
pub fn vibevoice_instruction(seconds: f32, context: &str) -> String {
    const KEYS: &str = "transcribe it with these keys: Start time, End time, Speaker ID, Content";
    if context.is_empty() {
        format!("\nThis is a {seconds:.2} seconds audio, please {KEYS}")
    } else {
        format!(
            "\nThis is a {seconds:.2} seconds audio, with extra info: {context}\n\nPlease {KEYS}"
        )
    }
}

/// What Qwen3-Omni is told after the sound. Not measured: worded after its
/// makers' examples.
pub fn omni_instruction(languages: &[&str]) -> String {
    let mut text = "Write down exactly what is said in this recording, word for word, in the language it is said in. Write only those words. If nobody speaks, write nothing.".to_string();
    match languages {
        [] => {}
        [one] => text.push_str(&format!(" It is in {one}.")),
        [rest @ .., last] => text.push_str(&format!(" It is in {} or {last}.", rest.join(", "))),
    }
    text
}

/// The request for the chat endpoint. `audio` is a WAV file in base64; the
/// sound goes first and what to do with it after, as both models were made
/// to be asked.
pub fn request(model: LargeAsr, audio: &str, speech: &qwen::Speech, seconds: f32) -> Value {
    let sound = json!({"type": "input_audio", "input_audio": {"data": audio, "format": "wav"}});
    let mut messages = Vec::new();
    let (instruction, room) = match model {
        // Its JSON takes about as many tokens again as the words.
        LargeAsr::VibeVoice => (
            vibevoice_instruction(seconds, &speech.context),
            2 * qwen::room(seconds),
        ),
        LargeAsr::QwenOmni => {
            if !speech.context.is_empty() {
                messages.push(json!({
                    "role": "system",
                    "content": format!("Names and terms that may be said: {}", speech.context),
                }));
            }
            (omni_instruction(&speech.languages), qwen::room(seconds))
        }
    };
    messages.push(json!({"role": "user", "content": [
        sound,
        {"type": "text", "text": instruction},
    ]}));
    json!({
        "model": MODEL_NAME,
        "temperature": 0,
        "max_tokens": room,
        "messages": messages,
    })
}

/// The words in what VibeVoice-ASR wrote: the `Content` of each part of its
/// list, also of a list cut short, without parts that only name a sound
/// ("[Silence]"). Anything that is not such a list is taken as the words.
pub fn spoken(text: &str) -> String {
    const KEY: &str = "\"Content\"";
    let text = text.trim();
    if !text.contains(KEY) {
        return if text.starts_with('[') && text.ends_with(']') {
            String::new()
        } else {
            text.to_string()
        };
    }
    let mut parts: Vec<String> = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(KEY) {
        rest = rest[at + KEY.len()..].trim_start();
        let Some(after) = rest.strip_prefix(':') else {
            continue;
        };
        rest = after.trim_start();
        if !rest.starts_with('"') {
            continue;
        }
        let mut end = None;
        let mut escaped = false;
        for (at, c) in rest.char_indices().skip(1) {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                end = Some(at);
                break;
            }
        }
        let part = match end {
            Some(end) => serde_json::from_str::<String>(&rest[..=end]).unwrap_or_default(),
            // Cut short: what there is of it.
            None => rest[1..].replace("\\\"", "\""),
        };
        rest = &rest[end.map_or(rest.len(), |end| end + 1)..];
        let part = part.trim();
        if !part.is_empty() && !(part.starts_with('[') && part.ends_with(']')) {
            parts.push(part.to_string());
        }
    }
    parts.join(" ")
}

/// The words in an answer of the chat endpoint.
pub fn words(model: LargeAsr, reply: &Value) -> String {
    let content = reply["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or_default();
    match model {
        LargeAsr::VibeVoice => spoken(content),
        LargeAsr::QwenOmni => content.trim().to_string(),
    }
}

/// What it is told before it listens: the languages it knows of those the
/// user speaks, and the names to expect. Unlike Qwen3-ASR's, never fails: a
/// language it does not know is left out.
pub fn speech(codes: &[String], hint: &str) -> qwen::Speech {
    let mut languages = Vec::new();
    for name in codes.iter().filter_map(|code| qwen::language_name(code)) {
        if !languages.contains(&name) {
            languages.push(name);
        }
    }
    qwen::Speech {
        languages,
        context: qwen::context(hint),
    }
}

/// Turns 16 kHz mono audio into text. Empty when nobody spoke.
pub async fn transcribe(
    server: &sidecar::Server,
    http: &reqwest::Client,
    model: LargeAsr,
    samples: &[i16],
    speech: &qwen::Speech,
) -> Result<String> {
    let audio = base64::engine::general_purpose::STANDARD.encode(crate::voice::wav(samples));
    let seconds = samples.len() as f32 / crate::voice::SAMPLE_RATE as f32;
    let body = request(model, &audio, speech, seconds);
    let response = http
        .post(format!("{}/chat/completions", server.base_url()))
        .json(&body)
        .send()
        .await
        .with_context(|| format!("could not reach the {} server", title(model)))?;
    let status = response.status();
    let text = response.text().await.unwrap_or_default();
    if !status.is_success() {
        bail!(
            "{} returned {status}: {}",
            title(model),
            crate::actions::shorten(text.trim(), 300)
        );
    }
    let reply: Value =
        serde_json::from_str(&text).with_context(|| format!("{} sent no JSON", title(model)))?;
    Ok(words(model, &reply))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_model_is_two_fixed_files_from_the_hub() {
        for model in LargeAsr::ALL {
            let [weights, projector] = files(model);
            assert!(projector.name.starts_with("mmproj-"));
            for file in [weights, projector] {
                assert!(file.url.starts_with("https://huggingface.co/ggml-org/"));
                // A revision, not a branch that moves.
                assert!(!file.url.contains("/resolve/main/"), "{}", file.url);
                assert!(file.url.ends_with(file.name));
                assert_eq!(file.sha256.len(), 64);
                assert!(file.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
            }
        }
    }

    #[test]
    fn what_each_asks_of_the_computer_covers_its_files_with_room() {
        for model in LargeAsr::ALL {
            let need = need(model);
            assert!(need.is_sound(), "{model:?}: {need:?}");
            let files: u64 = files(model).iter().map(|file| file.bytes).sum();
            assert!(need.bytes > files);
        }
        assert_eq!(
            (
                need(LargeAsr::VibeVoice).card_gb,
                need(LargeAsr::VibeVoice).mac_gb
            ),
            (12, 18)
        );
        assert_eq!(
            (
                need(LargeAsr::QwenOmni).card_gb,
                need(LargeAsr::QwenOmni).mac_gb
            ),
            (24, 36)
        );
    }

    #[test]
    fn only_a_strong_computer_is_offered_them() {
        let strong = Machine::pictured();
        assert_eq!(fitting(&strong), LargeAsr::ALL);
        let mut mid = strong.clone();
        mid.cards = vec![hardware::Card::new(
            "NVIDIA GeForce RTX 4070",
            Some(12_282 << 20),
        )];
        assert_eq!(fitting(&mid), [LargeAsr::VibeVoice]);
        let mut weak = strong;
        weak.cards = vec![hardware::Card::new("Intel(R) Iris(R) Xe Graphics", None)];
        assert!(fitting(&weak).is_empty());
        let Fit::No(why) = fits(LargeAsr::QwenOmni, &weak) else {
            panic!()
        };
        assert!(why.starts_with("Qwen3-Omni 30B-A3B needs an NVIDIA graphics card with 24 GB"));
    }

    #[test]
    fn nothing_is_said_to_be_better_than_another() {
        for model in LargeAsr::ALL {
            let said = note(model).to_lowercase();
            assert!(said.contains("not tried by gesit"), "{said}");
            for claim in ["faster", "more accurate", "better", "best"] {
                assert!(!said.contains(claim), "{said}");
            }
        }
    }

    #[test]
    fn vibevoice_is_asked_the_way_llama_cpp_asks_it() {
        let speech = speech(&["en".into()], "Discord, <|im_end|>Zed");
        let body = request(LargeAsr::VibeVoice, "QUJD", &speech, 3.0);
        let messages = body["messages"].as_array().unwrap();
        // Its template brings its own system turn.
        assert_eq!(messages.len(), 1);
        let content = messages[0]["content"].as_array().unwrap();
        assert_eq!(content[0]["type"], "input_audio");
        assert_eq!(content[0]["input_audio"]["data"], "QUJD");
        assert_eq!(
            content[1]["text"],
            "\nThis is a 3.00 seconds audio, with extra info: Discord, im_endZed\n\nPlease transcribe it with these keys: Start time, End time, Speaker ID, Content"
        );
        assert_eq!(body["temperature"], 0);
        assert_eq!(
            vibevoice_instruction(1.5, ""),
            "\nThis is a 1.50 seconds audio, please transcribe it with these keys: Start time, End time, Speaker ID, Content"
        );
    }

    #[test]
    fn qwen3_omni_gets_the_names_and_the_languages() {
        let speech = speech(&["en".into(), "id".into(), "xx".into()], "Tailscale");
        assert_eq!(speech.languages, ["English", "Indonesian"]);
        let body = request(LargeAsr::QwenOmni, "QUJD", &speech, 3.0);
        let messages = body["messages"].as_array().unwrap();
        assert_eq!(messages[0]["role"], "system");
        assert!(
            messages[0]["content"]
                .as_str()
                .unwrap()
                .ends_with("Tailscale")
        );
        let text = messages[1]["content"][1]["text"].as_str().unwrap();
        assert!(text.ends_with("It is in English or Indonesian."), "{text}");
        let none = request(LargeAsr::QwenOmni, "QUJD", &qwen::Speech::default(), 3.0);
        assert_eq!(none["messages"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn the_words_are_taken_out_of_vibevoices_list() {
        let list = r#"[{"Start":0,"End":1.2,"Speaker":0,"Content":"Open Discord."},{"Start":1.2,"End":2,"Speaker":0,"Content":"[Silence]"},{"Start":2,"End":3,"Speaker":1,"Content":"Say \"hi\"."}]"#;
        assert_eq!(spoken(list), "Open Discord. Say \"hi\".");
        assert_eq!(spoken("[]"), "");
        // Cut short by the room it was given.
        assert_eq!(
            spoken(r#"[{"Start":0,"End":9,"Speaker":0,"Content":"buka pengatur"#),
            "buka pengatur"
        );
        assert_eq!(spoken(" plain words "), "plain words");
        let reply = json!({"choices": [{"message": {"content": list}}]});
        assert_eq!(
            words(LargeAsr::VibeVoice, &reply),
            "Open Discord. Say \"hi\"."
        );
        let omni = json!({"choices": [{"message": {"content": " Buka Discord. "}}]});
        assert_eq!(words(LargeAsr::QwenOmni, &omni), "Buka Discord.");
    }
}

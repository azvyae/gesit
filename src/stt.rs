//! Speech to text. Gesit hears English, with one of two engines:
//! Parakeet (`parakeet.rs`), a program beside Gesit downloaded once, which
//! it starts with everywhere, or, where `voice.engine` names it, the
//! recognizer of the system (`system_stt.rs`, Windows and macOS).

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::config::{self, Engine, Voice};
use crate::{crisp, parakeet, sidecar, system_stt};

/// What the user is told when the engine in their settings is one Gesit no
/// longer has (`was`).
pub fn retired_note(was: &str) -> String {
    format!(
        "{was} is no longer part of Gesit. Parakeet, which is made for English, turns your voice into text now."
    )
}

/// The Whisper models an earlier Gesit downloaded: their folder and what
/// they take up. Nothing reads them any more, and Gesit leaves them alone.
pub fn old_models() -> Option<(PathBuf, u64)> {
    old_models_in(&config::data_dir().join("models"))
}

fn old_models_in(dir: &Path) -> Option<(PathBuf, u64)> {
    let bytes: u64 = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            name.starts_with("ggml-") && name.ends_with(".bin")
        })
        .filter_map(|entry| entry.metadata().ok())
        .map(|meta| meta.len())
        .sum();
    (bytes > 0).then(|| (dir.to_path_buf(), bytes))
}

/// What a downloaded file has to be before it is kept.
#[derive(Debug, Clone, Copy)]
pub struct Expect<'a> {
    /// The bytes the file begins with.
    pub magic: &'a [u8],
    /// Its SHA-256 in hexadecimal, where the file is a fixed one.
    pub sha256: Option<&'a str>,
}

impl<'a> Expect<'a> {
    pub const fn exactly(magic: &'a [u8], sha256: &'a str) -> Self {
        Self {
            magic,
            sha256: Some(sha256),
        }
    }
}

/// A digest as it is written in checksum lists.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Downloads a file that must be what `expect` says. `progress` gets the
/// bytes so far and the total.
pub async fn download(
    http: &reqwest::Client,
    url: &str,
    path: &Path,
    expect: Expect<'_>,
    mut progress: impl FnMut(u64, Option<u64>),
) -> Result<()> {
    let magic = expect.magic;
    use futures_util::StreamExt;
    use tokio::io::AsyncWriteExt;

    if let Some(dir) = path.parent() {
        tokio::fs::create_dir_all(dir)
            .await
            .with_context(|| format!("could not create {}", dir.display()))?;
    }
    // Written beside the final name, so a file that exists is always whole.
    // Held by whoever downloads it: Gesit and its settings window may both
    // want the same file, and two that write into one would spoil it.
    let partial = path.with_extension("part");
    let held = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&partial)
        .with_context(|| format!("could not write {}", partial.display()))?;
    if let Err(std::fs::TryLockError::WouldBlock) = held.try_lock() {
        bail!("this is being downloaded already: wait for that to finish");
    }
    let response = http
        .get(url)
        .send()
        .await
        .with_context(|| format!("could not reach {url}"))?;
    if !response.status().is_success() {
        bail!("{url} answered {}", response.status());
    }
    let total = response.content_length();
    held.set_len(0)
        .with_context(|| format!("could not write {}", partial.display()))?;
    let mut file = tokio::fs::File::from_std(held);
    let mut stream = response.bytes_stream();
    let (mut done, mut head) = (0u64, Vec::<u8>::new());
    let mut digest = ring::digest::Context::new(&ring::digest::SHA256);
    let result: Result<()> = async {
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.context("the download was interrupted")?;
            if head.len() < magic.len() {
                head.extend(chunk.iter().take(magic.len() - head.len()));
            }
            if expect.sha256.is_some() {
                digest.update(&chunk);
            }
            file.write_all(&chunk).await?;
            done += chunk.len() as u64;
            progress(done, total);
        }
        file.flush().await?;
        if head != magic {
            bail!("{url} did not send the file that was expected");
        }
        if total.is_some_and(|total| total != done) {
            bail!("the download stopped early");
        }
        if let Some(wanted) = expect.sha256
            && !hex(digest.finish().as_ref()).eq_ignore_ascii_case(wanted)
        {
            bail!("{url} sent a file that is not the one Gesit was built to use");
        }
        Ok(())
    }
    .await;
    drop(file);
    if let Err(e) = result {
        let _ = tokio::fs::remove_file(&partial).await;
        return Err(e);
    }
    tokio::fs::rename(&partial, path).await?;
    Ok(())
}

/// Removes what speech recognisers write for sound that is not speech,
/// such as "[BLANK_AUDIO]" or "(music)", and the phrases they
/// invent for silence. What is left is what was said, or nothing.
pub fn clean_transcript(text: &str) -> String {
    /// Answers to silence and noise, already normalized. Whisper's, which
    /// a speech server may run.
    const INVENTED: &[&str] = &[
        "you",
        "thank you",
        "thanks for watching",
        "thank you for watching",
        "terima kasih",
        "terima kasih telah menonton",
        "terima kasih sudah menonton",
        "subtitles by the amara org community",
    ];
    let mut kept = String::new();
    let mut rest = text;
    while let Some(open) = rest.find(['[', '(']) {
        let close = if rest[open..].starts_with('[') {
            ']'
        } else {
            ')'
        };
        kept.push_str(&rest[..open]);
        match rest[open..].find(close) {
            Some(end) => {
                kept.push(' ');
                rest = &rest[open + end + 1..];
            }
            // Never closed: it is text after all.
            None => {
                kept.push_str(&rest[open..]);
                rest = "";
            }
        }
    }
    kept.push_str(rest);
    let kept = kept
        .replace('♪', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if INVENTED.contains(&crate::agent::normalize(&kept).as_str()) {
        return String::new();
    }
    collapse_repeats(&kept)
}

/// Speech models sometimes get stuck and write the same phrase over and
/// over. A phrase said three times in a row (a single word: four times) is
/// kept once.
pub fn collapse_repeats(text: &str) -> String {
    const LONGEST_PHRASE: usize = 16;
    let words: Vec<&str> = text.split_whitespace().collect();
    let keys: Vec<String> = words
        .iter()
        .map(|word| crate::agent::normalize(word))
        .collect();
    let mut kept: Vec<&str> = Vec::new();
    let mut at = 0;
    'words: while at < words.len() {
        for len in 1..=((words.len() - at) / 3).min(LONGEST_PHRASE) {
            let phrase = &keys[at..at + len];
            let mut times = 1;
            while keys.get(at + times * len..at + (times + 1) * len) == Some(phrase) {
                times += 1;
            }
            if times >= if len == 1 { 4 } else { 3 } {
                kept.extend(&words[at..at + len]);
                at += times * len;
                continue 'words;
            }
        }
        kept.push(words[at]);
        at += 1;
    }
    kept.join(" ")
}

/// The words of `text`: where each starts and ends, and its lowercase form.
fn words(text: &str) -> Vec<(usize, usize, String)> {
    let mut words: Vec<(usize, usize, String)> = Vec::new();
    let mut open = false;
    for (at, c) in text.char_indices() {
        if c.is_alphanumeric() {
            if !open {
                words.push((at, at, String::new()));
                open = true;
            }
            let word = words.last_mut().expect("a word was just opened");
            word.1 = at + c.len_utf8();
            word.2.extend(c.to_lowercase());
        } else {
            open = false;
        }
    }
    words
}

/// Applies the wake word. Returns the request, or None when what was heard
/// was not meant for Gesit. Without a wake word everything is a request.
/// One or two words may come before the wake word ("hey computer, ...").
pub fn addressed(text: &str, wake_word: &str) -> Option<String> {
    const WORDS_BEFORE: usize = 2;
    let text = text.trim();
    let wake: Vec<String> = words(wake_word).into_iter().map(|w| w.2).collect();
    if wake.is_empty() {
        return (!text.is_empty()).then(|| text.to_string());
    }
    let heard = words(text);
    for start in 0..=WORDS_BEFORE {
        let Some(window) = heard.get(start..start + wake.len()) else {
            break;
        };
        if window.iter().map(|w| &w.2).eq(wake.iter()) {
            let after = &text[window[window.len() - 1].1..];
            let request = after.trim_start_matches(|c: char| !c.is_alphanumeric());
            return (!request.is_empty()).then(|| request.trim_end().to_string());
        }
    }
    None
}

/// Reads a spoken answer to "may I?": yes, no, or neither. Only a short
/// utterance that opens with a clear yes or no counts; anything else is
/// treated as a new request, which waits its turn: the question stays open.
pub fn spoken_answer(text: &str) -> Option<bool> {
    const YES: &[&str] = &[
        "yes",
        "yeah",
        "yep",
        "yup",
        "ok",
        "okay",
        "sure",
        "allow",
        "approve",
        "approved",
        "go ahead",
        "do it",
        "ya",
        "iya",
        "boleh",
        "lanjut",
        "lanjutkan",
        "setuju",
        "oke",
    ];
    const NO: &[&str] = &[
        "no", "nope", "deny", "denied", "cancel", "stop", "don t", "do not", "tidak", "jangan",
        "batal", "nggak", "enggak", "gak", "ga",
    ];
    let said = crate::agent::normalize(text);
    if said.is_empty() || said.split(' ').count() > 4 {
        return None;
    }
    let opens_with = |phrases: &[&str]| {
        phrases
            .iter()
            .any(|p| said == *p || said.starts_with(&format!("{p} ")))
    };
    if opens_with(NO) {
        Some(false)
    } else if opens_with(YES) {
        Some(true)
    } else {
        None
    }
}

/// The display name of an application, from its desktop entry. None for
/// entries the menu does not show.
#[cfg(any(target_os = "linux", test))]
pub fn entry_name(entry: &str) -> Option<String> {
    let mut name = None;
    let mut in_main = false;
    for line in entry.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_main = line == "[Desktop Entry]";
            continue;
        }
        if !in_main {
            continue;
        }
        match line.split_once('=') {
            Some(("Name", value)) => name = Some(value.trim().to_string()),
            Some(("NoDisplay" | "Hidden", "true")) => return None,
            Some(("Type", kind)) if kind != "Application" => return None,
            _ => {}
        }
    }
    name.filter(|n| !n.is_empty())
}

/// The hint for the speech model on this computer: the terms in the
/// settings, the words Gesit has learned, and the installed applications.
/// Reads a few folders, so not for an async thread.
pub fn hint(voice: &Voice) -> String {
    let mut own: Vec<String> = vec![voice.vocabulary.trim().trim_end_matches('.').to_string()];
    own.extend(crate::memory::Memory::load().words);
    own.retain(|term| !term.is_empty());
    let apps: Vec<String> = crate::context::apps()
        .into_iter()
        .map(|app| app.name)
        .collect();
    vocabulary(&own.join(", "), &apps)
}

/// The name an application goes by, from the file that stands for it in
/// the system's menu: `Safari.app` on a Mac, `Notepad.lnk` on Windows.
#[cfg(any(not(target_os = "linux"), test))]
pub fn app_name(file: &str, ending: &str) -> Option<String> {
    let name = file.strip_suffix(ending)?.trim();
    // Start menus are full of these, and nobody asks for them by voice.
    let noise = ["uninstall", "readme", "help", "website", "license"];
    let lower = name.to_lowercase();
    (!name.is_empty() && !noise.iter().any(|word| lower.contains(word))).then(|| name.to_string())
}

/// What the speech model is told to expect before it listens: the user's
/// own terms and the names of the installed applications, as many as fit.
/// Without it, "Chrome" or "Zed" come out as whatever everyday words sound
/// closest. Only names go in: a model that cannot make out the audio tends
/// to repeat words from its hint, so a sentence here would end up in what
/// the user is said to have said.
pub fn vocabulary(own: &str, apps: &[String]) -> String {
    const ROOM: usize = 600;
    let mut hint = String::new();
    let own = own.trim().trim_end_matches('.');
    if !own.is_empty() {
        hint.push_str(own);
    }
    for app in apps {
        // Long names are descriptions, not what anyone says.
        if app.len() > 24 || hint.len() + app.len() + 2 > ROOM {
            continue;
        }
        if !hint.is_empty() {
            hint.push_str(", ");
        }
        hint.push_str(app);
    }
    if !hint.is_empty() {
        hint.push('.');
    }
    hint
}

/// The speech-to-text engine in use.
pub enum Stt {
    /// Parakeet in its server, beside Gesit, and how it reads to the user.
    Beside(Box<sidecar::Server>, reqwest::Client, String),
    /// The recognizer of Windows or macOS.
    System(std::sync::Arc<system_stt::Recognizer>),
}

/// How an engine that was started reads: where it runs, and why not on the
/// graphics card.
pub fn running_label(name: &str, on_gpu: bool, missed: Option<&str>) -> String {
    match (on_gpu, missed) {
        (true, _) => format!("{name} on this machine's graphics card"),
        (false, None) => format!("{name} on this machine"),
        (false, Some(why)) => {
            format!("{name} on this machine's processor; the graphics card was not used: {why}")
        }
    }
}

/// Starts an engine's server: on the graphics card where its build is here,
/// and on the processor when the card does not work out. Being heard
/// matters more than being quick.
async fn start_beside<F>(
    name: &str,
    have_gpu: bool,
    start: impl Fn(bool) -> F,
) -> Result<(Box<sidecar::Server>, String)>
where
    F: Future<Output = Result<sidecar::Server>>,
{
    let missed = if !have_gpu {
        Some("its build for the graphics card is not here".to_string())
    } else {
        match start(true).await {
            Ok(server) => return Ok((Box::new(server), running_label(name, true, None))),
            Err(e) => Some(format!("{e:#}")),
        }
    };
    let server = start(false).await?;
    Ok((
        Box::new(server),
        running_label(name, false, missed.as_deref()),
    ))
}

impl Stt {
    /// Fails fast, before anything slow, when voice cannot work here.
    pub fn check(voice: &Voice) -> Result<()> {
        match voice.engine() {
            Engine::Parakeet => {
                let model = &parakeet::MODEL;
                if !model.ready(false) && !model.available(false) {
                    bail!("{} has no ready-made program for this computer", model.name);
                }
                Ok(())
            }
            Engine::System if !system_stt::OFFERED => bail!(
                "this system has no speech recognition that Gesit can use: choose Parakeet in the settings, Voice"
            ),
            Engine::System => Ok(()),
        }
    }

    /// Gets the engine ready. For Parakeet it means starting its server and
    /// waiting until the model is loaded; with `lasting`, a server that is
    /// running already is used instead, and it can be left for the Gesit
    /// that starts in this one's place.
    ///
    /// Parakeet is downloaded first when it is not here, with the build of
    /// its server for the graphics card, which runs on the processor too:
    /// `on_download` is told the bytes so far and the total, the first time
    /// with 0 and before anything is fetched.
    pub async fn open(
        voice: &Voice,
        http: &reqwest::Client,
        lasting: bool,
        mut on_download: impl FnMut(u64, u64),
    ) -> Result<Self> {
        Self::check(voice)?;
        // Reads a few folders.
        let hint = {
            let voice = voice.clone();
            tokio::task::spawn_blocking(move || hint(&voice))
                .await
                .unwrap_or_default()
        };
        if voice.engine() == Engine::System {
            let recognizer =
                tokio::task::spawn_blocking(move || system_stt::Recognizer::open(&hint))
                    .await
                    .context("starting the system's speech recognition was interrupted")??;
            return Ok(Stt::System(std::sync::Arc::new(recognizer)));
        }
        let model = &parakeet::MODEL;
        if !model.ready(true)
            && let Err(e) = fetch(model, http, true, &mut on_download).await
        {
            // The processor's build will do to be heard: it is fetched
            // below where it is not here either.
            crate::log!(
                "the build of {} for the graphics card was not downloaded: {e:#}",
                model.name
            );
        }
        if !model.ready(false) {
            fetch(model, http, false, &mut on_download).await?;
        }
        let (card, have) = (voice.gpu_device, model.ready(true));
        let (server, label) = start_beside(model.name, have, |gpu| {
            model.start(http, gpu.then_some(card), &[], lasting)
        })
        .await?;
        Ok(Stt::Beside(server, http.clone(), label))
    }

    /// Keeps an engine's server running after this is dropped: for a Gesit
    /// that starts over, whose next process then hears at once.
    pub fn leave(&self) {
        if let Stt::Beside(server, ..) = self {
            server.leave();
        }
    }

    /// The engine in these settings runs as a server that a Gesit starting
    /// over could take from the one before it.
    pub fn lasts(voice: &Voice) -> bool {
        voice.engine() == Engine::Parakeet
    }

    pub fn label(&self) -> String {
        match self {
            Stt::Beside(_, _, label) => label.clone(),
            Stt::System(recognizer) => recognizer.label(),
        }
    }

    /// Turns 16 kHz mono audio into text. Empty when nothing was said. With
    /// live commands on, `words` are the ones to expect.
    pub async fn transcribe(
        &self,
        _voice: &Voice,
        samples: Vec<i16>,
        words: Option<&str>,
    ) -> Result<String> {
        let text = match self {
            Stt::Beside(server, http, _) => server.transcribe(http, &samples).await?,
            Stt::System(recognizer) => {
                let recognizer = recognizer.clone();
                tokio::task::spawn_blocking(move || recognizer.transcribe(&samples))
                    .await
                    .context("transcription was interrupted")??
            }
        };
        // "Up up up" is three live commands. Where the model got stuck on one,
        // `Live::read` sees to it, with the length of the voice to go by.
        Ok(match words {
            Some(_) => text,
            None => clean_transcript(&text),
        })
    }
}

/// Downloads the engine Gesit starts with, telling how far it is. With
/// `gpu`, its server is the build for the graphics card.
async fn fetch(
    model: &crisp::Model,
    http: &reqwest::Client,
    gpu: bool,
    on_download: &mut impl FnMut(u64, u64),
) -> Result<()> {
    let total = model.missing_bytes(gpu);
    on_download(0, total);
    crate::log!("downloading {} ({} MB)", model.name, total / 1_000_000);
    let mut last_tenth = 0;
    model
        .install(http, gpu, |done, total| {
            let tenth = (done * 10).checked_div(total).unwrap_or(0);
            if tenth > last_tenth {
                last_tenth = tenth;
                crate::log!("{}: {}%", model.name, tenth * 10);
            }
            on_download(done, total);
        })
        .await
}

/// How the engine in the config reads to the user.
pub fn engine_label(voice: &Voice) -> String {
    match voice.engine() {
        Engine::Parakeet => format!("{} on this computer", parakeet::MODEL.name),
        Engine::System => system_stt::TITLE.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_application_is_named_by_its_menu_file() {
        assert_eq!(app_name("Safari.app", ".app").as_deref(), Some("Safari"));
        assert_eq!(
            app_name("Visual Studio Code.lnk", ".lnk").as_deref(),
            Some("Visual Studio Code")
        );
        assert_eq!(app_name("Uninstall Foo.lnk", ".lnk"), None);
        assert_eq!(app_name("desktop.ini", ".lnk"), None);
        assert_eq!(app_name(".app", ".app"), None);
    }

    #[test]
    fn a_checksum_is_written_in_small_hexadecimal() {
        assert_eq!(hex(&[0x00, 0x0f, 0xa5, 0xff]), "000fa5ff");
        let digest = ring::digest::digest(&ring::digest::SHA256, b"abc");
        assert_eq!(
            hex(digest.as_ref()),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn a_retired_engine_is_named_with_what_comes_after_it() {
        let note = retired_note("Whisper");
        assert!(note.starts_with("Whisper is no longer part of Gesit. Parakeet"));
        assert!(note.ends_with("into text now."));
    }

    #[test]
    fn old_whisper_models_are_found_and_stay() {
        let dir = std::env::temp_dir().join(format!("gesit-old-models-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(old_models_in(&dir), None);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("notes.txt"), "mine").unwrap();
        assert_eq!(old_models_in(&dir), None);
        let model = dir.join("ggml-base-q5_1.bin");
        std::fs::write(&model, "lmgg").unwrap();
        assert_eq!(old_models_in(&dir), Some((dir.clone(), 4)));
        assert!(model.is_file());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_engine_is_parakeet_unless_the_system_is_named() {
        let voice = Voice::default();
        assert_eq!(voice.engine(), Engine::Parakeet);
        assert!(Stt::lasts(&voice));
        assert!(engine_label(&voice).starts_with("Parakeet"));
    }

    #[tokio::test]
    async fn a_file_is_downloaded_by_one_at_a_time() {
        let dir = std::env::temp_dir().join(format!("gesit-download-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let held = std::fs::File::create(dir.join("model.part")).unwrap();
        held.lock().unwrap();
        let expect = Expect::exactly(b"GGUF", "");
        let path = dir.join("model.gguf");
        let url = "http://127.0.0.1:9/model.gguf";
        let error = download(&reqwest::Client::new(), url, &path, expect, |_, _| {})
            .await
            .unwrap_err();
        assert!(error.to_string().contains("already"), "{error}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_started_engine_says_where_it_runs() {
        assert_eq!(
            running_label("Parakeet", true, None),
            "Parakeet on this machine's graphics card"
        );
        assert_eq!(
            running_label("Parakeet", false, None),
            "Parakeet on this machine"
        );
        let missed = running_label("Parakeet", false, Some("no Vulkan"));
        assert!(missed.contains("processor") && missed.ends_with("no Vulkan"));
    }

    #[test]
    fn nothing_is_left_of_the_settings_of_old_engines() {
        let voice = config::Config::parse(
            "provider = \"c\"\n[providers.c]\nkind = \"claude-code\"\n[voice]\nengine = \"fun-asr\"\ngpu = false\nlanguage = \"id\"\n",
        )
        .unwrap()
        .voice;
        assert_eq!(voice.engine(), Engine::Parakeet);
        assert_eq!(engine_label(&voice), "Parakeet on this computer");
    }

    #[test]
    fn sounds_and_invented_phrases_are_not_speech() {
        assert_eq!(clean_transcript(" [BLANK_AUDIO] "), "");
        assert_eq!(clean_transcript("(music playing)"), "");
        assert_eq!(clean_transcript("♪ ♪"), "");
        assert_eq!(clean_transcript("Thank you."), "");
        assert_eq!(clean_transcript(" Terima kasih telah menonton!"), "");
        assert_eq!(clean_transcript("you"), "");
    }

    #[test]
    fn what_was_said_survives_cleaning() {
        assert_eq!(
            clean_transcript(" Open the calculator. [typing]"),
            "Open the calculator."
        );
        assert_eq!(
            clean_transcript("(coughs) buka   pengaturan"),
            "buka pengaturan"
        );
        // A bracket that never closes is text.
        assert_eq!(clean_transcript("type a ( please"), "type a ( please");
        assert_eq!(
            clean_transcript("Thank you, now close it"),
            "Thank you, now close it"
        );
    }

    #[test]
    fn a_phrase_the_model_got_stuck_on_is_kept_once() {
        assert_eq!(
            collapse_repeats(
                "that our country will take. In every ballot they can take, in every ballot they can take, in every ballot they can take,"
            ),
            "that our country will take. In every ballot they can take,"
        );
        assert_eq!(
            collapse_repeats(
                "Ask not what you can do. Ask not what you can do. Ask not what you can do. Ask not"
            ),
            "Ask not what you can do. Ask not"
        );
        assert_eq!(collapse_repeats("the the the the the end"), "the end");
        assert_eq!(clean_transcript("go go go go go go"), "go");
    }

    #[test]
    fn ordinary_repetition_in_speech_is_left_alone() {
        for said in [
            "no no no",
            "scroll down, scroll down",
            "type ha ha ha and press enter",
            "click it and then click it and then stop",
            "open the browser",
            "",
        ] {
            assert_eq!(collapse_repeats(said), said);
        }
    }

    #[test]
    fn a_short_yes_or_no_answers_a_waiting_action() {
        for yes in [
            "Yes.",
            "yes please",
            "Okay!",
            "go ahead",
            "Ya, lanjut",
            "Boleh",
        ] {
            assert_eq!(spoken_answer(yes), Some(true), "{yes}");
        }
        for no in [
            "No.",
            "no thanks",
            "Don't!",
            "cancel that",
            "Jangan",
            "tidak",
        ] {
            assert_eq!(spoken_answer(no), Some(false), "{no}");
        }
    }

    #[test]
    fn anything_else_is_not_an_answer() {
        for other in [
            "",
            "open the browser",
            "yesterday's file",
            "note this down",
            "okay so now open the settings and turn on dark mode",
            "yes and also delete everything in the folder",
        ] {
            assert_eq!(spoken_answer(other), None, "{other}");
        }
    }

    #[test]
    fn an_application_is_known_by_the_name_its_menu_entry_shows() {
        let entry = "[Desktop Entry]\nType=Application\nName=Google Chrome\nName[id]=Chrome\nExec=chrome\n\n[Desktop Action new]\nName=New Window\n";
        assert_eq!(entry_name(entry).as_deref(), Some("Google Chrome"));
        assert_eq!(
            entry_name("[Desktop Entry]\nName=Helper\nNoDisplay=true\n"),
            None
        );
        assert_eq!(
            entry_name("[Desktop Entry]\nType=Link\nName=A link\n"),
            None
        );
        assert_eq!(entry_name("[Other]\nName=Nope\n"), None);
    }

    #[test]
    fn the_vocabulary_is_names_only_and_stays_within_its_room() {
        let apps: Vec<String> = [
            "Google Chrome",
            "Zed",
            "A Very Long Descriptive Application Name",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        assert_eq!(
            vocabulary("Azvya, Gesit.", &apps),
            "Azvya, Gesit, Google Chrome, Zed."
        );
        assert_eq!(vocabulary("", &apps), "Google Chrome, Zed.");

        let many: Vec<String> = (0..500).map(|i| format!("Application {i}")).collect();
        let hint = vocabulary("", &many);
        assert!(hint.len() <= 601, "{}", hint.len());
        assert!(hint.ends_with('.'));
        assert_eq!(vocabulary("", &[]), "");
    }

    #[test]
    fn without_a_wake_word_everything_is_a_request() {
        assert_eq!(
            addressed(" open the browser ", "").as_deref(),
            Some("open the browser")
        );
        assert_eq!(addressed("   ", ""), None);
    }

    #[test]
    fn the_wake_word_opens_a_request_and_is_taken_off() {
        let wake = "computer";
        assert_eq!(
            addressed("Computer, open the browser.", wake).as_deref(),
            Some("open the browser.")
        );
        assert_eq!(
            addressed("Hey computer open settings", wake).as_deref(),
            Some("open settings")
        );
        assert_eq!(
            addressed("OK, hey COMPUTER: scroll down", wake).as_deref(),
            Some("scroll down")
        );
    }

    #[test]
    fn speech_without_the_wake_word_is_ignored() {
        let wake = "computer";
        assert_eq!(addressed("open the browser", wake), None);
        // Mentioned in passing, not addressed.
        assert_eq!(addressed("I think my old computer is slow", wake), None);
        // Part of another word.
        assert_eq!(addressed("computers are fun", wake), None);
        // The wake word alone asks for nothing.
        assert_eq!(addressed("Computer.", wake), None);
    }

    #[test]
    fn a_wake_word_can_be_several_words_in_any_script() {
        assert_eq!(
            addressed("Hai Gesit, buka pengaturan", "hai gesit").as_deref(),
            Some("buka pengaturan")
        );
        assert_eq!(
            addressed("Ökü, çalıştır", "ökü").as_deref(),
            Some("çalıştır")
        );
    }
}

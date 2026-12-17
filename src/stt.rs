//! Speech to text. By default it runs on this machine through whisper.cpp
//! (the `local-stt` feature) with a model that is downloaded once, so voice
//! works with nothing configured. `voice.engine` picks another engine:
//! Qwen3-ASR (`qwen.rs`), Parakeet (`parakeet.rs`) or Cohere Transcribe
//! (`cohere.rs`), also on this machine, or any OpenAI-compatible
//! speech-to-text endpoint.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::config::{self, Engine, Voice};

/// Where model names are downloaded from: one fixed state of the model
/// host, so that a name is the same file for everybody and for good.
pub const MODEL_HOST: &str =
    "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1";
/// How every whisper.cpp model file begins.
pub const MODEL_MAGIC: &[u8] = b"lmgg";

/// A whisper.cpp model the settings window offers.
pub struct Offer {
    pub name: &'static str,
    pub label: &'static str,
    /// What choosing it means for the user.
    pub note: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
}

/// The models offered, smallest first. Any other name the model host has
/// works too when written into the config by hand.
pub const OFFERS: &[Offer] = &[
    Offer {
        name: "tiny-q5_1",
        label: "Tiny",
        note: "Fastest, misses more words",
        bytes: 32_152_673,
        sha256: "818710568da3ca15689e31a743197b520007872ff9576237bda97bd1b469c3d7",
    },
    Offer {
        name: "base-q5_1",
        label: "Base",
        note: "Quick and good for clear English",
        bytes: 59_707_625,
        sha256: "422f1ae452ade6f30a004d7e5c6a43195e4433bc370bf23fac9cc591f01a8898",
    },
    Offer {
        name: "small-q5_1",
        label: "Small",
        note: "Better with accents and other languages",
        bytes: 190_085_487,
        sha256: "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
    },
    Offer {
        name: "medium-q5_0",
        label: "Medium",
        note: "More accurate, noticeably slower",
        bytes: 539_212_467,
        sha256: "19fea4b380c3a618ec4723c3eef2eb785ffba0d0538cf43f8f235e7b3b34220f",
    },
    Offer {
        name: "large-v3-turbo-q5_0",
        label: "Large v3 Turbo",
        note: "Most accurate, a second or two per request",
        bytes: 574_041_195,
        sha256: "394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2",
    },
];
/// Whether this build can transcribe without an endpoint.
pub const BUILT_IN: bool = cfg!(feature = "local-stt");
/// How this build's Whisper reaches the graphics card, when it was built
/// to: the other engines bring that with their own server.
pub const WHISPER_GPU: Option<&str> = if cfg!(feature = "cuda") {
    Some("CUDA")
} else if cfg!(feature = "vulkan") {
    Some("Vulkan")
} else if cfg!(feature = "metal") {
    Some("Metal")
} else {
    None
};

/// Where a configured model lives, and where to get it when it is missing.
#[derive(Debug, PartialEq)]
pub struct Model {
    pub path: PathBuf,
    pub url: Option<String>,
}

/// Resolves `voice.model`: a path stays a path, a name becomes a file in
/// Gesit's data directory that can be downloaded.
pub fn model(name: &str) -> Result<Model> {
    let name = name.trim();
    if name.contains(['/', '\\']) || name.ends_with(".bin") {
        let path = match name.strip_prefix("~/") {
            Some(rest) => config::home().join(rest),
            None => PathBuf::from(name),
        };
        return Ok(Model { path, url: None });
    }
    let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_');
    if name.is_empty() || !name.chars().all(plain) {
        bail!(
            "voice.model \"{name}\" is neither a model name such as base-q5_1 nor the path of a .bin file"
        );
    }
    let file = format!("ggml-{name}.bin");
    Ok(Model {
        url: Some(format!("{MODEL_HOST}/{file}")),
        path: config::data_dir().join("models").join(file),
    })
}

/// What a named model has to be: for the ones offered, exactly that file.
pub fn model_expect(name: &str) -> Expect<'static> {
    match OFFERS.iter().find(|offer| offer.name == name.trim()) {
        Some(offer) => Expect::exactly(MODEL_MAGIC, offer.sha256),
        None => Expect::starting(MODEL_MAGIC),
    }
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
    pub const fn starting(magic: &'a [u8]) -> Self {
        Self {
            magic,
            sha256: None,
        }
    }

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
    let response = http
        .get(url)
        .send()
        .await
        .with_context(|| format!("could not reach {url}"))?;
    if !response.status().is_success() {
        bail!("{url} answered {}", response.status());
    }
    let total = response.content_length();
    // Written beside the final name, so a file that exists is always whole.
    let partial = path.with_extension("part");
    let mut file = tokio::fs::File::create(&partial)
        .await
        .with_context(|| format!("could not write {}", partial.display()))?;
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
/// such as "[BLANK_AUDIO]" or "(music)", and the phrases Whisper invents
/// for silence. What is left is what was said, or nothing.
pub fn clean_transcript(text: &str) -> String {
    /// Whisper's answers to silence and noise, already normalized.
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

/// Whose words these are. A newer request from the same side makes one that
/// still waits for its turn pointless; one from another side does not.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Side {
    Microphone,
    Computer,
}

/// How a stretch of speech is to be turned into text.
#[derive(Debug, Clone, Copy)]
// Only Whisper, in this process, has use for the first two.
#[cfg_attr(not(feature = "local-stt"), allow(dead_code))]
pub struct How<'a> {
    pub from: Side,
    /// Quick listening: the language of a short request is not worked out
    /// anew but taken to be the one last heard.
    pub fast: bool,
    /// Live commands are on and these are the words to expect.
    pub words: Option<&'a str>,
}

impl How<'_> {
    pub const fn plain(from: Side) -> Self {
        Self {
            from,
            fast: false,
            words: None,
        }
    }
}

/// The speech-to-text engine in use.
pub enum Stt {
    /// A speech service, and the hint it is given with every request.
    Remote(reqwest::Client, String),
    #[cfg(feature = "local-stt")]
    Local(std::sync::Arc<local::Whisper>),
    /// An engine that runs as its own program beside Gesit, how it reads
    /// to the user, and the language it is told. Empty: it works that out.
    Beside(Box<crate::sidecar::Server>, reqwest::Client, String, String),
    /// Qwen3-ASR in its server, how it reads to the user, and what it is
    /// told before it listens: the languages to keep to, the names to
    /// expect.
    Qwen(
        Box<crate::sidecar::Server>,
        reqwest::Client,
        String,
        crate::qwen::Speech,
    ),
}

/// How an engine that was started reads: where it runs, and why not on the
/// graphics card when that was asked for.
pub fn running_label(name: &str, on_gpu: bool, missed: Option<&str>) -> String {
    match (on_gpu, missed) {
        (true, _) => format!("{name} on this machine's graphics card"),
        (false, None) => format!("{name} on this machine"),
        (false, Some(why)) => {
            format!("{name} on this machine's processor; the graphics card was not used: {why}")
        }
    }
}

/// Starts an engine's server: on the graphics card when that is asked for
/// and its build is here, and on the processor when the card does not work
/// out. Being heard matters more than being quick.
async fn start_beside<F>(
    name: &str,
    want_gpu: bool,
    have_gpu: bool,
    start: impl Fn(bool) -> F,
) -> Result<(Box<crate::sidecar::Server>, String)>
where
    F: Future<Output = Result<crate::sidecar::Server>>,
{
    let missed = if !want_gpu {
        None
    } else if !have_gpu {
        Some("its build for the graphics card is not downloaded yet (settings, Voice)".to_string())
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
            Engine::Whisper if !BUILT_IN => bail!(
                "this build has no whisper.cpp: choose another speech engine in the settings, or rebuild with the local-stt feature"
            ),
            // Any build will do to be heard: one for the graphics card that
            // is missing is made up for in `open`.
            Engine::Qwen if !crate::qwen::ready(voice.qwen_model, false) => bail!(
                "{} is not downloaded yet: open the settings, Voice, and press Download (or run `gesit setup {}`)",
                crate::qwen::title(voice.qwen_model),
                crate::setup::qwen_flag(voice.qwen_model)
            ),
            Engine::Qwen => crate::qwen::Speech::new(&voice.languages(), "").map(|_| ()),
            Engine::Parakeet if !crate::parakeet::ready(false) => bail!(
                "Parakeet is not downloaded yet: open the settings, Voice, and press Download (or run `gesit setup --parakeet`)"
            ),
            Engine::Cohere if !crate::cohere::ready(voice.cohere_model, false) => bail!(
                "{} is not downloaded yet: open the settings, Voice, and press Download (or run `gesit setup {}`)",
                crate::cohere::title(voice.cohere_model),
                crate::setup::cohere_flag(voice.cohere_model)
            ),
            Engine::Endpoint if voice.stt_base_url.is_none() => {
                bail!("the speech endpoint has no address: set it in the settings, Voice")
            }
            _ => Ok(()),
        }
    }

    /// Gets the engine ready. For whisper.cpp that means loading the model,
    /// after downloading it the first time; `on_download` is told the size
    /// in bytes before a download starts. For the engines that run beside
    /// Gesit it means starting their server and waiting until the model is
    /// loaded; with `lasting`, a server that is running already is used instead,
    /// and it can be left for the Gesit that starts in this one's place.
    pub async fn open(
        voice: &Voice,
        http: &reqwest::Client,
        lasting: bool,
        on_download: impl FnOnce(Option<u64>),
    ) -> Result<Self> {
        Self::check(voice)?;
        match voice.engine() {
            Engine::Endpoint => {
                let voice = voice.clone();
                let hint = tokio::task::spawn_blocking(move || hint(&voice))
                    .await
                    .unwrap_or_default();
                Ok(Stt::Remote(http.clone(), hint))
            }
            Engine::Qwen => {
                let size = voice.qwen_model;
                let spoken = voice.clone();
                let hint = tokio::task::spawn_blocking(move || hint(&spoken))
                    .await
                    .unwrap_or_default();
                let speech = crate::qwen::Speech::new(&voice.languages(), &hint)?;
                let have = crate::qwen::ready(size, true);
                let (server, label) =
                    start_beside(crate::qwen::title(size), voice.gpu, have, |gpu| {
                        crate::qwen::start(http, size, gpu, lasting)
                    })
                    .await?;
                Ok(Stt::Qwen(server, http.clone(), label, speech))
            }
            Engine::Parakeet => {
                let have = crate::parakeet::ready(true);
                let card = voice.gpu_device;
                let (server, label) = start_beside("Parakeet", voice.gpu, have, |gpu| {
                    crate::parakeet::start(http, gpu.then_some(card), lasting)
                })
                .await?;
                Ok(Stt::Beside(server, http.clone(), label, String::new()))
            }
            Engine::Cohere => {
                let size = voice.cohere_model;
                let spoken = voice.clone();
                let hint = tokio::task::spawn_blocking(move || hint(&spoken))
                    .await
                    .unwrap_or_default();
                let have = crate::cohere::ready(size, true);
                let card = voice.gpu_device;
                let hint = hint.as_str();
                let (server, label) =
                    start_beside(crate::cohere::title(size), voice.gpu, have, |gpu| {
                        crate::cohere::start(http, size, hint, gpu.then_some(card), lasting)
                    })
                    .await?;
                let language = crate::cohere::language(&voice.languages());
                Ok(Stt::Beside(server, http.clone(), label, language))
            }
            Engine::Whisper => Self::open_local(voice, http, on_download).await,
        }
    }

    #[cfg(feature = "local-stt")]
    async fn open_local(
        voice: &Voice,
        http: &reqwest::Client,
        on_download: impl FnOnce(Option<u64>),
    ) -> Result<Self> {
        let model = ensure_model(voice, http, on_download).await?;
        let languages = voice.languages();
        let spoken = voice.clone();
        let gpu = voice.gpu.then_some(voice.gpu_device);
        let whisper = tokio::task::spawn_blocking(move || {
            let hint = hint(&spoken);
            local::Whisper::load(&model, &languages, &hint, gpu)
        })
        .await
        .context("loading the speech model was interrupted")??;
        Ok(Stt::Local(std::sync::Arc::new(whisper)))
    }

    #[cfg(not(feature = "local-stt"))]
    async fn open_local(
        voice: &Voice,
        _http: &reqwest::Client,
        _on_download: impl FnOnce(Option<u64>),
    ) -> Result<Self> {
        // `check` has already refused this case.
        Self::check(voice)?;
        bail!("no speech-to-text engine")
    }

    /// Keeps an engine's server running after this is dropped: for a Gesit
    /// that starts over, whose next process then hears at once.
    pub fn leave(&self) {
        if let Stt::Beside(server, ..) | Stt::Qwen(server, ..) = self {
            server.leave();
        }
    }

    /// The engine in these settings runs as a server that a Gesit starting
    /// over could take from the one before it.
    pub fn lasts(voice: &Voice) -> bool {
        matches!(
            voice.engine(),
            Engine::Qwen | Engine::Parakeet | Engine::Cohere
        )
    }

    pub fn label(&self) -> String {
        match self {
            Stt::Remote(..) => "speech-to-text endpoint".into(),
            #[cfg(feature = "local-stt")]
            Stt::Local(whisper) => whisper.label(),
            Stt::Beside(_, _, label, _) | Stt::Qwen(_, _, label, _) => label.clone(),
        }
    }

    /// Turns 16 kHz mono audio into text. Empty when nothing was said.
    pub async fn transcribe(
        &self,
        voice: &Voice,
        samples: Vec<i16>,
        how: How<'_>,
    ) -> Result<String> {
        let text = match self {
            Stt::Remote(http, hint) => {
                let hint = how.words.unwrap_or(hint);
                crate::voice::transcribe(http, voice, hint, &samples).await?
            }
            #[cfg(feature = "local-stt")]
            Stt::Local(whisper) => {
                let whisper = whisper.clone();
                let (from, fast) = (how.from, how.fast);
                let words = how.words.map(str::to_string);
                tokio::task::spawn_blocking(move || {
                    whisper.transcribe(&samples, from, fast, words.as_deref())
                })
                .await
                .context("transcription was interrupted")??
            }
            Stt::Beside(server, http, _, language) => {
                server.transcribe_in(http, language, &samples).await?
            }
            Stt::Qwen(server, http, _, speech) => match how.words {
                Some(words) => {
                    let speech = speech.expecting(words);
                    crate::qwen::transcribe(server, http, &samples, &speech).await?
                }
                None => crate::qwen::transcribe(server, http, &samples, speech).await?,
            },
        };
        // "Up up up" is three live commands. Where the model got stuck on one,
        // `Live::read` sees to it, with the length of the voice to go by.
        Ok(match how.words {
            Some(_) => text,
            None => clean_transcript(&text),
        })
    }
}

/// How the engine in the config reads to the user.
pub fn engine_label(voice: &Voice) -> String {
    let card = if gpu_in_reach(voice) {
        ", on the graphics card"
    } else {
        ""
    };
    match voice.engine() {
        Engine::Whisper if BUILT_IN => {
            format!("Whisper on this computer ({}){card}", voice.model)
        }
        Engine::Whisper => "not available in this build".to_string(),
        Engine::Qwen => format!(
            "{} on this computer{card}",
            crate::qwen::title(voice.qwen_model)
        ),
        Engine::Parakeet => format!("Parakeet on this computer{card}"),
        Engine::Cohere => format!(
            "{} on this computer{card}",
            crate::cohere::title(voice.cohere_model)
        ),
        Engine::Endpoint => "the speech server in the settings".to_string(),
    }
}

/// The graphics card is asked for, and the engine in use has what it takes
/// to try it.
pub fn gpu_in_reach(voice: &Voice) -> bool {
    voice.gpu
        && match voice.engine() {
            Engine::Whisper => BUILT_IN && WHISPER_GPU.is_some(),
            Engine::Qwen => crate::qwen::ready(voice.qwen_model, true),
            Engine::Parakeet => crate::parakeet::ready(true),
            Engine::Cohere => crate::cohere::ready(voice.cohere_model, true),
            Engine::Endpoint => false,
        }
}

/// Returns the model file, downloading it first when it is a named model
/// that is not here yet.
pub async fn ensure_model(
    voice: &Voice,
    http: &reqwest::Client,
    on_download: impl FnOnce(Option<u64>),
) -> Result<PathBuf> {
    let model = model(&voice.model)?;
    if model.path.is_file() {
        return Ok(model.path);
    }
    let Some(url) = &model.url else {
        bail!("voice.model: no file at {}", model.path.display());
    };
    // Ask for the size first so the user can be told what is coming.
    let size = match http.head(url).send().await {
        Ok(response) => response
            .headers()
            .get("x-linked-size")
            .or_else(|| response.headers().get(reqwest::header::CONTENT_LENGTH))
            .and_then(|v| v.to_str().ok()?.parse().ok()),
        Err(_) => None,
    };
    on_download(size);
    crate::log!("downloading the speech model from {url}");
    let mut last_tenth = 0;
    download(
        http,
        url,
        &model.path,
        model_expect(&voice.model),
        |done, total| {
            let Some(total) = total.filter(|&t| t > 0) else {
                return;
            };
            let tenth = done * 10 / total;
            if tenth > last_tenth {
                last_tenth = tenth;
                crate::log!("speech model: {}%", tenth * 10);
            }
        },
    )
    .await
    .context("could not download the speech model")?;
    Ok(model.path)
}

#[cfg(feature = "local-stt")]
pub mod local {
    //! whisper.cpp, in this process.

    use std::path::Path;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicI32, AtomicU64, Ordering};

    use anyhow::{Context, Result};
    use whisper_rs::{
        FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters, WhisperState,
    };

    use super::Side;
    use crate::voice::SAMPLE_RATE;

    /// whisper.cpp refuses less than a second of audio.
    const MIN_SAMPLES: usize = SAMPLE_RATE as usize * 11 / 10;
    /// Audio samples per position of the model's audio context: 20 ms.
    const SAMPLES_PER_POSITION: usize = 320;
    /// The whole audio context: 30 seconds.
    const FULL_CONTEXT: usize = 1500;
    /// Room to turn the vocabulary hint into tokens. The model itself reads
    /// at most half its text window, 224 tokens, and keeps the end of a
    /// longer hint, which is where the application names are.
    const HINT_TOKENS: usize = 512;
    /// Room for one live command, on top of what the length gives.
    const WORD_TOKENS: usize = 6;
    /// Less than this, the silences around it included, is too little to
    /// go by for the language of the next request.
    const ENOUGH_TO_TELL: usize = SAMPLE_RATE as usize * 5 / 2;
    /// Above this the model itself believes nobody spoke.
    const NO_SPEECH: f32 = 0.6;

    /// How much of the 30 second window the model has to listen to. A request
    /// is a few seconds long, and encoding the silence after it is where
    /// most of the time would go. Measured on 21 spoken sentences: 384
    /// positions gave the same words as the full window in a quarter of the
    /// time, while 256 got 10 words in 398 wrong.
    pub fn audio_context(samples: usize) -> usize {
        (samples.div_ceil(SAMPLES_PER_POSITION) + 64).clamp(384, FULL_CONTEXT)
    }

    /// The same for live commands. On 120 recordings of one word, 192
    /// positions made out 108 and 384 made out 109, in three quarters of
    /// the time.
    pub fn word_context(samples: usize) -> usize {
        (samples.div_ceil(SAMPLES_PER_POSITION) + 64).clamp(192, FULL_CONTEXT)
    }

    /// A ceiling on the length of the text, far above any speaking rate, so
    /// a model that gets stuck stops instead of filling its whole window.
    pub fn max_tokens(samples: usize) -> usize {
        32 + samples * 12 / SAMPLE_RATE as usize
    }

    pub fn threads() -> usize {
        let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
        (cores / 2).clamp(1, 8)
    }

    /// What the user may be speaking.
    #[derive(Debug, PartialEq)]
    enum Spoken {
        /// Anything: the model detects it among all it knows.
        Any,
        One(String),
        /// One of these, by the model's own numbering: it detects which.
        Among(Vec<i32>),
    }

    /// The likeliest of the allowed languages. `likelihood` is what the
    /// model gives for every language it knows, by its own numbering.
    pub fn likeliest(likelihood: &[f32], allowed: &[i32]) -> Option<i32> {
        allowed
            .iter()
            .filter_map(|&id| Some((id, *likelihood.get(usize::try_from(id).ok()?)?)))
            .filter(|(_, likely)| !likely.is_nan())
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id)
    }

    pub struct Whisper {
        state: Mutex<WhisperState>,
        /// Where it runs, as the user reads it.
        label: String,
        spoken: Spoken,
        /// The vocabulary hint, as the model's tokens.
        hint: Vec<i32>,
        /// Counts requests of each side, so one that waited while a newer
        /// arrived can step aside instead of delaying it.
        submitted: [AtomicU64; 2],
        /// The language last made out of enough speech to be sure, by the
        /// model's own numbering.
        last: AtomicI32,
        /// Turns live commands into a hint.
        context: WhisperContext,
    }

    impl Whisper {
        /// `languages` are the codes the user speaks: none to detect any
        /// language, one to use it, several to detect only among them.
        /// `gpu` is the graphics card to run on, counted from 0: taken up
        /// when this build can, and given up when the card does not load
        /// the model.
        pub fn load(
            model: &Path,
            languages: &[String],
            hint: &str,
            gpu: Option<u32>,
        ) -> Result<Self> {
            // Without this whisper.cpp writes pages of diagnostics to stderr.
            whisper_rs::install_logging_hooks();
            let open = |card: Option<u32>| {
                let mut how = WhisperContextParameters::default();
                how.use_gpu(card.is_some());
                how.gpu_device(card.and_then(|card| card.try_into().ok()).unwrap_or(0));
                WhisperContext::new_with_params(model, how)
            };
            let name = "whisper.cpp";
            let (context, label) = match (gpu, crate::stt::WHISPER_GPU) {
                (None, _) => (open(None), crate::stt::running_label(name, false, None)),
                (Some(_), None) => (
                    open(None),
                    crate::stt::running_label(
                        name,
                        false,
                        Some("this build of Gesit has Whisper for the processor only"),
                    ),
                ),
                (Some(card), Some(through)) => match open(Some(card)) {
                    Ok(context) => (
                        Ok(context),
                        format!(
                            "{} ({through})",
                            crate::stt::running_label(name, true, None)
                        ),
                    ),
                    Err(e) => (
                        open(None),
                        crate::stt::running_label(name, false, Some(&e.to_string())),
                    ),
                },
            };
            let context = context
                .with_context(|| format!("could not load the speech model {}", model.display()))?;
            let state = context
                .create_state()
                .context("could not start the speech model")?;
            // A hint the model cannot read is no reason to go without voice.
            let hint = context.tokenize(hint, HINT_TOKENS).unwrap_or_default();
            let spoken = match languages {
                [] => Spoken::Any,
                [one] => Spoken::One(one.clone()),
                // A model that knows only English has nothing to choose.
                _ if !context.is_multilingual() => Spoken::Any,
                several => {
                    let mut ids = Vec::new();
                    for code in several {
                        let id = whisper_rs::get_lang_id(code).with_context(|| {
                            format!("voice.language: the speech model does not know \"{code}\"")
                        })?;
                        ids.push(id);
                    }
                    Spoken::Among(ids)
                }
            };
            let whisper = Self {
                state: Mutex::new(state),
                label,
                hint,
                last: AtomicI32::new(match &spoken {
                    Spoken::Among(allowed) => allowed[0],
                    _ => -1,
                }),
                spoken,
                submitted: Default::default(),
                context,
            };
            // The first run is several times slower than the rest. Spend it
            // on silence now, not on the user's first request.
            whisper.transcribe(&[0; MIN_SAMPLES], Side::Microphone, false, None)?;
            Ok(whisper)
        }

        pub fn label(&self) -> String {
            self.label.clone()
        }

        /// Blocks while the model runs. Returns nothing for a request that
        /// was overtaken by a newer one before its turn came.
        pub fn transcribe(
            &self,
            samples: &[i16],
            from: Side,
            fast: bool,
            words: Option<&str>,
        ) -> Result<String> {
            let submitted = &self.submitted[from as usize];
            let ticket = submitted.fetch_add(1, Ordering::SeqCst) + 1;
            let mut state = self.state.lock().unwrap();
            if submitted.load(Ordering::SeqCst) != ticket {
                return Ok(String::new());
            }

            let mut audio: Vec<f32> = samples.iter().map(|&s| s as f32 / 32768.0).collect();
            if audio.len() < MIN_SAMPLES {
                audio.resize(MIN_SAMPLES, 0.0);
            }

            let language = match &self.spoken {
                Spoken::Any => None,
                Spoken::One(code) => Some(code.as_str()),
                // The model rates every language it knows; only the ones
                // the user speaks are compared. This costs what detecting
                // among all of them costs, one more pass over the audio:
                // 100 ms of 240 where it was measured. A live command says
                // nothing about the language and is found either way.
                Spoken::Among(_) if words.is_some() || (fast && samples.len() < ENOUGH_TO_TELL) => {
                    whisper_rs::get_lang_str(self.last.load(Ordering::Relaxed))
                }
                Spoken::Among(allowed) => {
                    state
                        .pcm_to_mel(&audio, threads())
                        .context("the speech model could not read the audio")?;
                    let (_, likelihood) = state
                        .lang_detect(0, threads())
                        .context("the speech model could not tell the language")?;
                    let found = likeliest(&likelihood, allowed);
                    if let Some(id) = found
                        && samples.len() >= ENOUGH_TO_TELL
                        && from == Side::Microphone
                    {
                        self.last.store(id, Ordering::Relaxed);
                    }
                    found.and_then(whisper_rs::get_lang_str)
                }
            };

            // Greedy and without retries: a request is short and clear, and
            // every extra pass is time the user waits.
            let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
            params.set_n_threads(threads() as i32);
            params.set_language(language);
            let expected = words.map(|words| {
                self.context
                    .tokenize(words, HINT_TOKENS)
                    .unwrap_or_default()
            });
            params.set_tokens(expected.as_ref().unwrap_or(&self.hint));
            params.set_translate(false);
            params.set_no_context(true);
            params.set_single_segment(true);
            // Timestamps stay on although they are not used: they are how
            // the model knows where the audio ends. Without them a short
            // audio context made it repeat a sentence until it ran out of
            // room, and cost four words in 398 on the test recording.
            params.set_no_timestamps(false);
            params.set_suppress_blank(true);
            params.set_suppress_nst(true);
            params.set_temperature(0.0);
            params.set_temperature_inc(0.0);
            params.set_audio_ctx(match words {
                Some(_) => word_context(audio.len()),
                None => audio_context(audio.len()),
            } as i32);
            // A word on its own is what the model gets stuck on most, and
            // writing it thirty times over takes as long as hearing it.
            let ceiling = match words {
                Some(_) => WORD_TOKENS + audio.len() * 5 / SAMPLE_RATE as usize,
                None => max_tokens(audio.len()),
            };
            params.set_max_tokens(ceiling as i32);
            params.set_print_special(false);
            params.set_print_progress(false);
            params.set_print_realtime(false);
            params.set_print_timestamps(false);
            state
                .full(params, &audio)
                .context("the speech model failed")?;

            let mut text = String::new();
            for segment in state.as_iter() {
                // A word on its own is doubted more than a sentence is, and
                // a word that was agreed on is proof enough.
                if words.is_none() && segment.no_speech_probability() > NO_SPEECH {
                    continue;
                }
                if let Ok(piece) = segment.to_str_lossy() {
                    text.push_str(&piece);
                }
            }
            Ok(text.trim().to_string())
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn a_short_request_needs_a_fraction_of_the_window() {
            // Three seconds of speech: 150 positions, padded, floored.
            assert_eq!(audio_context(3 * 16_000), 384);
            // Ten seconds: 500 positions plus the margin.
            assert_eq!(audio_context(10 * 16_000), 564);
            // Never more than the model has.
            assert_eq!(audio_context(40 * 16_000), FULL_CONTEXT);
            assert_eq!(audio_context(0), 384);
            // A word needs less, a long stretch as much as any.
            assert_eq!(word_context(17_600), 192);
            assert_eq!(word_context(10 * 16_000), 564);
        }

        #[test]
        fn the_text_ceiling_grows_with_the_audio() {
            assert_eq!(max_tokens(0), 32);
            // Ten seconds: fast speech is about 60 tokens, the ceiling 152.
            assert_eq!(max_tokens(10 * 16_000), 152);
        }

        #[test]
        fn only_the_languages_the_user_speaks_are_compared() {
            // By the model's numbering: 0 English, 1 Chinese, 2 German.
            let likelihood = [0.2, 0.5, 0.3];
            assert_eq!(likeliest(&likelihood, &[0, 2]), Some(2));
            assert_eq!(likeliest(&likelihood, &[1, 0]), Some(1));
            assert_eq!(likeliest(&likelihood, &[0]), Some(0));
            // A language the model has no number for is passed over.
            assert_eq!(likeliest(&likelihood, &[7, 0]), Some(0));
            assert_eq!(likeliest(&likelihood, &[7, -1]), None);
            assert_eq!(likeliest(&likelihood, &[]), None);
            assert_eq!(likeliest(&[f32::NAN, 0.1], &[0, 1]), Some(1));
        }

        #[test]
        fn the_model_gets_some_but_not_all_cores() {
            assert!((1..=8).contains(&threads()));
        }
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
    fn a_model_name_becomes_a_file_and_a_download() {
        let found = model("base-q5_1").unwrap();
        assert!(found.path.ends_with("gesit/models/ggml-base-q5_1.bin"));
        assert_eq!(
            found.url.as_deref(),
            Some(format!("{MODEL_HOST}/ggml-base-q5_1.bin").as_str())
        );
        // The offered ones are fixed files, any other name is only known
        // to be a model.
        for offer in OFFERS {
            let expect = model_expect(offer.name);
            assert_eq!(expect.sha256, Some(offer.sha256));
            assert_eq!(offer.sha256.len(), 64);
            assert!(offer.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
        }
        assert_eq!(model_expect("large-v1").sha256, None);
        assert!(
            model("large-v3-turbo-q5_0")
                .unwrap()
                .url
                .unwrap()
                .ends_with("/ggml-large-v3-turbo-q5_0.bin")
        );
    }

    #[test]
    fn a_path_is_used_as_it_is_and_never_downloaded() {
        let found = model("/opt/models/ggml-small.bin").unwrap();
        assert_eq!(found.path, PathBuf::from("/opt/models/ggml-small.bin"));
        assert_eq!(found.url, None);
        assert_eq!(model("mine.bin").unwrap().url, None);
        assert!(model("~/m/x.bin").unwrap().path.ends_with("m/x.bin"));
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
    fn the_graphics_card_counts_only_where_the_engine_can_use_it() {
        let mut voice = Voice {
            gpu: true,
            stt_base_url: Some("http://127.0.0.1:1/v1".into()),
            ..Voice::default()
        };
        assert_eq!(voice.engine(), Engine::Endpoint);
        assert!(!gpu_in_reach(&voice));
        assert!(!engine_label(&voice).contains("graphics"));
        voice.stt_base_url = None;
        assert_eq!(gpu_in_reach(&voice), BUILT_IN && WHISPER_GPU.is_some());
        voice.gpu = false;
        assert!(!gpu_in_reach(&voice));
    }

    #[test]
    fn odd_model_names_are_refused() {
        for name in ["", "  ", "base q5", "base?x=1", "a\nb"] {
            assert!(model(name).is_err(), "{name:?}");
        }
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
    fn every_offered_model_has_a_download() {
        for offer in OFFERS {
            let found = model(offer.name).unwrap();
            assert!(
                found
                    .url
                    .unwrap()
                    .ends_with(&format!("ggml-{}.bin", offer.name))
            );
            assert!(offer.bytes > 30_000_000, "{}", offer.name);
        }
        assert!(OFFERS.iter().any(|o| o.name == Voice::default().model));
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

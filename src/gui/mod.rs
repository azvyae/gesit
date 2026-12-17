//! The settings window: what opens when Gesit is started from the
//! application menu. It is its own process and talks to the Gesit in the
//! tray over the socket the command line uses, so closing it leaves Gesit
//! running, and a Gesit that is not running can still be set up.

pub mod panel;
mod theme;
mod widgets;

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow};
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontFamily, FontId, Id, Key, Layout, PointerButton, Rect,
    RichText, Sense, Stroke, StrokeKind, TextureOptions, Ui, UiBuilder, ViewportCommand, pos2,
    vec2,
};

use crate::config::{
    self, Autonomy, Config, Edge, Engine, Pace, ProviderConfig, QwenSize, Replies,
    Theme as BarTheme,
};
use crate::edit::{self, Change};
use crate::ipc::{ListenMode, Reply, Request, State};
use crate::memory::Memory;
use crate::overlay::{Badge, Mood};
use crate::providers::harness;
use crate::wishes::{Control, Mode};
use crate::{parakeet, pipe, qwen, setup, stt};
use theme::Theme;
use widgets::{Group, Kind, Tone};

const WIDTH: f32 = 920.0;
const HEIGHT: f32 = 640.0;
const HEADER: f32 = 76.0;
const RAIL: f32 = 184.0;
/// The mark in the header is the on-screen bar at this size.
const MARK_SCALE: f32 = 0.66;
/// How often the window asks Gesit what it is doing.
const POLL: Duration = Duration::from_millis(500);
/// Gesit starts over this long after the last change, so that several
/// changes in a row cost one restart.
const SETTLE: Duration = Duration::from_millis(450);

const ENGINES: [(Engine, &str, &str); 4] = [
    (
        Engine::Whisper,
        "Whisper",
        "Runs on this computer. Several sizes, from quick to most accurate.",
    ),
    (
        Engine::Qwen,
        "Qwen3-ASR",
        "Runs on this computer. Strong on Indonesian and 29 other languages. Two sizes, 1 GB and 2.5 GB to download.",
    ),
    (
        Engine::Parakeet,
        "Parakeet",
        "Runs on this computer. English only, quick, and writes punctuation and capitals. About 450 MB to download.",
    ),
    (
        Engine::Endpoint,
        "A speech server",
        "Any OpenAI-compatible transcription service, on your network or online. Your voice leaves this computer.",
    ),
];

/// Notes that say where Gesit is when its window is closed: in the tray on
/// Linux, out of sight on the systems that have no tray icon yet.
struct Words {
    at_login: &'static str,
    listen_later: &'static str,
    keep_running: &'static str,
    asks: &'static str,
    quit: &'static str,
}

const WORDS: Words = if cfg!(target_os = "linux") {
    Words {
        at_login: "Gesit waits in the tray, ready when you are.",
        listen_later: "Off: Gesit waits until you turn listening on, here or from the tray.",
        keep_running: "Gesit stays in the tray. Off: closing this window quits Gesit.",
        asks: "Gesit stops and asks before it deletes, sends, buys or changes something that is hard to undo. Answer here, from the tray, or by saying yes or no.",
        quit: "It stops listening and leaves the tray. Open it again from the application menu.",
    }
} else {
    Words {
        at_login: "Gesit waits in the background, ready when you are.",
        listen_later: "Off: Gesit waits until you turn listening on, here.",
        keep_running: "Gesit keeps running in the background. Off: closing this window quits Gesit.",
        asks: "Gesit stops and asks before it deletes, sends, buys or changes something that is hard to undo. Answer here, in the dialog it shows, or by saying yes or no.",
        quit: "It stops listening and ends. Open it again like any other application.",
    }
};

/// The system's own speech recognition, which Gesit does not use anywhere
/// yet: why, and the tag that says so.
const BUILT_IN_SPEECH: (&str, &str) = if cfg!(target_os = "linux") {
    (
        "Linux has no speech recognition that apps can use. On macOS and Windows Gesit does not use theirs yet.",
        "Not on Linux",
    )
} else {
    (
        "Gesit does not use this system's own speech recognition yet.",
        "Not yet",
    )
};

/// Languages offered by name; any other code can be written into the file.
const LANGUAGES: &[(&str, &str)] = &[
    ("en", "English"),
    ("id", "Indonesian"),
    ("ms", "Malay"),
    ("ar", "Arabic"),
    ("zh", "Chinese"),
    ("nl", "Dutch"),
    ("fr", "French"),
    ("de", "German"),
    ("hi", "Hindi"),
    ("it", "Italian"),
    ("ja", "Japanese"),
    ("ko", "Korean"),
    ("pt", "Portuguese"),
    ("ru", "Russian"),
    ("es", "Spanish"),
    ("th", "Thai"),
    ("tr", "Turkish"),
    ("vi", "Vietnamese"),
];

/// The provider the window can add for what has to be quick, and its model.
const QUICK_NAME: &str = "quick";
const QUICK_MODEL: &str = "claude-haiku-5-5";

const EFFORTS: &[(&str, &str)] = &[
    ("", "The provider's default"),
    ("low", "Low, the quickest"),
    ("medium", "Medium"),
    ("high", "High"),
    ("xhigh", "Extra high"),
    ("max", "Maximum"),
];

const WAITS: &[(u64, &str)] = &[
    (30, "30 seconds"),
    (60, "1 minute"),
    (120, "2 minutes"),
    (300, "5 minutes"),
];

#[derive(Debug, Clone, Copy, PartialEq)]
enum Page {
    General,
    Voice,
    Hearing,
    Memory,
    Model,
    Safety,
    About,
}

impl Page {
    const ALL: [Page; 7] = [
        Page::General,
        Page::Voice,
        Page::Hearing,
        Page::Memory,
        Page::Model,
        Page::Safety,
        Page::About,
    ];

    fn name(self) -> &'static str {
        match self {
            Page::General => "General",
            Page::Voice => "Voice",
            Page::Hearing => "Meetings",
            Page::Memory => "Memory",
            Page::Model => "Model",
            Page::Safety => "Safety",
            Page::About => "About",
        }
    }
}

/// Something being downloaded.
#[derive(Debug, Clone, PartialEq)]
enum Fetch {
    /// A whisper.cpp model, by name.
    Whisper(String),
    /// Qwen3-ASR, one of its sizes, and Parakeet: with their server's build
    /// for the graphics card, or the ordinary one.
    Qwen(QwenSize, bool),
    Parakeet(bool),
}

/// A speech engine that runs as its own program, as its panel shows it.
struct Beside {
    engine: Engine,
    fetch: Fetch,
    section: &'static str,
    title: &'static str,
    note: &'static str,
    /// Everything is here, the build for the graphics card included when
    /// that is asked for.
    ready: bool,
    /// Enough is here to hear the user, if only on the processor.
    usable: bool,
    /// It can run on this computer.
    available: bool,
    /// The bytes still to download.
    missing: u64,
}

#[derive(Debug, Clone)]
struct Fetching {
    what: Fetch,
    done: u64,
    total: u64,
    /// Set when the download is over.
    outcome: Option<Result<(), String>>,
}

/// What the background threads know, read by the window every frame.
#[derive(Debug, Clone, Default)]
struct Shared {
    /// None: Gesit is not running.
    state: Option<State>,
    /// Gesit is being started.
    starting: bool,
    /// Why Gesit could not be started.
    start_error: String,
    fetch: Option<Fetching>,
    checks: Option<Vec<setup::Check>>,
}

enum Job {
    Tell(Request),
    Start,
    Fetch(Fetch),
    Checks,
}

/// Sends one request to the Gesit in the tray. Unlike the command line,
/// this never starts Gesit: a window that is only looked at starts nothing.
fn tell(request: &Request) -> Result<Reply> {
    let mut stream = pipe::connect()?;
    pipe::limit(&stream, Duration::from_secs(4), Duration::from_secs(2))?;
    let mut line = serde_json::to_vec(request)?;
    line.push(b'\n');
    stream.write_all(&line)?;
    let mut reply = String::new();
    BufReader::new(stream).read_line(&mut reply)?;
    Ok(serde_json::from_str(&reply)?)
}

fn read_state() -> Option<State> {
    match tell(&Request::State).ok()? {
        Reply::Done(json) => serde_json::from_str(&json).ok(),
        _ => None,
    }
}

/// Downloads one thing, reporting how far it is.
fn fetch(what: &Fetch, shared: &Mutex<Shared>, ctx: &egui::Context) -> Result<()> {
    let mut last = u64::MAX;
    let mut report = |done: u64, total: u64| {
        // A repaint per chunk would redraw the window hundreds of times a
        // second: one per half percent is plenty.
        let step = (done * 200).checked_div(total).unwrap_or(done >> 20);
        if step == last {
            return;
        }
        last = step;
        if let Some(fetching) = &mut shared.lock().unwrap().fetch {
            fetching.done = done;
            if total > 0 {
                fetching.total = total;
            }
        }
        ctx.request_repaint();
    };
    let http = crate::providers::http_client()?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async {
        match what {
            Fetch::Whisper(name) => {
                let model = stt::model(name)?;
                if model.path.is_file() {
                    return Ok(());
                }
                let url = model.url.context("that model is a file, not a download")?;
                let expect = stt::model_expect(name);
                stt::download(&http, &url, &model.path, expect, |done, total| {
                    report(done, total.unwrap_or(0))
                })
                .await
            }
            Fetch::Qwen(size, gpu) => qwen::install(&http, *size, *gpu, &mut report).await,
            Fetch::Parakeet(gpu) => parakeet::install(&http, *gpu, &mut report).await,
        }
    })
}

/// The background thread: carries requests to Gesit and keeps asking what
/// it is doing, so the window never waits on the socket.
fn work(shared: Arc<Mutex<Shared>>, jobs: Receiver<Job>, ctx: egui::Context) {
    loop {
        match jobs.recv_timeout(POLL) {
            Ok(Job::Tell(request)) => {
                let _ = tell(&request);
            }
            Ok(Job::Start) => {
                let error = crate::ensure_daemon()
                    .err()
                    .map(|e| format!("{e:#}"))
                    .unwrap_or_default();
                let mut shared = shared.lock().unwrap();
                shared.starting = false;
                shared.start_error = error;
            }
            Ok(Job::Fetch(what)) => {
                let (shared, ctx) = (shared.clone(), ctx.clone());
                std::thread::spawn(move || {
                    let outcome = fetch(&what, &shared, &ctx).map_err(|e| format!("{e:#}"));
                    if let Some(fetching) = &mut shared.lock().unwrap().fetch {
                        fetching.outcome = Some(outcome);
                    }
                    ctx.request_repaint();
                });
            }
            Ok(Job::Checks) => {
                let (shared, ctx) = (shared.clone(), ctx.clone());
                std::thread::spawn(move || {
                    let checks = setup::checks();
                    shared.lock().unwrap().checks = Some(checks);
                    ctx.request_repaint();
                });
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        let state = read_state();
        let mut shared = shared.lock().unwrap();
        if shared.state != state {
            shared.state = state;
            ctx.request_repaint();
        }
    }
}

/// What the header says about Gesit right now.
#[derive(Debug, PartialEq)]
struct Headline {
    mood: Mood,
    title: &'static str,
    detail: String,
}

fn headline(shared: &Shared) -> Headline {
    let say = |mood, title, detail: &str| Headline {
        mood,
        title,
        detail: detail.to_string(),
    };
    let Some(state) = &shared.state else {
        return if shared.starting {
            say(Mood::Off, "Starting", "Gesit is getting ready.")
        } else if shared.start_error.is_empty() {
            say(
                Mood::Off,
                "Gesit is not running",
                "Start it to use your voice.",
            )
        } else {
            say(Mood::Fail, "Gesit could not start", &shared.start_error)
        };
    };
    match state.activity.as_str() {
        "locked" => say(Mood::Off, "Paused", "The screen is locked."),
        "asking" => say(Mood::Warm, "Waiting for your answer", &state.question),
        "working" => say(Mood::Calm, "Working", "On what you asked for."),
        "listening" => say(Mood::Calm, "Listening", "Say what you want done."),
        _ if !state.trouble.is_empty() => say(Mood::Fail, "Cannot listen", &state.trouble),
        _ if state.wants_listening => say(
            Mood::Off,
            "Getting ready",
            "Opening the microphone and loading speech recognition.",
        ),
        _ => say(
            Mood::Off,
            "Not listening",
            "Turn listening on to use your voice.",
        ),
    }
}

fn language_name(code: &str) -> Option<&'static str> {
    LANGUAGES
        .iter()
        .find(|(known, _)| *known == code)
        .map(|(_, name)| *name)
}

/// The chosen languages in the room a closed list has.
fn language_summary(chosen: &[String]) -> String {
    let name = |code: &String| language_name(code).unwrap_or(code).to_string();
    match chosen {
        [] => "Any language".to_string(),
        [one] => name(one),
        [one, two] => format!("{}, {}", name(one), name(two)),
        [one, rest @ ..] => format!("{} and {} more", name(one), rest.len()),
    }
}

/// The list for the settings file after one language is switched.
fn toggle_language(chosen: &[String], code: &str) -> String {
    let mut codes: Vec<&str> = chosen.iter().map(String::as_str).collect();
    match codes.iter().position(|c| *c == code) {
        Some(at) => {
            codes.remove(at);
        }
        None => codes.push(code),
    }
    codes.join(",")
}

/// What choosing languages does for the speech engine in use.
fn language_note(engine: Engine) -> &'static str {
    match engine {
        Engine::Whisper => {
            "The languages you speak. One is quickest; with several, Gesit only chooses among them."
        }
        Engine::Qwen => {
            "The languages you speak. Qwen3-ASR then chooses only among them, which keeps it from hearing another language or translating."
        }
        Engine::Parakeet => "Parakeet understands English only, so this is not used.",
        Engine::Endpoint => {
            "The language you speak. It is sent to the speech server when exactly one is chosen."
        }
    }
}

/// What a size of Qwen3-ASR costs and gives.
fn qwen_note(size: QwenSize) -> &'static str {
    match size {
        QwenSize::Small => {
            "Runs beside Gesit and uses about 1.5 GB of memory. The quick one: made to be talked to."
        }
        QwenSize::Large => {
            "The larger model: spells names better, takes about twice as long and about 3 GB of memory. For a computer with memory to spare."
        }
    }
}

/// What reaches the graphics card on this system for the engines that
/// bring their own server.
const GPU_WAY: &str = if cfg!(target_os = "macos") {
    "Metal"
} else {
    "Vulkan"
};

/// Whether `engine` can use the graphics card in this copy of Gesit, and
/// what the switch for it says.
fn gpu_note(engine: Engine) -> (bool, String) {
    let gain = "How much quicker that is depends on the card: try it and compare.";
    match engine {
        Engine::Whisper => match stt::WHISPER_GPU {
            Some(way) => (true, format!("Runs Whisper on it, through {way}. {gain}")),
            None => (
                false,
                "This copy of Gesit runs Whisper on the processor only. Qwen3-ASR and Parakeet can use the graphics card as they are."
                    .into(),
            ),
        },
        Engine::Qwen | Engine::Parakeet => (
            true,
            format!("Runs the speech model on it, through {GPU_WAY}. {gain}"),
        ),
        Engine::Endpoint => (
            false,
            "A speech server decides for itself where it runs.".into(),
        ),
    }
}

/// A download size the way people say it.
fn size_label(bytes: u64) -> String {
    if bytes >= 950_000_000 {
        format!("{:.1} GB", bytes as f64 / 1e9)
    } else {
        format!("{:.0} MB", (bytes as f64 / 1e6).max(1.0))
    }
}

/// Text written for the terminal, with a capital to begin with.
fn capital(text: &str) -> String {
    let mut chars = text.trim().chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// A hint written for the terminal, as a sentence.
fn sentence(text: &str) -> String {
    let mut out = capital(text);
    if !out.is_empty() && !out.ends_with(['.', '!', '?']) {
        out.push('.');
    }
    out
}

/// One line about a provider, for the list of them.
fn describe(provider: &ProviderConfig) -> String {
    match provider {
        ProviderConfig::Anthropic { model, .. } => format!("The Claude API, with {model}."),
        ProviderConfig::ClaudeCode { model, .. } => match model {
            Some(model) => format!("Claude Code and its sign-in, with {model}."),
            None => "Claude Code and its sign-in, with its own choice of model.".to_string(),
        },
        ProviderConfig::Openai {
            base_url, model, ..
        } => format!("An OpenAI-compatible service at {base_url}, with {model}."),
        ProviderConfig::Command { command } => format!(
            "Runs {} for every step, which is the slowest way.",
            command.first().map_or("a command", String::as_str)
        ),
        ProviderConfig::Harness { cli, model, .. } => {
            let name = harness::known(cli).map_or(cli.as_str(), |known| known.name);
            match model {
                Some(model) => format!("{name} and its sign-in, with {model}."),
                None => format!("{name} and its sign-in, with its own choice of model."),
            }
        }
    }
}

/// An agent somebody may already have on this computer.
struct Helper {
    name: &'static str,
    /// Its `[providers.<name>]` table, and what stands in it.
    table: &'static str,
    kind: &'static str,
    cli: Option<&'static str>,
    installed: bool,
    get: &'static str,
}

/// The agents Gesit can work with, and which of them are here.
fn helpers() -> Vec<Helper> {
    let claude = Helper {
        name: "Claude Code",
        table: "claude-code",
        kind: "claude-code",
        cli: None,
        installed: setup::find_program("claude").is_some(),
        get: "https://code.claude.com/docs/en/setup",
    };
    let others = harness::KNOWN.iter().map(|known| Helper {
        name: known.name,
        table: known.id,
        kind: "harness",
        cli: Some(known.id),
        installed: setup::find_program(known.bin).is_some(),
        get: known.get,
    });
    std::iter::once(claude).chain(others).collect()
}

/// Whether a provider is this agent.
fn is_helper(provider: &ProviderConfig, helper: &Helper) -> bool {
    match provider {
        ProviderConfig::ClaudeCode { .. } => helper.cli.is_none(),
        ProviderConfig::Harness { cli, .. } => helper.cli == Some(cli.as_str()),
        _ => false,
    }
}

/// The text fields and sliders: what is being typed, before it is saved.
#[derive(Debug, Clone, PartialEq, Default)]
struct Form {
    endpoint: String,
    endpoint_model: String,
    endpoint_key: String,
    wake_word: String,
    vocabulary: String,
    /// The model of the provider in use.
    model: String,
    threshold: f32,
    name: String,
    translate: String,
    meeting_language: String,
    /// The model of the quick provider, when it is one of its own.
    quick_model: String,
    /// Something to remember, being typed.
    fact: String,
    word: String,
}

impl Form {
    fn of(config: &Config) -> Self {
        let voice = &config.voice;
        let model_of = |name: &str| match config.providers.get(name) {
            Some(
                ProviderConfig::Anthropic { model, .. } | ProviderConfig::Openai { model, .. },
            ) => model.clone(),
            Some(
                ProviderConfig::ClaudeCode { model, .. } | ProviderConfig::Harness { model, .. },
            ) => model.clone().unwrap_or_default(),
            Some(ProviderConfig::Command { .. }) | None => String::new(),
        };
        let model = model_of(&config.provider);
        let quick_model = config
            .quick_provider
            .as_deref()
            .map(model_of)
            .unwrap_or_default();
        Self {
            endpoint: voice.stt_base_url.clone().unwrap_or_default(),
            endpoint_model: voice.stt_model.clone(),
            endpoint_key: voice.stt_api_key_env.clone().unwrap_or_default(),
            wake_word: voice.wake_word.clone(),
            vocabulary: voice.vocabulary.clone(),
            model,
            threshold: voice.threshold,
            name: config.app.name.clone(),
            translate: config.hearing.translate.clone(),
            meeting_language: config.hearing.meeting_language.clone(),
            quick_model,
            fact: String::new(),
            word: String::new(),
        }
    }
}

/// What the microphone setting reads as.
fn microphone_label(known: &[crate::voice::Source], chosen: &str) -> String {
    if chosen.is_empty() {
        return "System default".into();
    }
    known
        .iter()
        .find(|source| source.name == chosen)
        // Unplugged, or written by hand: it is shown as it is written.
        .map_or_else(|| chosen.to_string(), |source| source.label.clone())
}

/// The word that makes Gesit listen in a meeting.
fn call_word(config: &Config) -> &str {
    match config.voice.wake_word.trim() {
        "" => config.app.name.trim(),
        wake => wake,
    }
}

const HEARS_COMPUTER: &str = if cfg!(target_os = "linux") {
    "A call, a video, a meeting: Gesit hears it as you do and can answer questions about what was said. The last minutes go to your model with each request. It is not recorded as sound."
} else {
    "Works on Linux so far. On this system only the microphone is heard."
};

fn load_config() -> Result<Config, String> {
    Config::load().map_err(|e| format!("{e:#}"))
}

fn open_path(path: &Path) -> Result<()> {
    crate::os::open(path).with_context(|| format!("could not open {}", path.display()))
}

/// Pictures of the window, one per page, written to a directory: how its
/// design is looked at without a screenshot tool.
struct Pictures {
    dir: PathBuf,
    /// The page being pictured, as an index into [`Page::ALL`].
    page: usize,
    /// Frames drawn since the page was shown; a few pass before the picture
    /// so that fonts and textures are in.
    frames: u32,
    asked: bool,
}

/// The pixels of a picture of the window, over the grey its rounded corners
/// are shown against.
fn flatten(image: &egui::ColorImage) -> crate::frames::Frame {
    const BACKDROP: f32 = 128.0;
    let mut rgb = Vec::with_capacity(image.pixels.len() * 3);
    for pixel in &image.pixels {
        let rest = 1.0 - f32::from(pixel.a()) / 255.0;
        for channel in [pixel.r(), pixel.g(), pixel.b()] {
            // The colour is premultiplied already.
            rgb.push((f32::from(channel) + BACKDROP * rest).round().min(255.0) as u8);
        }
    }
    crate::frames::Frame {
        seq: 0,
        width: image.size[0] as u32,
        height: image.size[1] as u32,
        rgb,
        bar: None,
    }
}

struct Window {
    theme: Theme,
    page: Page,
    config: Result<Config, String>,
    form: Form,
    /// The speech engine whose settings are shown, in use or not.
    engine: Engine,
    autostart: bool,
    shared: Arc<Mutex<Shared>>,
    jobs: Sender<Job>,
    /// Another settings window was opened and asked this one to go.
    replaced: Arc<AtomicBool>,
    wants_close: bool,
    left: bool,
    /// What went wrong with the last change, until the next one works.
    notice: Option<String>,
    reload_at: Option<Instant>,
    focused: bool,
    asked_checks: bool,
    /// The desktop asks for no animation.
    calm: bool,
    started: Instant,
    badge: Badge,
    badge_scale: f32,
    mark: Option<egui::TextureHandle>,
    mark_mood: Option<Mood>,
    pictures: Option<Pictures>,
    /// The microphones the system has, as they were when last looked for.
    microphones: Vec<crate::voice::Source>,
    /// What Gesit remembers, as the file says now.
    memory: Memory,
}

impl Window {
    fn new(
        cc: &eframe::CreationContext<'_>,
        newer_window: Option<pipe::Replaced>,
        replaced: Arc<AtomicBool>,
    ) -> Self {
        // GESIT_THEME is for looking at the theme the desktop is not set to.
        let theme = match std::env::var("GESIT_THEME").as_deref() {
            Ok("light") => Theme::light(),
            Ok("dark") => Theme::dark(),
            _ => Theme::system(),
        };
        theme::install(&cc.egui_ctx, &theme);

        let shared = Arc::new(Mutex::new(Shared {
            state: read_state(),
            ..Shared::default()
        }));
        let (jobs, inbox) = channel();
        {
            let (shared, ctx) = (shared.clone(), cc.egui_ctx.clone());
            std::thread::spawn(move || work(shared, inbox, ctx));
        }
        if let Some(newer_window) = newer_window {
            let (flag, ctx) = (replaced.clone(), cc.egui_ctx.clone());
            std::thread::spawn(move || {
                if newer_window() {
                    flag.store(true, Ordering::Relaxed);
                    ctx.request_repaint();
                    // A window the desktop is not drawing (covered, or on
                    // another workspace) gets no frame to close itself in.
                    // Nothing needs tidying when a new window takes over,
                    // so after a moment this one simply goes.
                    std::thread::sleep(Duration::from_millis(300));
                    std::process::exit(0);
                }
            });
        }

        let config = load_config();
        let form = config.as_ref().map(Form::of).unwrap_or_default();
        let engine = config
            .as_ref()
            .map_or(Engine::Whisper, |config| config.voice.engine());
        let scale = MARK_SCALE * cc.egui_ctx.pixels_per_point();
        Self {
            theme,
            page: Page::General,
            config,
            form,
            engine,
            autostart: setup::autostart_on(),
            shared,
            jobs,
            replaced,
            wants_close: false,
            left: false,
            notice: None,
            reload_at: None,
            focused: false,
            asked_checks: false,
            calm: crate::overlay::wants_calm(),
            started: Instant::now(),
            badge: Badge::new(scale),
            badge_scale: scale,
            mark: None,
            mark_mood: None,
            pictures: None,
            microphones: crate::mic::sources(),
            memory: Memory::load(),
        }
    }

    /// Writes a picture of each page, then closes the window.
    fn picture(&mut self, ctx: &egui::Context, shared: &Shared) {
        let Some(pictures) = &mut self.pictures else {
            return;
        };
        let taken = ctx.input(|input| {
            input.events.iter().find_map(|event| match event {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(image) = taken {
            let page = Page::ALL[pictures.page];
            let file = pictures.dir.join(format!(
                "settings-{}-{}.jpg",
                page.name().to_lowercase(),
                if self.theme.dark { "dark" } else { "light" }
            ));
            let written = crate::frames::encode_jpeg(&flatten(&image), 92)
                .and_then(|jpeg| Ok(std::fs::write(&file, jpeg)?));
            match written {
                Ok(()) => println!("{}", file.display()),
                Err(e) => eprintln!("gesit: could not write {}: {e:#}", file.display()),
            }
            pictures.page += 1;
            pictures.frames = 0;
            pictures.asked = false;
            match Page::ALL.get(pictures.page) {
                Some(next) => self.page = *next,
                None => {
                    // A picture run changes nothing: not even what closing
                    // the window would.
                    self.pictures = None;
                    self.left = true;
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            }
            return;
        }
        // The last page fills in from a background check: wait for it.
        let ready = self.page != Page::About || shared.checks.is_some();
        pictures.frames += 1;
        if ready && pictures.frames >= 8 && !pictures.asked {
            pictures.asked = true;
            ctx.send_viewport_cmd(ViewportCommand::Screenshot(egui::UserData::default()));
        }
        ctx.request_repaint_after(Duration::from_millis(30));
    }

    fn send(&self, job: Job) {
        let _ = self.jobs.send(job);
    }

    /// Reads the settings file again, as when it was edited by hand.
    fn reread(&mut self) {
        self.config = load_config();
        if let Ok(config) = &self.config {
            self.form = Form::of(config);
        }
        self.autostart = setup::autostart_on();
        self.microphones = crate::mic::sources();
        self.memory = Memory::load();
    }

    /// Changes what Gesit remembers. The next request reads the file, so
    /// nothing has to start again.
    fn remember(&mut self, change: impl FnOnce(&mut Memory)) {
        match crate::memory::change(&crate::memory::path(), change) {
            Ok(()) => self.notice = None,
            Err(e) => {
                self.notice = Some(format!(
                    "That was not saved. {}",
                    sentence(&format!("{e:#}"))
                ))
            }
        }
        self.memory = Memory::load();
    }

    /// Writes changes to the settings file. `restart` is for settings the
    /// running Gesit only reads when it starts.
    fn save(&mut self, changes: &[(&[&str], Change)], restart: bool) {
        match edit::save(changes) {
            Ok(config) => {
                self.form = Form::of(&config);
                self.config = Ok(config);
                self.notice = None;
                if restart {
                    self.reload_at = Some(Instant::now() + SETTLE);
                }
            }
            Err(e) => {
                self.notice = Some(format!(
                    "That was not saved. {}",
                    sentence(&format!("{e:#}"))
                ))
            }
        }
    }

    fn set(&mut self, path: &[&str], change: Change) {
        self.save(&[(path, change)], true);
    }

    fn use_whisper(&mut self, model: &str) {
        self.save(
            &[
                (&["voice", "engine"], Change::Text("whisper".into())),
                (&["voice", "model"], Change::Text(model.into())),
            ],
            true,
        );
    }

    fn use_qwen(&mut self, size: QwenSize) {
        self.save(
            &[
                (&["voice", "engine"], Change::Text("qwen".into())),
                (&["voice", "qwen_model"], Change::Text(size.key().into())),
            ],
            true,
        );
    }

    fn start_fetch(&mut self, what: Fetch) {
        let total = match &what {
            Fetch::Whisper(name) => stt::OFFERS
                .iter()
                .find(|offer| offer.name == name)
                .map_or(0, |offer| offer.bytes),
            Fetch::Qwen(size, gpu) => qwen::missing_bytes(*size, *gpu),
            Fetch::Parakeet(gpu) => parakeet::missing_bytes(*gpu),
        };
        self.shared.lock().unwrap().fetch = Some(Fetching {
            what: what.clone(),
            done: 0,
            total,
            outcome: None,
        });
        self.notice = None;
        self.send(Job::Fetch(what));
    }

    /// Takes in what happened since the last frame.
    fn absorb(&mut self, ctx: &egui::Context) {
        let finished = {
            let mut shared = self.shared.lock().unwrap();
            match &shared.fetch {
                Some(fetching) if fetching.outcome.is_some() => shared.fetch.take(),
                _ => None,
            }
        };
        if let Some(Fetching {
            what,
            outcome: Some(outcome),
            ..
        }) = finished
        {
            match (outcome, what) {
                (Ok(()), Fetch::Whisper(name)) => self.use_whisper(&name),
                // Saved again even when it is in use already: Gesit starts
                // over and picks up the build that was just downloaded.
                (Ok(()), Fetch::Qwen(size, _)) => self.use_qwen(size),
                (Ok(()), Fetch::Parakeet(_)) => {
                    self.set(&["voice", "engine"], Change::Text("parakeet".into()))
                }
                (Err(e), _) => {
                    self.notice = Some(format!("The download did not finish. {}", sentence(&e)));
                }
            }
        }

        // Coming back to the window: the file may have been edited by hand.
        let focused = ctx.input(|input| input.focused);
        if focused && !self.focused {
            self.reread();
        }
        self.focused = focused;

        if let Some(at) = self.reload_at {
            let now = Instant::now();
            if now >= at {
                self.reload_at = None;
                self.send(Job::Tell(Request::Reload));
            } else {
                ctx.request_repaint_after(at - now);
            }
        }
    }

    /// Leaving: done once, whichever way the window goes.
    fn leave(&mut self, replaced: bool) {
        if self.left {
            return;
        }
        self.left = true;
        if replaced {
            // The socket and Gesit itself now belong to the new window.
            return;
        }
        pipe::release_window();
        // Closing the window quits Gesit only when the user set it so.
        if matches!(&self.config, Ok(config) if !config.app.close_to_tray) {
            let _ = tell(&Request::Quit);
        }
    }

    /// The header's mark: the on-screen bar at rest, alive while Gesit
    /// listens.
    fn mark(&mut self, ctx: &egui::Context, mood: Mood, moving: bool) -> (egui::TextureId, f32) {
        let scale = MARK_SCALE * ctx.pixels_per_point();
        if (scale - self.badge_scale).abs() > 0.001 {
            self.badge = Badge::new(scale);
            self.badge_scale = scale;
            self.mark_mood = None;
        }
        let side = Badge::SIDE * MARK_SCALE;
        if let Some(mark) = &self.mark
            && !moving
            && self.mark_mood == Some(mood)
        {
            return (mark.id(), side);
        }
        let phase = if moving {
            self.started.elapsed().as_secs_f32() * 0.9
        } else {
            0.6
        };
        let (pixels_side, pixels) = self.badge.draw(mood, phase);
        let image = egui::ColorImage::from_rgba_premultiplied([pixels_side, pixels_side], &pixels);
        self.mark_mood = Some(mood);
        let id = match &mut self.mark {
            Some(mark) => {
                mark.set(image, TextureOptions::LINEAR);
                mark.id()
            }
            None => {
                let mark = ctx.load_texture("gesit-mark", image, TextureOptions::LINEAR);
                let id = mark.id();
                self.mark = Some(mark);
                id
            }
        };
        (id, side)
    }

    fn draw(&mut self, ui: &mut Ui, shared: &Shared) {
        let theme = self.theme.clone();
        let full = ui.max_rect();
        let radius = theme::WINDOW_RADIUS;
        let header = Rect::from_min_max(full.min, pos2(full.right(), full.top() + HEADER));
        let rail = Rect::from_min_max(
            pos2(full.left(), header.bottom()),
            pos2(full.left() + RAIL, full.bottom()),
        );
        let content = Rect::from_min_max(pos2(rail.right(), header.bottom()), full.max);

        let painter = ui.painter().clone();
        painter.rect_filled(full, CornerRadius::same(radius), theme.ground);
        painter.rect_filled(
            header,
            CornerRadius {
                nw: radius,
                ne: radius,
                sw: 0,
                se: 0,
            },
            theme.rail,
        );
        painter.rect_filled(
            rail,
            CornerRadius {
                nw: 0,
                ne: 0,
                sw: radius,
                se: 0,
            },
            theme.rail,
        );
        let line = Stroke::new(1.0_f32, theme.hairline);
        painter.line_segment([header.left_bottom(), header.right_bottom()], line);
        painter.line_segment([rail.right_top(), rail.right_bottom()], line);
        painter.rect_stroke(full, CornerRadius::same(radius), line, StrokeKind::Inside);

        self.header(ui, header, shared);
        self.rail(ui, rail);
        self.content(ui, content.shrink(1.0), shared);
    }

    fn header(&mut self, ui: &mut Ui, rect: Rect, shared: &Shared) {
        let theme = self.theme.clone();
        // The whole strip moves the window; the controls on it come later
        // and so sit above it.
        let grip = ui.interact(rect, Id::new("gesit-grip"), Sense::click_and_drag());
        if grip.drag_started_by(PointerButton::Primary) {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }

        let head = headline(shared);
        let activity = shared
            .state
            .as_ref()
            .map_or("", |state| state.activity.as_str());
        // Still while Gesit works: a moving window would keep the screen
        // from ever looking settled to it.
        let moving = !self.calm && self.focused && matches!(activity, "listening" | "asking");
        let (mark, side) = self.mark(ui.ctx(), head.mood, moving);
        if moving {
            ui.ctx().request_repaint_after(Duration::from_millis(40));
        }
        let disc = Badge::DISC * MARK_SCALE;
        let mark_rect = Rect::from_center_size(
            pos2(rect.left() + 22.0 + disc / 2.0, rect.center().y),
            vec2(side, side),
        );
        ui.painter().image(
            mark,
            mark_rect,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );

        let mut controls = ui.new_child(
            UiBuilder::new()
                .id_salt("header-controls")
                .max_rect(rect.shrink2(vec2(18.0, 0.0)))
                .layout(Layout::right_to_left(Align::Center)),
        );
        controls.spacing_mut().item_spacing = vec2(10.0, 0.0);
        if widgets::close(&mut controls, &theme)
            .on_hover_text("Close this window")
            .clicked()
        {
            self.wants_close = true;
        }
        controls.add_space(6.0);
        match &shared.state {
            None => {
                controls.add_enabled_ui(!shared.starting, |ui| {
                    if widgets::button(ui, &theme, Kind::Primary, "Start Gesit").clicked() {
                        let mut shared = self.shared.lock().unwrap();
                        shared.starting = true;
                        shared.start_error.clear();
                        drop(shared);
                        self.send(Job::Start);
                    }
                });
            }
            Some(_) if activity == "asking" => {
                if widgets::button(&mut controls, &theme, Kind::Primary, "Allow").clicked() {
                    self.send(Job::Tell(Request::Approve { yes: true }));
                }
                if widgets::button(&mut controls, &theme, Kind::Plain, "Deny").clicked() {
                    self.send(Job::Tell(Request::Approve { yes: false }));
                }
            }
            Some(_) if activity == "working" => {
                if widgets::button(&mut controls, &theme, Kind::Plain, "Stop").clicked() {
                    self.send(Job::Tell(Request::Stop));
                }
            }
            Some(_) if activity == "locked" => {}
            Some(state) => {
                let mut on = state.wants_listening;
                if widgets::toggle(&mut controls, &theme, &mut on, "Listening").changed() {
                    let mode = if on { ListenMode::On } else { ListenMode::Off };
                    self.send(Job::Tell(Request::Listen { mode }));
                }
                widgets::remark(&mut controls, theme.quiet, "Listening");
            }
        }

        let left = rect.left() + 22.0 + disc + 14.0;
        let right = (controls.min_rect().left() - 18.0).max(left + 80.0);
        let words = Rect::from_min_max(
            pos2(left, rect.center().y - 21.0),
            pos2(right, rect.center().y + 21.0),
        );
        let mut text = ui.new_child(
            UiBuilder::new()
                .id_salt("headline")
                .max_rect(words)
                .layout(Layout::top_down(Align::Min)),
        );
        text.spacing_mut().item_spacing.y = 2.0;
        text.add(
            egui::Label::new(
                RichText::new(head.title)
                    .font(FontId::new(16.0, theme::bold()))
                    .color(theme.text),
            )
            .truncate()
            .selectable(false),
        );
        let detail_color = if head.mood == Mood::Fail {
            theme.fail
        } else {
            theme.quiet
        };
        text.add(
            egui::Label::new(
                RichText::new(&head.detail)
                    .font(FontId::new(12.5, FontFamily::Proportional))
                    .color(detail_color),
            )
            .truncate()
            .selectable(false),
        );
    }

    fn rail(&mut self, ui: &mut Ui, rect: Rect) {
        let theme = self.theme.clone();
        let mut list = ui.new_child(
            UiBuilder::new()
                .id_salt("rail")
                .max_rect(rect.shrink2(vec2(10.0, 12.0)))
                .layout(Layout::top_down(Align::Min)),
        );
        list.spacing_mut().item_spacing.y = 2.0;
        for page in Page::ALL {
            if widgets::rail_item(&mut list, &theme, self.page == page, page.name()).clicked() {
                self.page = page;
                self.notice = None;
            }
        }
        ui.painter().text(
            pos2(rect.left() + 24.0, rect.bottom() - 20.0),
            egui::Align2::LEFT_CENTER,
            concat!("Version ", env!("CARGO_PKG_VERSION")),
            FontId::new(12.5, FontFamily::Proportional),
            theme.quiet,
        );
    }

    fn content(&mut self, ui: &mut Ui, rect: Rect, shared: &Shared) {
        let theme = self.theme.clone();
        let mut area = ui.new_child(
            UiBuilder::new()
                .id_salt("content")
                .max_rect(rect)
                .layout(Layout::top_down(Align::Min)),
        );
        egui::ScrollArea::vertical()
            .id_salt(self.page.name())
            .auto_shrink([false, false])
            .show(&mut area, |ui| {
                egui::Frame::new()
                    .inner_margin(egui::Margin {
                        left: 28,
                        right: 28,
                        top: 22,
                        bottom: 28,
                    })
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing = vec2(10.0, 0.0);
                        if let Some(notice) = self.notice.clone() {
                            widgets::callout(ui, &theme, Tone::Fail, "", &notice);
                            ui.add_space(16.0);
                        }
                        match self.config.clone() {
                            Ok(config) => match self.page {
                                Page::General => self.general(ui, &config, shared),
                                Page::Voice => self.voice(ui, &config, shared),
                                Page::Hearing => self.hearing(ui, &config, shared),
                                Page::Memory => self.remembered(ui, &config),
                                Page::Model => self.model(ui, &config),
                                Page::Safety => self.safety(ui, &config),
                                Page::About => self.about(ui, shared),
                            },
                            Err(problem) => self.problem(ui, &problem),
                        }
                    });
            });
    }

    /// Shown instead of the pages when the settings file cannot be used.
    fn problem(&mut self, ui: &mut Ui, problem: &str) {
        let theme = self.theme.clone();
        widgets::page(
            ui,
            &theme,
            "The settings file needs a look",
            "Gesit cannot read it, so there is nothing to show here yet.",
        );
        ui.add_space(16.0);
        widgets::callout(ui, &theme, Tone::Fail, "What is wrong", &sentence(problem));
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            if widgets::button(ui, &theme, Kind::Primary, "Open the file").clicked()
                && let Err(e) = open_path(&config::config_path())
            {
                self.notice = Some(sentence(&format!("{e:#}")));
            }
            if widgets::button(ui, &theme, Kind::Plain, "Read it again").clicked() {
                self.reread();
            }
        });
    }

    fn general(&mut self, ui: &mut Ui, config: &Config, shared: &Shared) {
        let theme = self.theme.clone();
        widgets::page(
            ui,
            &theme,
            "General",
            "How Gesit starts and where it shows itself.",
        );
        ui.add_space(14.0);
        widgets::group(ui, &theme, |g| {
            g.row(
                "Name",
                "What the assistant is called. You can also just tell it: \u{201c}from now on you are Jarvis\u{201d}.",
                |ui| {
                    if widgets::field(ui, &mut self.form.name, "Gesit", 230.0).lost_focus() {
                        let name = self.form.name.trim().to_string();
                        if !name.is_empty() && name != config.app.name {
                            self.set(&["app", "name"], Change::Text(name));
                        }
                    }
                },
            );
            g.row("Start when I log in", WORDS.at_login, |ui| {
                let mut on = self.autostart;
                if widgets::toggle(ui, &theme, &mut on, "Start when I log in").changed() {
                    match setup::set_autostart(on) {
                        Ok(()) => {
                            self.autostart = on;
                            self.notice = None;
                        }
                        Err(e) => self.notice = Some(sentence(&format!("{e:#}"))),
                    }
                }
            });
            g.row("Listen as soon as it starts", WORDS.listen_later, |ui| {
                let mut on = config.voice.listen_on_start;
                if widgets::toggle(ui, &theme, &mut on, "Listen as soon as it starts").changed() {
                    self.save(&[(&["voice", "listen_on_start"], Change::Flag(on))], false);
                }
            });
            g.row(
                "Keep running when this window closes",
                WORDS.keep_running,
                |ui| {
                    let mut on = config.app.close_to_tray;
                    let label = "Keep running when this window closes";
                    if widgets::toggle(ui, &theme, &mut on, label).changed() {
                        self.save(&[(&["app", "close_to_tray"], Change::Flag(on))], false);
                    }
                },
            );
        });

        widgets::section(ui, &theme, "On-screen bar");
        widgets::group(ui, &theme, |g| {
            g.row(
                "Show what Gesit hears and does",
                "A small bar at the edge of the screen, in place of notifications. Clicks pass through it.",
                |ui| {
                    let mut on = config.app.overlay;
                    let label = "Show what Gesit hears and does";
                    if widgets::toggle(ui, &theme, &mut on, label).changed() {
                        self.set(&["app", "overlay"], Change::Flag(on));
                    }
                },
            );
            g.row(
                "Where it sits",
                "The edge of the main display the bar appears at.",
                |ui| {
                    ui.add_enabled_ui(config.app.overlay, |ui| {
                        let mut edge = config.app.overlay_position;
                        let options = [(Edge::Bottom, "Bottom"), (Edge::Top, "Top")];
                        if widgets::segmented(ui, &theme, &mut edge, &options) {
                            let name = match edge {
                                Edge::Bottom => "bottom",
                                Edge::Top => "top",
                            };
                            self.set(&["app", "overlay_position"], Change::Text(name.into()));
                        }
                    });
                },
            );
            g.row(
                "Look",
                "Quiet is plain and dark, Paper plain and light, Aurora has flowing colour and a glow.",
                |ui| {
                    ui.add_enabled_ui(config.app.overlay, |ui| {
                        let mut look = config.app.theme;
                        let options = [
                            (BarTheme::Quiet, "Quiet"),
                            (BarTheme::Paper, "Paper"),
                            (BarTheme::Aurora, "Aurora"),
                        ];
                        if widgets::segmented(ui, &theme, &mut look, &options) {
                            self.set(&["app", "theme"], Change::Text(look.key().into()));
                        }
                    });
                },
            );
            g.row("See it", "Shows the bar for a moment.", |ui| {
                let can = config.app.overlay && shared.state.is_some() && self.reload_at.is_none();
                ui.add_enabled_ui(can, |ui| {
                    if widgets::button(ui, &theme, Kind::Plain, "Show the bar").clicked() {
                        self.send(Job::Tell(Request::Preview));
                    }
                });
            });
        });
    }

    fn voice(&mut self, ui: &mut Ui, config: &Config, shared: &Shared) {
        let theme = self.theme.clone();
        let in_use = config.voice.engine();
        widgets::page(
            ui,
            &theme,
            "Voice",
            "How Gesit turns what you say into text.",
        );
        widgets::section(ui, &theme, "Speech recognition");
        let mut picked = None;
        widgets::group(ui, &theme, |g| {
            for (engine, title, note) in ENGINES {
                let tag = (in_use == engine).then_some(("In use", theme.accent));
                if g.choice(self.engine == engine, true, title, note, tag)
                    .clicked()
                {
                    picked = Some(engine);
                }
            }
            g.choice(
                false,
                false,
                "Built into the system",
                BUILT_IN_SPEECH.0,
                Some((BUILT_IN_SPEECH.1, theme.quiet)),
            );
        });
        if let Some(engine) = picked {
            self.pick_engine(engine, config);
        }

        match self.engine {
            Engine::Whisper => self.whisper(ui, config, shared),
            Engine::Qwen => self.qwen(ui, config, shared),
            Engine::Parakeet => self.parakeet(ui, config, shared),
            Engine::Endpoint => self.endpoint(ui, config),
        }

        widgets::section(ui, &theme, "Graphics card");
        let (can, note) = gpu_note(self.engine);
        widgets::group(ui, &theme, |g| {
            g.row("Use the graphics card", &note, |ui| {
                ui.add_enabled_ui(can, |ui| {
                    let mut on = can && config.voice.gpu;
                    if widgets::toggle(ui, &theme, &mut on, "Use the graphics card").changed() {
                        self.set(&["voice", "gpu"], Change::Flag(on));
                    }
                });
            });
        });

        widgets::section(ui, &theme, "Understanding you");
        widgets::group(ui, &theme, |g| {
            g.row(
                "Microphone",
                "System default follows what the system's sound settings say, also when that changes.",
                |ui| {
                    let chosen = config.voice.microphone.trim();
                    let mut next = None;
                    egui::ComboBox::from_id_salt("microphone")
                        .selected_text(microphone_label(&self.microphones, chosen))
                        .width(260.0)
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_label(chosen.is_empty(), "System default")
                                .clicked()
                            {
                                next = Some(String::new());
                            }
                            for source in &self.microphones {
                                if ui
                                    .selectable_label(source.name == chosen, source.label.as_str())
                                    .clicked()
                                {
                                    next = Some(source.name.clone());
                                }
                            }
                        });
                    if let Some(name) = next
                        && name != chosen
                    {
                        self.set(&["voice", "microphone"], Change::Text(name));
                    }
                },
            );
            g.row("Languages", language_note(in_use), |ui| {
                let chosen = config.voice.languages();
                let mut next = None;
                egui::ComboBox::from_id_salt("language")
                    .selected_text(language_summary(&chosen))
                    .width(220.0)
                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                    .show_ui(ui, |ui| {
                        if ui
                            .selectable_label(chosen.is_empty(), "Any language")
                            .clicked()
                        {
                            next = Some(String::new());
                        }
                        ui.separator();
                        // Codes written into the file by hand stay listed.
                        let extra = chosen
                            .iter()
                            .filter(|code| language_name(code).is_none())
                            .map(|code| (code.as_str(), code.as_str()));
                        for (code, name) in LANGUAGES.iter().copied().chain(extra) {
                            let mut on = chosen.iter().any(|c| c == code);
                            if ui.checkbox(&mut on, name).changed() {
                                next = Some(toggle_language(&chosen, code));
                            }
                        }
                    });
                if let Some(list) = next
                    && config::languages(&list) != chosen
                {
                    self.set(&["voice", "language"], Change::Text(list));
                }
            });
            g.row(
                "Wake word",
                "A word every request must begin with, such as \u{201c}computer\u{201d}. Empty: Gesit acts on everything it hears.",
                |ui| {
                    if widgets::field(ui, &mut self.form.wake_word, "None", 230.0).lost_focus() {
                        let word = self.form.wake_word.trim().to_string();
                        if word != config.voice.wake_word {
                            self.set(&["voice", "wake_word"], Change::Text(word));
                        }
                    }
                },
            );
            g.row(
                "Names to expect",
                "People, projects and terms it should recognise. The names of your apps are picked up by themselves.",
                |ui| {
                    if widgets::field(ui, &mut self.form.vocabulary, "None", 230.0).lost_focus() {
                        let names = self.form.vocabulary.trim().to_string();
                        if names != config.voice.vocabulary {
                            self.set(&["voice", "vocabulary"], Change::Text(names));
                        }
                    }
                },
            );
            g.row(
                "Listen faster",
                "Acts after a shorter silence. A long pause in the middle of a sentence then splits it. You can also just say \u{201c}listen faster\u{201d}.",
                |ui| {
                    let mut on = config.voice.pace == Pace::Fast;
                    if widgets::toggle(ui, &theme, &mut on, "Listen faster").changed() {
                        let pace = if on { Pace::Fast } else { Pace::Normal };
                        self.set(&["voice", "pace"], Change::Text(pace.key().into()));
                    }
                },
            );
            g.row(
                "Speech level",
                "The quietest sound that can count as speech. Gesit learns the room's steady noise by itself; lower this if it misses you.",
                |ui| {
                    let slider = egui::Slider::new(&mut self.form.threshold, 0.004..=0.08)
                        .logarithmic(true)
                        .show_value(false);
                    let response = ui.add(slider);
                    let settled =
                        response.drag_stopped() || (response.changed() && !response.dragged());
                    let level = (f64::from(self.form.threshold) * 1000.0).round() / 1000.0;
                    if settled && (level - f64::from(config.voice.threshold)).abs() > 0.0004 {
                        self.set(&["voice", "threshold"], Change::Number(level));
                    }
                },
            );
        });
    }

    fn hearing(&mut self, ui: &mut Ui, config: &Config, shared: &Shared) {
        let theme = self.theme.clone();
        widgets::page(
            ui,
            &theme,
            "Meetings",
            "Among people Gesit follows the talk and helps you in it: what to answer, how to say it, what code to write.",
        );
        ui.add_space(14.0);
        let state = shared.state.as_ref();
        let running = state.is_some() && self.reload_at.is_none();
        let mode = state.map_or(Mode::Assistant, |state| state.mode);
        let call = call_word(config).to_string();
        widgets::group(ui, &theme, |g| {
            let note = match (mode, state) {
                (Mode::Meeting, Some(state)) => format!(
                    "Meeting: what is said is being written to {}, and the panel shows what you can answer. Say \u{201c}{call}\u{201d} first to have Gesit do something.",
                    state.meeting_file,
                ),
                (Mode::Coding, _) => format!(
                    "Coding: Gesit follows the talk and your screen, and the panel shows the code to write. Say \u{201c}{call}\u{201d} first to have it do something."
                ),
                _ => "Assistant: what you say gets done. Meeting: Gesit writes down what is said and helps you answer; the notes are written into Documents/Gesit when you leave the mode. Coding: it shows the code to write for what is asked or on your screen.".to_string(),
            };
            g.row("Mode", &note, |ui| {
                ui.add_enabled_ui(running, |ui| {
                    let mut picked = mode;
                    let modes = Mode::ALL.map(|mode| (mode, mode.label()));
                    if widgets::segmented(ui, &theme, &mut picked, &modes) {
                        self.send(Job::Tell(Request::Hear {
                            control: Control::Mode(picked),
                        }));
                    }
                });
            });
            g.row(
                "The panel",
                "A small window that stays above the others, with the help of the mode you are in and a field to type into. It shrinks to a dot. It is an ordinary window: a shared screen shows it too.",
                |ui| {
                    ui.add_enabled_ui(running, |ui| {
                        if widgets::button(ui, &theme, Kind::Plain, "Open the panel").clicked() {
                            self.send(Job::Tell(Request::Panel));
                        }
                    });
                },
            );
        });

        widgets::section(ui, &theme, "Help in a meeting");
        widgets::group(ui, &theme, |g| {
            g.row(
                "The meeting's language",
                "What you can say is worded in it, whatever language you say or type it in.",
                |ui| {
                    if widgets::field(ui, &mut self.form.meeting_language, "English", 200.0)
                        .lost_focus()
                    {
                        let language = self.form.meeting_language.trim().to_string();
                        if language.is_empty() {
                            self.form.meeting_language = config.hearing.meeting_language.clone();
                        } else if language != config.hearing.meeting_language {
                            self.send(Job::Tell(Request::Hear {
                                control: Control::MeetingLanguage(language.clone()),
                            }));
                            self.save(
                                &[(&["hearing", "meeting_language"], Change::Text(language))],
                                false,
                            );
                        }
                    }
                },
            );
            g.row(
                "Replies",
                "Suggest: when you are asked something, the panel shows what you can answer, and what you say yourself is worded too. Only mine: it words what you say or type and suggests nothing. Off: it only writes down.",
                |ui| {
                    let mut replies = config.hearing.reply;
                    let kinds = [
                        (Replies::Suggest, "Suggest"),
                        (Replies::Translate, "Only mine"),
                        (Replies::Off, "Off"),
                    ];
                    if widgets::segmented(ui, &theme, &mut replies, &kinds) {
                        self.send(Job::Tell(Request::Hear {
                            control: Control::Replies(replies),
                        }));
                        self.save(
                            &[(&["hearing", "reply"], Change::Text(replies.key().into()))],
                            false,
                        );
                    }
                },
            );
            g.row(
                "Show the conversation",
                "The panel shows what is said as it is said. Off: only the help. It is written to the meeting's file either way.",
                |ui| {
                    let mut on = config.hearing.transcript;
                    if widgets::toggle(ui, &theme, &mut on, "Show the conversation").changed() {
                        self.send(Job::Tell(Request::Hear {
                            control: Control::Transcript(on),
                        }));
                        self.save(&[(&["hearing", "transcript"], Change::Flag(on))], false);
                    }
                },
            );
        });

        widgets::section(ui, &theme, "The computer's sound");
        widgets::group(ui, &theme, |g| {
            g.row("Listen to what the computer plays", HEARS_COMPUTER, |ui| {
                let mut on = config.hearing.computer;
                let label = "Listen to what the computer plays";
                if widgets::toggle(ui, &theme, &mut on, label).changed() {
                    self.set(&["hearing", "computer"], Change::Flag(on));
                }
            });
            g.row(
                "Captions",
                "Shows what is being said as text on the bar, a sentence at a time.",
                |ui| {
                    // A translation is a caption too.
                    let mut on =
                        config.hearing.captions || !config.hearing.translate.trim().is_empty();
                    if widgets::toggle(ui, &theme, &mut on, "Captions").changed() {
                        let mut changes: Vec<(&[&str], Change)> =
                            vec![(&["hearing", "captions"], Change::Flag(on))];
                        if !on {
                            changes.push((&["hearing", "translate"], Change::Text(String::new())));
                        }
                        self.save(&changes, true);
                    }
                },
            );
            g.row(
                "Translate into",
                "A language, such as Indonesian: captions are shown in it, the original underneath, and in a meeting you are told in it what a suggested reply means. Each line goes to your quick model.",
                |ui| {
                    if widgets::field(ui, &mut self.form.translate, "No translation", 200.0)
                        .lost_focus()
                    {
                        let language = self.form.translate.trim().to_string();
                        if language != config.hearing.translate {
                            self.set(&["hearing", "translate"], Change::Text(language));
                        }
                    }
                },
            );
        });
    }

    fn remembered(&mut self, ui: &mut Ui, config: &Config) {
        let theme = self.theme.clone();
        widgets::page(
            ui,
            &theme,
            "Memory",
            "What Gesit knows about you between requests, so it understands you the first time.",
        );
        ui.add_space(14.0);
        widgets::group(ui, &theme, |g| {
            g.row(
                "Learn by itself",
                "Lets it write down what helps next time: your name, what you prefer, words it misheard. Never passwords.",
                |ui| {
                    let mut on = config.memory.learn;
                    if widgets::toggle(ui, &theme, &mut on, "Learn by itself").changed() {
                        self.save(&[(&["memory", "learn"], Change::Flag(on))], true);
                    }
                },
            );
            g.row(
                "Also read what Claude Code remembers",
                "Gives it the memory notes Claude Code keeps on this computer, which T3 Code uses too. They go to your model with each request.",
                |ui| {
                    let mut on = config.shares_memory();
                    let label = "Also read what Claude Code remembers";
                    if widgets::toggle(ui, &theme, &mut on, label).changed() {
                        self.save(&[(&["memory", "shared"], Change::Flag(on))], true);
                    }
                },
            );
        });

        widgets::section(ui, &theme, "What it remembers");
        let facts = self.memory.facts.clone();
        let mut forget = None;
        widgets::group(ui, &theme, |g| {
            if facts.is_empty() {
                g.fact(
                    "Nothing yet",
                    "Tell it something about you, or add it here.",
                    |_| {},
                );
            }
            for (index, fact) in facts.iter().enumerate() {
                g.row(fact, "", |ui| {
                    if widgets::button(ui, &theme, Kind::Plain, "Forget").clicked() {
                        forget = Some(index);
                    }
                });
            }
            g.row("Add", "One sentence about you or how you work.", |ui| {
                let typed = widgets::field(
                    ui,
                    &mut self.form.fact,
                    "I write my notes in Obsidian",
                    300.0,
                );
                let entered =
                    typed.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
                if entered && !self.form.fact.trim().is_empty() {
                    let fact = std::mem::take(&mut self.form.fact);
                    self.remember(|memory| {
                        memory.remember(&fact);
                    });
                }
            });
        });
        if let Some(index) = forget {
            self.remember(|memory| {
                if index < memory.facts.len() {
                    memory.facts.remove(index);
                }
            });
        }

        widgets::section(ui, &theme, "Names and terms you say");
        let words = self.memory.words.clone();
        let mut drop_word = None;
        widgets::group(ui, &theme, |g| {
            g.fact(
                "Known to the speech engine",
                "Spelled as they should come out. Gesit adds to these when it finds it misheard one.",
                |_| {},
            );
            for (index, word) in words.iter().enumerate() {
                g.row(word, "", |ui| {
                    if widgets::button(ui, &theme, Kind::Plain, "Remove").clicked() {
                        drop_word = Some(index);
                    }
                });
            }
            g.row("Add", "Several at once with commas between them.", |ui| {
                let typed = widgets::field(ui, &mut self.form.word, "Discord, Tailscale", 300.0);
                let entered =
                    typed.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
                if entered && !self.form.word.trim().is_empty() {
                    let words = std::mem::take(&mut self.form.word);
                    self.remember(|memory| {
                        memory.learn(&words);
                    });
                }
            });
        });
        if let Some(index) = drop_word {
            self.remember(|memory| {
                if index < memory.words.len() {
                    memory.words.remove(index);
                }
            });
        }
    }

    /// Choosing an engine shows its settings; it is put to use at once when
    /// it can work as it is.
    fn pick_engine(&mut self, engine: Engine, config: &Config) {
        self.engine = engine;
        if config.voice.engine() == engine {
            return;
        }
        let ready = match engine {
            Engine::Whisper => stt::BUILT_IN,
            Engine::Qwen => qwen::ready(config.voice.qwen_model, false),
            Engine::Parakeet => parakeet::ready(false),
            Engine::Endpoint => config.voice.stt_base_url.is_some(),
        };
        if ready {
            self.set(&["voice", "engine"], Change::Text(engine.key().into()));
        }
    }

    fn whisper(&mut self, ui: &mut Ui, config: &Config, shared: &Shared) {
        let theme = self.theme.clone();
        widgets::section(ui, &theme, "Whisper model");
        if !stt::BUILT_IN {
            widgets::callout(
                ui,
                &theme,
                Tone::Warn,
                "Not in this copy of Gesit",
                "It was built without Whisper. Choose another way to hear you above.",
            );
            return;
        }
        let in_use = config.voice.engine() == Engine::Whisper;
        let busy = shared.fetch.is_some();
        let listed = stt::OFFERS
            .iter()
            .any(|offer| offer.name == config.voice.model);
        widgets::group(ui, &theme, |g| {
            if !listed {
                g.row(&config.voice.model, "Named in the settings file.", |ui| {
                    if in_use {
                        widgets::remark(ui, theme.accent, "In use");
                    }
                });
            }
            for offer in stt::OFFERS {
                let title = format!("{} \u{b7} {}", offer.label, size_label(offer.bytes));
                let chosen = offer.name == config.voice.model;
                let here = stt::model(offer.name).is_ok_and(|model| model.path.is_file());
                let fetching = shared
                    .fetch
                    .as_ref()
                    .filter(|fetching| fetching.what == Fetch::Whisper(offer.name.into()));
                g.row(&title, offer.note, |ui| {
                    if let Some(fetching) = fetching {
                        fetch_progress(ui, &theme, fetching);
                    } else if chosen && in_use {
                        widgets::remark(ui, theme.accent, "In use");
                    } else if here || chosen {
                        if widgets::button(ui, &theme, Kind::Plain, "Use").clicked() {
                            self.use_whisper(offer.name);
                        }
                    } else {
                        ui.add_enabled_ui(!busy, |ui| {
                            if widgets::button(ui, &theme, Kind::Plain, "Download").clicked() {
                                self.start_fetch(Fetch::Whisper(offer.name.into()));
                            }
                        });
                    }
                });
            }
        });
    }

    /// Qwen3-ASR's panel: a row for each size of the model, to download
    /// and to switch between.
    fn qwen(&mut self, ui: &mut Ui, config: &Config, shared: &Shared) {
        let theme = self.theme.clone();
        widgets::section(ui, &theme, "Qwen3-ASR model");
        let gpu = config.voice.gpu;
        let engine_in_use = config.voice.engine() == Engine::Qwen;
        let busy = shared.fetch.is_some();
        let (mut waits, mut on_processor) = (false, false);
        widgets::group(ui, &theme, |g| {
            for size in QwenSize::ALL {
                let chosen = config.voice.qwen_model == size;
                let in_use = engine_in_use && chosen;
                let ready = qwen::ready(size, gpu);
                let usable = qwen::ready(size, false);
                waits |= in_use && !usable;
                on_processor |= in_use && usable && !ready;
                let fetch = Fetch::Qwen(size, gpu);
                let fetching = shared
                    .fetch
                    .as_ref()
                    .filter(|fetching| fetching.what == fetch);
                g.row(qwen::title(size), qwen_note(size), |ui| {
                    if let Some(fetching) = fetching {
                        fetch_progress(ui, &theme, fetching);
                    } else if ready && in_use {
                        widgets::remark(ui, theme.accent, "In use");
                    } else if ready || (usable && !in_use) {
                        if widgets::button(ui, &theme, Kind::Plain, "Use").clicked() {
                            self.use_qwen(size);
                        }
                    } else {
                        ui.add_enabled_ui(!busy, |ui| {
                            let missing = qwen::missing_bytes(size, gpu);
                            let label = format!("Download \u{b7} {}", size_label(missing));
                            if widgets::button(ui, &theme, Kind::Primary, &label).clicked() {
                                self.start_fetch(fetch.clone());
                            }
                        });
                    }
                });
            }
        });
        if waits {
            ui.add_space(12.0);
            widgets::callout(
                ui,
                &theme,
                Tone::Warn,
                "Not downloaded yet",
                "Gesit cannot hear you until this is downloaded.",
            );
        } else if on_processor {
            ui.add_space(12.0);
            widgets::callout(
                ui,
                &theme,
                Tone::Info,
                "On the processor for now",
                "The graphics card takes its own copy of this engine. Until it is downloaded, the processor does the work.",
            );
        }
    }

    fn parakeet(&mut self, ui: &mut Ui, config: &Config, shared: &Shared) {
        let gpu = config.voice.gpu;
        let engine = Beside {
            engine: Engine::Parakeet,
            fetch: Fetch::Parakeet(gpu),
            section: "Parakeet",
            title: "Parakeet Unified English 0.6B",
            note: "Runs beside Gesit and uses about 600 MB of memory. It hears English only; other languages come out wrong.",
            ready: parakeet::ready(gpu),
            usable: parakeet::ready(false),
            available: parakeet::available(gpu),
            missing: parakeet::missing_bytes(gpu),
        };
        self.beside(ui, config, shared, &engine);
    }

    /// The panel of an engine that runs as its own program: download it,
    /// then use it.
    fn beside(&mut self, ui: &mut Ui, config: &Config, shared: &Shared, engine: &Beside) {
        let theme = self.theme.clone();
        widgets::section(ui, &theme, engine.section);
        let in_use = config.voice.engine() == engine.engine;
        let busy = shared.fetch.is_some();
        let fetching = shared
            .fetch
            .as_ref()
            .filter(|fetching| fetching.what == engine.fetch);
        widgets::group(ui, &theme, |g| {
            g.row(engine.title, engine.note, |ui| {
                if let Some(fetching) = fetching {
                    fetch_progress(ui, &theme, fetching);
                } else if engine.ready && in_use {
                    widgets::remark(ui, theme.accent, "In use");
                } else if engine.ready || (engine.usable && !in_use) {
                    if widgets::button(ui, &theme, Kind::Plain, "Use").clicked() {
                        self.set(
                            &["voice", "engine"],
                            Change::Text(engine.engine.key().into()),
                        );
                    }
                } else if engine.available {
                    ui.add_enabled_ui(!busy, |ui| {
                        let label = format!("Download \u{b7} {}", size_label(engine.missing));
                        if widgets::button(ui, &theme, Kind::Primary, &label).clicked() {
                            self.start_fetch(engine.fetch.clone());
                        }
                    });
                } else {
                    widgets::remark(ui, theme.quiet, "Not for this computer");
                }
            });
        });
        if !engine.available {
            ui.add_space(12.0);
            widgets::callout(
                ui,
                &theme,
                Tone::Info,
                "No ready-made program for this computer",
                "Its makers publish none for this system and processor. Choose another way to hear you above.",
            );
        } else if in_use && !engine.usable {
            ui.add_space(12.0);
            widgets::callout(
                ui,
                &theme,
                Tone::Warn,
                "Not downloaded yet",
                "Gesit cannot hear you until this is downloaded.",
            );
        } else if in_use && !engine.ready {
            ui.add_space(12.0);
            widgets::callout(
                ui,
                &theme,
                Tone::Info,
                "On the processor for now",
                "The graphics card takes its own copy of this engine. Until it is downloaded, the processor does the work.",
            );
        }
    }

    fn endpoint(&mut self, ui: &mut Ui, config: &Config) {
        let theme = self.theme.clone();
        widgets::section(ui, &theme, "Speech server");
        let voice = &config.voice;
        widgets::group(ui, &theme, |g| {
            g.row(
                "Address",
                "Where the service is, such as https://api.openai.com/v1.",
                |ui| {
                    if !widgets::field(ui, &mut self.form.endpoint, "https://", 230.0).lost_focus()
                    {
                        return;
                    }
                    let address = self.form.endpoint.trim().to_string();
                    let current = voice.stt_base_url.clone().unwrap_or_default();
                    if address == current {
                        return;
                    }
                    if !address.is_empty() {
                        self.save(
                            &[
                                (&["voice", "stt_base_url"], Change::Text(address)),
                                (&["voice", "engine"], Change::Text("endpoint".into())),
                            ],
                            true,
                        );
                    } else if voice.engine() == Engine::Endpoint {
                        self.form.endpoint = current;
                        self.notice = Some(
                            "A speech server needs an address. Choose another way to hear you first."
                                .into(),
                        );
                    } else {
                        self.set(&["voice", "stt_base_url"], Change::Remove);
                    }
                },
            );
            g.row("Model", "The model the service is asked for.", |ui| {
                if widgets::field(ui, &mut self.form.endpoint_model, "whisper-1", 230.0)
                    .lost_focus()
                {
                    let model = self.form.endpoint_model.trim().to_string();
                    if model.is_empty() {
                        self.form.endpoint_model = voice.stt_model.clone();
                    } else if model != voice.stt_model {
                        self.set(&["voice", "stt_model"], Change::Text(model));
                    }
                }
            });
            g.row(
                "Key",
                "The name of the line in ~/.config/gesit/env that holds the service's key. Empty when it needs none.",
                |ui| {
                    if widgets::field(ui, &mut self.form.endpoint_key, "OPENAI_API_KEY", 230.0)
                        .lost_focus()
                    {
                        let key = self.form.endpoint_key.trim().to_string();
                        if key == voice.stt_api_key_env.clone().unwrap_or_default() {
                            return;
                        }
                        let change = if key.is_empty() {
                            Change::Remove
                        } else {
                            Change::Text(key)
                        };
                        self.set(&["voice", "stt_api_key_env"], change);
                    }
                },
            );
        });
    }

    fn model(&mut self, ui: &mut Ui, config: &Config) {
        let theme = self.theme.clone();
        widgets::page(
            ui,
            &theme,
            "Model",
            "The AI that looks at the screen and decides what to do.",
        );
        if self.helper(ui, config) {
            return;
        }
        widgets::section(ui, &theme, "All providers");
        let mut picked = None;
        widgets::group(ui, &theme, |g| {
            for (name, provider) in &config.providers {
                let active = *name == config.provider;
                let tag = active.then_some(("In use", theme.accent));
                if g.choice(active, true, name, &describe(provider), tag)
                    .clicked()
                    && !active
                {
                    picked = Some(name.clone());
                }
            }
        });
        if let Some(name) = picked {
            self.set(&["provider"], Change::Text(name));
            return;
        }

        let name = config.provider.as_str();
        widgets::section(ui, &theme, &format!("Settings for {name}"));
        widgets::group(ui, &theme, |g| match config.active_provider() {
            ProviderConfig::Anthropic {
                model,
                effort,
                speed,
                ..
            } => {
                self.model_row(g, name, model, false);
                self.effort_row(g, name, effort.as_deref());
                g.row(
                    "Fast mode",
                    "Quicker answers on the models that have it. It costs more.",
                    |ui| {
                        let mut on = speed.as_deref() == Some("fast");
                        if widgets::toggle(ui, &theme, &mut on, "Fast mode").changed() {
                            let change = if on {
                                Change::Text("fast".into())
                            } else {
                                Change::Remove
                            };
                            self.set(&["providers", name, "speed"], change);
                        }
                    },
                );
            }
            ProviderConfig::ClaudeCode { model, effort, .. } => {
                self.model_row(g, name, model.as_deref().unwrap_or_default(), true);
                self.effort_row(g, name, effort.as_deref());
            }
            ProviderConfig::Harness { model, effort, .. } => {
                self.model_row(g, name, model.as_deref().unwrap_or_default(), true);
                self.effort_row(g, name, effort.as_deref());
            }
            ProviderConfig::Openai { model, .. } => self.model_row(g, name, model, false),
            ProviderConfig::Command { command } => {
                g.row("Command", &command.join(" "), |_| {});
            }
        });

        let check = setup::provider_check(config);
        if !check.ok {
            ui.add_space(12.0);
            widgets::callout(
                ui,
                &theme,
                Tone::Warn,
                "This provider is not ready",
                &sentence(&check.hint),
            );
        }

        self.quick_model(ui, config);

        ui.add_space(16.0);
        widgets::group(ui, &theme, |g| {
            g.row(
                "More providers",
                "OpenAI-compatible services, local models and other agent tools are added in the settings file.",
                |ui| {
                    if widgets::button(ui, &theme, Kind::Plain, "Open the file").clicked()
                        && let Err(e) = open_path(&config::config_path())
                    {
                        self.notice = Some(sentence(&format!("{e:#}")));
                    }
                },
            );
        });
    }

    /// The agents on this computer, to pick one from. True when one was.
    fn helper(&mut self, ui: &mut Ui, config: &Config) -> bool {
        let theme = self.theme.clone();
        widgets::section(ui, &theme, "Use an AI you already have");
        let helpers = helpers();
        let active = config.active_provider();
        let mut picked = None;
        let mut wanted = None;
        widgets::group(ui, &theme, |g| {
            g.row(
                "AI on this computer",
                "Gesit passes your request to it and lends it the screen, the mouse and the keyboard. It signs in by itself: Gesit never sees that account.",
                |ui| {
                    let shown = helpers
                        .iter()
                        .find(|helper| is_helper(active, helper))
                        .map_or("Pick one", |helper| helper.name);
                    egui::ComboBox::from_id_salt("helper")
                        .selected_text(shown)
                        .width(220.0)
                        .show_ui(ui, |ui| {
                            for helper in &helpers {
                                let current = is_helper(active, helper);
                                let label = if helper.installed {
                                    helper.name.to_string()
                                } else {
                                    format!("{} (not installed)", helper.name)
                                };
                                let choice = egui::Button::selectable(current, label);
                                if ui.add_enabled(helper.installed, choice).clicked() && !current {
                                    picked = Some(helper);
                                }
                            }
                        });
                },
            );
            for helper in helpers.iter().filter(|helper| !helper.installed) {
                g.fact(helper.name, "Not on this computer yet.", |ui| {
                    if widgets::button(ui, &theme, Kind::Plain, "How to get it").clicked() {
                        wanted = Some(helper.get);
                    }
                });
            }
        });
        if let Some(address) = wanted
            && let Err(e) = open_path(Path::new(address))
        {
            self.notice = Some(sentence(&format!("{e:#}")));
        }
        let Some(helper) = picked else { return false };
        // One that is in the settings already keeps what stands there.
        let known = config
            .providers
            .iter()
            .find(|(_, provider)| is_helper(provider, helper))
            .map(|(name, _)| name.clone());
        if let Some(name) = known {
            self.set(&["provider"], Change::Text(name));
            return true;
        }
        let table = helper.table;
        let mut changes: Vec<(&[&str], Change)> = Vec::new();
        let kind = ["providers", table, "kind"];
        let cli = ["providers", table, "cli"];
        changes.push((&kind, Change::Text(helper.kind.into())));
        if let Some(id) = helper.cli {
            changes.push((&cli, Change::Text(id.into())));
        }
        changes.push((&["provider"], Change::Text(table.into())));
        self.save(&changes, true);
        true
    }

    /// The second model: the one for what has to be quick.
    fn quick_model(&mut self, ui: &mut Ui, config: &Config) {
        let theme = self.theme.clone();
        widgets::section(ui, &theme, "Quick model");
        let quick = config.quick_provider.as_deref();
        // None: nothing picked. Some(None): the same model as above.
        let mut picked: Option<Option<String>> = None;
        widgets::group(ui, &theme, |g| {
            let same = quick.is_none();
            let tag = same.then_some(("In use", theme.accent));
            let note = "Captions, what to say in a meeting and the notes are worded by the model above. Fine when that one answers fast.";
            if g.choice(same, true, "The same model", note, tag).clicked() && !same {
                picked = Some(None);
            }
            for (name, provider) in &config.providers {
                if *name == config.provider {
                    continue;
                }
                let active = quick == Some(name.as_str());
                let tag = active.then_some(("In use", theme.accent));
                if g.choice(active, true, name, &describe(provider), tag)
                    .clicked()
                    && !active
                {
                    picked = Some(Some(name.clone()));
                }
            }
            if let Some(name) = quick.filter(|name| *name != config.provider) {
                let (model, optional) = match config.providers.get(name) {
                    Some(ProviderConfig::Anthropic { model, .. })
                    | Some(ProviderConfig::Openai { model, .. }) => (model.clone(), false),
                    Some(
                        ProviderConfig::ClaudeCode { model, .. }
                        | ProviderConfig::Harness { model, .. },
                    ) => (model.clone().unwrap_or_default(), true),
                    _ => (String::new(), true),
                };
                g.row(
                    "Its model",
                    "The quick model's ID. A small, fast one words a reply in about a second.",
                    |ui| {
                        if !widgets::field(ui, &mut self.form.quick_model, "", 230.0).lost_focus() {
                            return;
                        }
                        let wanted = self.form.quick_model.trim().to_string();
                        if wanted == model {
                            return;
                        }
                        let path = ["providers", name, "model"];
                        if !wanted.is_empty() {
                            self.set(&path, Change::Text(wanted));
                        } else if optional {
                            self.set(&path, Change::Remove);
                        } else {
                            self.form.quick_model = model.clone();
                        }
                    },
                );
            }
        });
        match picked {
            Some(Some(name)) => self.set(&["quick_provider"], Change::Text(name)),
            Some(None) => self.set(&["quick_provider"], Change::Remove),
            None => {}
        }

        // The quickest way to a second model: the small Claude, reached
        // the same way as the one in use.
        let kind = match config.active_provider() {
            ProviderConfig::Anthropic { .. } => Some("anthropic"),
            ProviderConfig::ClaudeCode { .. } => Some("claude-code"),
            _ => None,
        };
        if let Some(kind) = kind
            && !config.providers.contains_key(QUICK_NAME)
        {
            ui.add_space(8.0);
            widgets::group(ui, &theme, |g| {
                g.row(
                    "Add a fast one",
                    &format!(
                        "Adds a provider called {QUICK_NAME}: {QUICK_MODEL}, reached the way {} is, and uses it for what has to be quick.",
                        config.provider
                    ),
                    |ui| {
                        if widgets::button(ui, &theme, Kind::Primary, "Add and use").clicked() {
                            self.save(
                                &[
                                    (
                                        &["providers", QUICK_NAME, "kind"],
                                        Change::Text(kind.into()),
                                    ),
                                    (
                                        &["providers", QUICK_NAME, "model"],
                                        Change::Text(QUICK_MODEL.into()),
                                    ),
                                    (&["quick_provider"], Change::Text(QUICK_NAME.into())),
                                ],
                                true,
                            );
                        }
                    },
                );
            });
        }
    }

    fn model_row(&mut self, g: &mut Group<'_>, provider: &str, current: &str, optional: bool) {
        let note = if optional {
            "The model's ID. Empty: the tool chooses."
        } else {
            "The model's ID, as the provider writes it."
        };
        g.row("Model", note, |ui| {
            if !widgets::field(ui, &mut self.form.model, "", 230.0).lost_focus() {
                return;
            }
            let wanted = self.form.model.trim().to_string();
            if wanted == current {
                return;
            }
            let path = ["providers", provider, "model"];
            if !wanted.is_empty() {
                self.set(&path, Change::Text(wanted));
            } else if optional {
                self.set(&path, Change::Remove);
            } else {
                self.form.model = current.to_string();
            }
        });
    }

    fn effort_row(&mut self, g: &mut Group<'_>, provider: &str, current: Option<&str>) {
        g.row(
            "Effort",
            "How long the model thinks before it acts. Lower answers sooner.",
            |ui| {
                let current = current.unwrap_or_default();
                let shown = EFFORTS
                    .iter()
                    .find(|(key, _)| *key == current)
                    .map_or(current, |(_, label)| *label);
                let mut picked = None;
                egui::ComboBox::from_id_salt("effort")
                    .selected_text(shown)
                    .width(220.0)
                    .show_ui(ui, |ui| {
                        for (key, label) in EFFORTS {
                            if ui.selectable_label(*key == current, *label).clicked() {
                                picked = Some(*key);
                            }
                        }
                    });
                if let Some(key) = picked
                    && key != current
                {
                    let change = if key.is_empty() {
                        Change::Remove
                    } else {
                        Change::Text(key.into())
                    };
                    self.set(&["providers", provider, "effort"], change);
                }
            },
        );
    }

    fn safety(&mut self, ui: &mut Ui, config: &Config) {
        let theme = self.theme.clone();
        widgets::page(ui, &theme, "Safety", "What Gesit may do without asking.");
        ui.add_space(14.0);
        let asks = config.agent.autonomy == Autonomy::Ask;
        widgets::group(ui, &theme, |g| {
            g.row("Ask before risky actions", WORDS.asks, |ui| {
                let mut on = asks;
                if widgets::toggle(ui, &theme, &mut on, "Ask before risky actions").changed() {
                    let autonomy = if on { "ask" } else { "auto" };
                    self.set(&["agent", "autonomy"], Change::Text(autonomy.into()));
                }
            });
            g.row(
                "Wait for an answer",
                "After this long without one, the action is left undone.",
                |ui| {
                    ui.add_enabled_ui(asks, |ui| {
                        let current = config.agent.confirm_timeout_s;
                        let shown = WAITS
                            .iter()
                            .find(|(seconds, _)| *seconds == current)
                            .map_or_else(
                                || format!("{current} seconds"),
                                |(_, label)| (*label).to_string(),
                            );
                        let mut picked = None;
                        egui::ComboBox::from_id_salt("wait")
                            .selected_text(shown)
                            .width(220.0)
                            .show_ui(ui, |ui| {
                                for (seconds, label) in WAITS {
                                    if ui.selectable_label(*seconds == current, *label).clicked() {
                                        picked = Some(*seconds);
                                    }
                                }
                            });
                        if let Some(seconds) = picked
                            && seconds != current
                        {
                            self.set(
                                &["agent", "confirm_timeout_s"],
                                Change::Number(seconds as f64),
                            );
                        }
                    });
                },
            );
            g.row(
                "See and control the screen",
                "Off: Gesit answers only from what you say, files and the camera.",
                |ui| {
                    let mut on = config.screen.enabled;
                    if widgets::toggle(ui, &theme, &mut on, "See and control the screen").changed()
                    {
                        self.set(&["screen", "enabled"], Change::Flag(on));
                    }
                },
            );
            g.row(
                "Keep a detailed log",
                "For finding out why a request went wrong. The log then records what you say and what the model writes, so leave it off otherwise.",
                |ui| {
                    let mut on = config.debug;
                    if widgets::toggle(ui, &theme, &mut on, "Keep a detailed log").changed() {
                        let change = if on { Change::Flag(true) } else { Change::Remove };
                        self.set(&["debug"], change);
                    }
                },
            );
        });
        ui.add_space(16.0);
        widgets::callout(
            ui,
            &theme,
            Tone::Info,
            "Always",
            "Gesit stops listening and acting while the screen is locked, and it never types passwords.",
        );
    }

    fn about(&mut self, ui: &mut Ui, shared: &Shared) {
        let theme = self.theme.clone();
        widgets::page(
            ui,
            &theme,
            "About",
            "An open desktop agent: say what you want, it sees the screen and does it.",
        );
        ui.add_space(14.0);
        let mut open = None;
        widgets::group(ui, &theme, |g| {
            let settings = config::config_path();
            g.row("Settings file", &settings.display().to_string(), |ui| {
                if widgets::button(ui, &theme, Kind::Plain, "Open").clicked() {
                    open = Some(settings.clone());
                }
            });
            let log = config::state_dir().join("daemon.log");
            g.row("Log", &log.display().to_string(), |ui| {
                if widgets::button(ui, &theme, Kind::Plain, "Open").clicked() {
                    open = Some(log.clone());
                }
            });
        });
        if let Some(path) = open
            && let Err(e) = open_path(&path)
        {
            self.notice = Some(sentence(&format!("{e:#}")));
        }

        widgets::section(ui, &theme, "What Gesit needs on this computer");
        if !self.asked_checks {
            self.asked_checks = true;
            self.send(Job::Checks);
        }
        widgets::group(ui, &theme, |g| match &shared.checks {
            None => g.fact("Checking what is installed", "", |_| {}),
            Some(checks) => {
                for check in checks {
                    let note = if check.ok {
                        String::new()
                    } else {
                        sentence(&check.hint)
                    };
                    g.fact(&capital(&check.what), &note, |ui| {
                        let (color, word) = match (check.ok, check.required) {
                            (true, _) => (theme.accent, "Ready"),
                            (false, true) => (theme.fail, "Missing"),
                            (false, false) => (theme.quiet, "Not set up"),
                        };
                        widgets::remark(ui, color, word);
                    });
                }
            }
        });

        ui.add_space(16.0);
        widgets::group(ui, &theme, |g| {
            g.row("Quit Gesit", WORDS.quit, |ui| {
                ui.add_enabled_ui(shared.state.is_some(), |ui| {
                    if widgets::button(ui, &theme, Kind::Plain, "Quit").clicked() {
                        let _ = tell(&Request::Quit);
                        self.wants_close = true;
                    }
                });
            });
        });
    }
}

/// A download under way, for a row's control column.
fn fetch_progress(ui: &mut Ui, theme: &Theme, fetching: &Fetching) {
    let fraction = if fetching.total > 0 {
        (fetching.done as f32 / fetching.total as f32).min(1.0)
    } else {
        0.0
    };
    widgets::remark(ui, theme.quiet, &format!("{:.0}%", fraction * 100.0));
    widgets::progress(ui, theme, fraction, 130.0);
}

impl eframe::App for Window {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        // The window draws its own rounded shape on nothing.
        [0.0; 4]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.absorb(ctx);
        let shared = self.shared.lock().unwrap().clone();
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| self.draw(ui, &shared));
        self.picture(ctx, &shared);

        let replaced = self.replaced.load(Ordering::Relaxed);
        let keys = ctx.input(|input| {
            input.modifiers.command && (input.key_pressed(Key::W) || input.key_pressed(Key::Q))
        });
        if replaced || keys || self.wants_close {
            self.leave(replaced);
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        if ctx.input(|input| input.viewport().close_requested()) {
            self.leave(false);
        }
    }
}

/// Opens the settings window and returns when it is closed. `start_error`
/// is why Gesit itself could not be started, when it could not. With
/// `pictures`, the window writes a picture of each of its pages into that
/// directory and closes.
pub fn run(start_error: Option<String>, pictures: Option<PathBuf>) -> Result<()> {
    // A picture run leaves the user's own settings window alone.
    let newer_window = if pictures.is_none() {
        pipe::claim_window()
    } else {
        None
    };
    let replaced = Arc::new(AtomicBool::new(false));
    // A picture shows a page whole, where the desktop lets a window be
    // that tall.
    let height = if pictures.is_some() {
        HEIGHT * 2.0
    } else {
        HEIGHT
    };
    let viewport = egui::ViewportBuilder::default()
        .with_title("Gesit")
        .with_app_id("gesit")
        .with_inner_size([WIDTH, height])
        .with_min_inner_size([WIDTH, height])
        .with_resizable(false)
        .with_decorations(false)
        .with_transparent(true);
    let options = eframe::NativeOptions {
        viewport,
        centered: true,
        ..Default::default()
    };
    let flag = replaced.clone();
    eframe::run_native(
        "gesit",
        options,
        Box::new(move |cc| {
            let mut window = Window::new(cc, newer_window, flag);
            window.pictures = pictures.map(|dir| Pictures {
                dir,
                page: 0,
                frames: 0,
                asked: false,
            });
            if let Some(error) = start_error {
                window.shared.lock().unwrap().start_error = error;
            }
            Ok(Box::new(window))
        }),
    )
    .map_err(|e| anyhow!("could not open the settings window: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_graphics_card_switch_is_live_where_the_engine_can_use_it() {
        assert!(gpu_note(Engine::Qwen).0 && gpu_note(Engine::Parakeet).0);
        assert!(gpu_note(Engine::Parakeet).1.contains(GPU_WAY));
        assert!(!gpu_note(Engine::Endpoint).0);
        assert_eq!(gpu_note(Engine::Whisper).0, stt::WHISPER_GPU.is_some());
    }

    #[test]
    fn the_language_list_reads_and_switches() {
        let codes = |list: &str| config::languages(list);
        assert_eq!(language_summary(&codes("")), "Any language");
        assert_eq!(language_summary(&codes("id")), "Indonesian");
        assert_eq!(language_summary(&codes("en,id")), "English, Indonesian");
        assert_eq!(language_summary(&codes("en,id,jv")), "English and 2 more");
        // A code with no name here is shown as it is written.
        assert_eq!(language_summary(&codes("jv")), "jv");

        assert_eq!(toggle_language(&codes(""), "en"), "en");
        assert_eq!(toggle_language(&codes("en"), "id"), "en,id");
        assert_eq!(toggle_language(&codes("en,id"), "en"), "id");
        assert_eq!(toggle_language(&codes("id"), "id"), "");
        for (code, _) in LANGUAGES {
            assert!(!code.is_empty());
            assert_eq!(config::languages(code), [*code]);
        }
    }

    fn running(activity: &str) -> Shared {
        Shared {
            state: Some(State {
                activity: activity.into(),
                wants_listening: true,
                ..State::default()
            }),
            ..Shared::default()
        }
    }

    #[test]
    fn the_header_says_what_gesit_is_doing() {
        assert_eq!(headline(&running("listening")).title, "Listening");
        assert_eq!(headline(&running("working")).title, "Working");
        assert_eq!(headline(&running("locked")).title, "Paused");
        assert_eq!(headline(&running("idle")).title, "Getting ready");

        let mut asking = running("asking");
        asking.state.as_mut().unwrap().question = "Delete 3 files".into();
        let head = headline(&asking);
        assert_eq!(
            (head.mood, head.detail.as_str()),
            (Mood::Warm, "Delete 3 files")
        );
    }

    #[test]
    fn the_header_explains_why_gesit_is_not_listening() {
        let mut off = running("idle");
        off.state.as_mut().unwrap().wants_listening = false;
        assert_eq!(headline(&off).title, "Not listening");

        let mut broken = running("idle");
        broken.state.as_mut().unwrap().trouble = "no microphone was found".into();
        let head = headline(&broken);
        assert_eq!(head.mood, Mood::Fail);
        assert_eq!(head.detail, "no microphone was found");
    }

    #[test]
    fn a_gesit_that_is_not_running_says_so_and_why() {
        assert_eq!(headline(&Shared::default()).title, "Gesit is not running");
        let starting = Shared {
            starting: true,
            ..Shared::default()
        };
        assert_eq!(headline(&starting).title, "Starting");
        let failed = Shared {
            start_error: "no config".into(),
            ..Shared::default()
        };
        let head = headline(&failed);
        assert_eq!((head.mood, head.detail.as_str()), (Mood::Fail, "no config"));
    }

    #[test]
    fn a_picture_of_the_window_is_flattened_onto_grey() {
        let image = egui::ColorImage::new(
            [2, 1],
            vec![Color32::TRANSPARENT, Color32::from_rgb(10, 20, 30)],
        );
        let frame = flatten(&image);
        assert_eq!((frame.width, frame.height), (2, 1));
        assert_eq!(frame.rgb, [128, 128, 128, 10, 20, 30]);
    }

    #[test]
    fn sizes_read_the_way_people_say_them() {
        assert_eq!(size_label(32_152_673), "32 MB");
        assert_eq!(size_label(574_041_195), "574 MB");
        assert_eq!(size_label(1_043_142_080), "1.0 GB");
        assert_eq!(size_label(10), "1 MB");
    }

    #[test]
    fn terminal_hints_become_sentences() {
        assert_eq!(sentence("install pipewire-bin"), "Install pipewire-bin.");
        assert_eq!(sentence(" Already one. "), "Already one.");
        assert_eq!(sentence(""), "");
        assert_eq!(capital("voice: speech model"), "Voice: speech model");
    }

    #[test]
    fn the_form_starts_from_the_config() {
        let config = Config::parse(
            r#"
            provider = "code"
            [providers.code]
            kind = "claude-code"
            [voice]
            wake_word = "computer"
            stt_base_url = "http://127.0.0.1:9000/v1"
            "#,
        )
        .unwrap();
        let form = Form::of(&config);
        assert_eq!(form.model, "");
        assert_eq!(form.wake_word, "computer");
        assert_eq!(form.endpoint, "http://127.0.0.1:9000/v1");
        assert_eq!(form.endpoint_model, "whisper-1");
        assert_eq!(form.threshold, 0.015);
    }

    #[test]
    fn every_provider_kind_has_a_line_about_it() {
        let config = Config::parse(config::EXAMPLE).unwrap();
        for provider in config.providers.values() {
            assert!(describe(provider).ends_with('.'));
        }
        let command = ProviderConfig::Command {
            command: vec!["codex".into(), "exec".into()],
        };
        assert!(describe(&command).starts_with("Runs codex "));
    }

    #[test]
    fn every_engine_the_config_knows_is_offered() {
        for engine in [
            Engine::Whisper,
            Engine::Qwen,
            Engine::Parakeet,
            Engine::Endpoint,
        ] {
            assert!(ENGINES.iter().any(|(offered, ..)| *offered == engine));
        }
        assert!(LANGUAGES.iter().any(|(code, _)| *code == "id"));
    }
}

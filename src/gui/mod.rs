//! The settings window: what opens when Gesit is started from the
//! application menu. It is its own process and talks to the Gesit in the
//! tray over the socket the command line uses, so closing it leaves Gesit
//! running, and a Gesit that is not running can still be set up.

mod orb;
pub mod panel;
mod share;
mod theme;
mod widgets;
mod window;

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow};
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontFamily, FontId, Id, Key, Layout, Rect, RichText, Sense,
    Stroke, StrokeKind, TextureOptions, Ui, UiBuilder, ViewportCommand, pos2, vec2,
};

use crate::config::{
    self, Autonomy, Config, Edge, Engine, Pace, ProviderConfig, QwenSize, Replies, RouterKind,
    Theme as BarTheme,
};
use crate::connect::{self, Browser, Link};
use crate::edit::{self, Change};
use crate::embed::{self, Embedder};
use crate::hardware::{self, Machine};
use crate::ipc::{ListenMode, Reply, Request, State};
use crate::memory::device::Device;
use crate::memory::{Keep, Memory, Store};
use crate::overlay::{Badge, Mood};
use crate::providers::{catalog, harness};
use crate::route::Decider;
use crate::stt::{self, Download};
use crate::wishes::{Control, Mode};
use crate::{large, pipe, route, setup, system_stt, update};
use theme::Theme;
use widgets::{Entry, Group, Kind, Tone};

const WIDTH: f32 = 920.0;
const HEIGHT: f32 = 640.0;
/// The mark in the sidebar is the on-screen bar at this size.
const MARK_SCALE: f32 = 0.42;
/// The sidebar's width.
const RAIL: f32 = 208.0;
/// The strip at the top of the page that moves the window.
const GRIP: f32 = 48.0;
/// The room left and right of a page.
const MARGIN: f32 = 48.0;
/// How often the window asks Gesit what it is doing.
const POLL: Duration = Duration::from_millis(500);
/// How often the Connect page asks which browsers are connected.
const COMPANIONS: Duration = Duration::from_secs(2);
/// Gesit starts over this long after the last change, so that several
/// changes in a row cost one restart.
const SETTLE: Duration = Duration::from_millis(450);

/// The speech engines, the one Gesit starts with first. The system's own is
/// shown only where there is one, the larger models only where they fit
/// ([`engines`]).
const ENGINES: [(Engine, &str, &str); 6] = [
    (
        Engine::Parakeet,
        "Parakeet",
        "The one Gesit starts with. Runs on this computer. English only, with punctuation and capitals. About 450 MB to download.",
    ),
    (
        Engine::Qwen,
        "Qwen3-ASR",
        "Runs on this computer. English, and 29 other languages that may work, Indonesian among them. Two sizes, 1 GB and 2.5 GB to download.",
    ),
    (
        Engine::FunAsr,
        "Fun-ASR",
        "Runs on this computer. English, and 30 other languages that may work, Indonesian among them. About 1.3 GB to download.",
    ),
    (
        Engine::System,
        "Built into the system",
        if cfg!(target_os = "macos") {
            "The speech recognition of macOS, in the first language you name below. Nothing to download. For a language it cannot do on this computer, your voice goes to Apple. Not yet tried on a real Mac."
        } else {
            "The speech recognition of Windows, in the first language you name below, where Windows has it installed. Nothing to download. Not yet tried on a real computer."
        },
    ),
    (
        Engine::Endpoint,
        "A speech server",
        "Any OpenAI-compatible transcription service, on your network or online. Your voice leaves this computer.",
    ),
    (
        Engine::Large,
        "Larger models",
        "Offered because this computer's graphics can hold them. Run on this computer, on the graphics card. Not tried by Gesit yet: what each needs is worked out from its files.",
    ),
];

/// What can decide before the user's own AI is asked.
const DECIDERS: [(RouterKind, &str, &str); 3] = [
    (
        RouterKind::Off,
        "None",
        "Your own AI is asked about everything you say.",
    ),
    (
        RouterKind::Local,
        "d1-omni, on this computer",
        "Experimental and free. A small model reads the words you said and starts a command it is sure of. Everything else goes to your own AI. It misses many commands, and Indonesian is not one of its languages.",
    ),
    (
        RouterKind::Embed,
        "By sound, on this computer",
        "Experimental and free. Compares the sound of what you said with the commands at hand and starts one when it is close enough, without waiting for the words. Everything else goes to your own AI.",
    ),
];

/// The engines this computer can be offered: the system's own where there is
/// one, the larger models where one fits. Elsewhere they are not shown.
fn engines(
    machine: &Machine,
) -> impl Iterator<Item = &'static (Engine, &'static str, &'static str)> {
    let larger = !large::fitting(machine).is_empty();
    ENGINES.iter().filter(move |(engine, ..)| match engine {
        Engine::System => system_stt::OFFERED,
        Engine::Large => larger,
        _ => true,
    })
}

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
        asks: "Gesit stops and asks before it deletes, sends, buys or changes something that is hard to undo. Answer here, from the tray, or by saying yes or no. What an AI app does through Gesit is always asked about.",
        quit: "It stops listening and leaves the tray. Open it again from the application menu.",
    }
} else {
    Words {
        at_login: "Gesit waits in the background, ready when you are.",
        listen_later: "Off: Gesit waits until you turn listening on, here.",
        keep_running: "Gesit keeps running in the background. Off: closing this window quits Gesit.",
        asks: "Gesit stops and asks before it deletes, sends, buys or changes something that is hard to undo. Answer here, in the dialog it shows, or by saying yes or no. What an AI app does through Gesit is always asked about.",
        quit: "It stops listening and ends. Open it again like any other application.",
    }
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
    Home,
    General,
    Voice,
    Hearing,
    Memory,
    Model,
    Connect,
    Safety,
    About,
}

impl Page {
    const ALL: [Page; 9] = [
        Page::Home,
        Page::General,
        Page::Voice,
        Page::Hearing,
        Page::Memory,
        Page::Model,
        Page::Connect,
        Page::Safety,
        Page::About,
    ];

    /// The sidebar: its groups, each with its name, and the pages in it.
    const GROUPS: [(&'static str, &'static [Page]); 4] = [
        ("Now", &[Page::Home]),
        (
            "Gesit",
            &[Page::General, Page::Voice, Page::Hearing, Page::Memory],
        ),
        ("AI", &[Page::Model, Page::Connect]),
        ("", &[Page::Safety, Page::About]),
    ];

    fn name(self) -> &'static str {
        match self {
            Page::Home => "Home",
            Page::General => "General",
            Page::Voice => "Voice",
            Page::Hearing => "Assist",
            Page::Memory => "Memory",
            Page::Model => "Model",
            Page::Connect => "Connect",
            Page::Safety => "Safety",
            Page::About => "About",
        }
    }
}

/// Why the browser rows have steps at all.
const WHY_STEPS: &str = "Browsers install an extension by themselves only from their store, so the companion is loaded by hand once, in three steps.";

/// What a press on the Connect page asks for.
#[derive(Debug, Clone, PartialEq)]
enum Act {
    Connect(Browser),
    /// Show or hide a browser's steps.
    Steps(Browser, bool),
    Copy(String),
    Open(Browser),
    Show(PathBuf),
}

/// What can be downloaded from this window.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Item {
    Speech(Download),
    /// A decision model for this computer.
    Decider(Decider),
    /// An embedder that compares sounds, and what runs it.
    Embedder(Embedder),
}

impl Item {
    fn missing_bytes(self, gpu: bool) -> u64 {
        match self {
            Item::Speech(engine) => engine.missing_bytes(gpu),
            Item::Decider(decider) => route::missing_bytes(decider, gpu),
            Item::Embedder(embedder) => embed::missing_bytes(embedder, gpu),
        }
    }
}

/// Something being downloaded: with its server's build for the graphics
/// card, or the ordinary one.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Fetch {
    what: Item,
    gpu: bool,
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
    /// The AI apps and their versions. None until they were looked at.
    apps: Option<Arc<Vec<catalog::Seen>>>,
    /// The models of each provider that was asked, by [`catalog::source`].
    models: BTreeMap<String, Listing>,
    /// What the last look for updates found, and whether one is under way.
    news: Option<Arc<update::News>>,
    looking: bool,
    /// The browsers on this computer. None until they were looked for.
    browsers: Option<Arc<Vec<connect::Here>>>,
    /// The browsers the running Gesit has, by the names they gave.
    connected: Vec<String>,
    /// A page that shows them is open: they are asked for every two seconds.
    watch: bool,
    /// Whether Gesit is registered in each AI app that has a command for
    /// it, by its key. None until they were asked.
    registered: Option<Arc<BTreeMap<&'static str, connect::Registered>>>,
    /// The app Gesit is being registered in.
    registering: Option<&'static str>,
    /// Why registering failed.
    register_error: Option<String>,
}

enum Job {
    Tell(Request),
    Start,
    Fetch(Fetch),
    Checks,
    /// Look which AI apps are here and which versions they have.
    Apps,
    /// Ask a provider for its models, kept under the key.
    Models(String, ProviderConfig),
    /// Look for newer versions. Sent only when the user presses for it.
    Updates,
    /// Look which browsers are here and which were set up.
    Browsers,
    /// Ask the AI apps whether Gesit is registered in them.
    Registered,
    /// Register Gesit in this AI app, with its own command.
    Register(&'static str),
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

/// What a background thread runs its requests on.
fn runtime() -> Result<tokio::runtime::Runtime> {
    Ok(tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?)
}

/// Asks the AI apps that have a command for it, or the one named, whether
/// Gesit is registered in them, all at once.
fn ask_registered(only: Option<&str>) -> Result<BTreeMap<&'static str, connect::Registered>> {
    let apps: Vec<connect::App> = connect::known_apps()
        .into_iter()
        .filter(|app| app.register.is_some() && only.is_none_or(|key| key == app.key))
        .collect();
    runtime()?.block_on(async {
        let mut asking = tokio::task::JoinSet::new();
        for app in apps {
            asking.spawn(async move { (app.key, connect::registered(&app).await) });
        }
        let mut found = BTreeMap::new();
        while let Some(Ok((key, registered))) = asking.join_next().await {
            found.insert(key, registered);
        }
        Ok(found)
    })
}

/// Registers Gesit in one AI app, with the app's own command.
fn register_in(key: &str) -> Result<()> {
    let app = connect::known_apps()
        .into_iter()
        .find(|app| app.key == key)
        .ok_or_else(|| anyhow!("Gesit does not know {key}"))?;
    runtime()?.block_on(connect::register(&app))
}

/// Looks at the AI apps on this computer.
fn look_at_apps() -> Result<Vec<catalog::Seen>> {
    let config = Config::load().ok();
    Ok(runtime()?.block_on(catalog::seen(config.as_ref())))
}

/// Asks a provider for its models.
fn ask_models(provider: &ProviderConfig) -> Result<Vec<catalog::Model>> {
    let http = crate::providers::http_client()?;
    runtime()?.block_on(catalog::models(provider, &http))
}

/// Looks for newer versions of Gesit and the AI apps.
fn look_for_updates() -> Result<update::News> {
    let http = crate::providers::http_client()?;
    let config = Config::load().ok();
    Ok(runtime()?.block_on(update::look(&http, config.as_ref())))
}

/// Downloads one thing, reporting how far it is.
fn fetch(wanted: Fetch, shared: &Mutex<Shared>, ctx: &egui::Context) -> Result<()> {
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
    runtime()?.block_on(async {
        match wanted.what {
            Item::Speech(engine) => engine.install(&http, wanted.gpu, &mut report).await,
            Item::Decider(decider) => route::install(&http, decider, wanted.gpu, &mut report).await,
            Item::Embedder(embedder) => {
                embed::install(&http, embedder, wanted.gpu, &mut report).await
            }
        }
    })
}

/// The background thread: carries requests to Gesit and keeps asking what
/// it is doing, so the window never waits on the socket.
fn work(shared: Arc<Mutex<Shared>>, jobs: Receiver<Job>, ctx: egui::Context) {
    // When the browsers were last asked for.
    let mut asked = None;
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
                    let outcome = fetch(what, &shared, &ctx).map_err(|e| format!("{e:#}"));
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
            Ok(Job::Apps) => {
                let (shared, ctx) = (shared.clone(), ctx.clone());
                std::thread::spawn(move || {
                    let apps = look_at_apps().unwrap_or_default();
                    shared.lock().unwrap().apps = Some(Arc::new(apps));
                    ctx.request_repaint();
                });
            }
            Ok(Job::Models(key, provider)) => {
                let (shared, ctx) = (shared.clone(), ctx.clone());
                std::thread::spawn(move || {
                    let listing = match ask_models(&provider) {
                        Ok(models) => Listing::Ready(Arc::new(models)),
                        Err(e) => Listing::Failed(format!("{e:#}")),
                    };
                    shared.lock().unwrap().models.insert(key, listing);
                    ctx.request_repaint();
                });
            }
            Ok(Job::Updates) => {
                let (shared, ctx) = (shared.clone(), ctx.clone());
                std::thread::spawn(move || {
                    let news = look_for_updates().unwrap_or_else(|e| update::News {
                        gesit: Err(format!("{e:#}")),
                        apps: Vec::new(),
                    });
                    let mut shared = shared.lock().unwrap();
                    shared.news = Some(Arc::new(news));
                    shared.looking = false;
                    drop(shared);
                    ctx.request_repaint();
                });
            }
            Ok(Job::Browsers) => {
                let (shared, ctx) = (shared.clone(), ctx.clone());
                std::thread::spawn(move || {
                    let found = connect::browsers_here();
                    shared.lock().unwrap().browsers = Some(Arc::new(found));
                    ctx.request_repaint();
                });
            }
            Ok(Job::Registered) => {
                let (shared, ctx) = (shared.clone(), ctx.clone());
                std::thread::spawn(move || {
                    let found = ask_registered(None).unwrap_or_default();
                    shared.lock().unwrap().registered = Some(Arc::new(found));
                    ctx.request_repaint();
                });
            }
            Ok(Job::Register(key)) => {
                let (shared, ctx) = (shared.clone(), ctx.clone());
                std::thread::spawn(move || {
                    let done = register_in(key);
                    let found = ask_registered(Some(key)).unwrap_or_default();
                    let mut shared = shared.lock().unwrap();
                    let mut all = shared.registered.as_deref().cloned().unwrap_or_default();
                    all.extend(found);
                    shared.registered = Some(Arc::new(all));
                    shared.registering = None;
                    shared.register_error = done.err().map(|e| format!("{e:#}"));
                    drop(shared);
                    ctx.request_repaint();
                });
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        let state = read_state();
        let watch = shared.lock().unwrap().watch;
        let due = asked.is_none_or(|at: Instant| at.elapsed() >= COMPANIONS);
        let connected = if watch && state.is_some() && due {
            asked = Some(Instant::now());
            match tell(&Request::Companions) {
                Ok(Reply::Done(names)) => Some(names.lines().map(str::to_string).collect()),
                _ => Some(Vec::new()),
            }
        } else if watch && state.is_none() {
            Some(Vec::new())
        } else {
            None
        };
        let mut shared = shared.lock().unwrap();
        if shared.state != state {
            shared.state = state;
            ctx.request_repaint();
        }
        if let Some(names) = connected
            && shared.connected != names
        {
            shared.connected = names;
            ctx.request_repaint();
        }
    }
}

/// What the header says about Gesit right now.
#[derive(Debug, PartialEq)]
struct Headline {
    mood: Mood,
    /// A word or two, for the sidebar.
    title: &'static str,
    /// The same as a sentence, for the Home page.
    line: &'static str,
    detail: String,
}

fn headline(shared: &Shared) -> Headline {
    let say = |mood, title, detail: &str| Headline {
        mood,
        title,
        line: line_of(title),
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
    let fetching = state.fetching.filter(|(_, total)| *total > 0);
    match state.activity.as_str() {
        "listening" | "idle" if fetching.is_some() => {
            let (done, total) = fetching.unwrap_or_default();
            let text = format!(
                "{} of {}, once. Gesit listens when it is done.",
                size_label(done),
                size_label(total)
            );
            say(Mood::Off, "Getting its speech model", &text)
        }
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

/// What Home says in large type for each state the sidebar names.
fn line_of(title: &str) -> &'static str {
    match title {
        "Starting" => "Gesit is starting.",
        "Gesit is not running" => "Gesit is not running.",
        "Gesit could not start" => "Gesit could not start.",
        "Getting its speech model" => "Gesit is getting its speech model.",
        "Paused" => "Paused while the screen is locked.",
        "Waiting for your answer" => "Gesit is waiting for your answer.",
        "Working" => "Gesit is working on it.",
        "Listening" => "Gesit is listening.",
        "Cannot listen" => "Gesit cannot listen.",
        "Getting ready" => "Gesit is getting ready to listen.",
        _ => "Gesit is not listening.",
    }
}

/// The orb for what Gesit is doing.
fn orb_of(shared: &Shared) -> orb::Orb {
    let Some(state) = &shared.state else {
        return if shared.start_error.is_empty() {
            orb::Orb::Off
        } else {
            orb::Orb::Failed
        };
    };
    match state.activity.as_str() {
        "working" => orb::Orb::Working,
        "asking" => orb::Orb::Asking,
        "listening" if state.fetching.is_none() => orb::Orb::Listening,
        "locked" => orb::Orb::Resting,
        _ if !state.trouble.is_empty() => orb::Orb::Failed,
        _ => orb::Orb::Resting,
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
        Engine::Parakeet => {
            "Parakeet understands English only, so this is not used. English is the language Gesit is made for."
        }
        Engine::Qwen => {
            "The languages you speak. Qwen3-ASR then chooses only among them, which keeps it from hearing another language or translating. English is the language Gesit is made for; others may work."
        }
        Engine::FunAsr => {
            "The languages you speak. Fun-ASR finds out by itself which one it hears; what it writes in letters none of them uses is left out. English is the language Gesit is made for; others may work."
        }
        Engine::System => {
            "The language you speak: the first one you choose is used, and with none the system's own. English is the language Gesit is made for; others may work."
        }
        Engine::Endpoint => {
            "The language you speak. It is sent to the speech server when exactly one is chosen."
        }
        Engine::Large => {
            "The languages you speak. Qwen3-Omni is told them; VibeVoice-ASR finds out by itself. English is the language Gesit is made for; others may work."
        }
    }
}

/// What an engine, or a size of one, costs and gives.
fn download_note(what: Download) -> String {
    let note = match what {
        Download::Parakeet => {
            "Runs beside Gesit and uses about 600 MB of memory. It hears English only; other languages come out wrong."
        }
        Download::Qwen(QwenSize::Small) => {
            "Runs beside Gesit and uses about 1.5 GB of memory. The quick one: made to be talked to."
        }
        Download::Qwen(QwenSize::Large) => {
            "The larger model: spells names better, takes about twice as long and about 3 GB of memory. For a computer with memory to spare."
        }
        Download::FunAsr => "Runs beside Gesit and uses about 1.6 GB of memory.",
        Download::Large(model) => {
            return format!(
                "{} {}. Needs about {} of the card's memory, worked out from its files, not measured.",
                large::note(model),
                capital(large::licence(model)),
                hardware::gb(large::need(model).bytes)
            );
        }
    };
    note.to_string()
}

/// What reaches the graphics card on this system.
const GPU_WAY: &str = if cfg!(target_os = "macos") {
    "Metal"
} else {
    "Vulkan"
};

/// Whether `engine` can use the graphics card when told to, and
/// what the switch for it says.
fn gpu_note(engine: Engine) -> (bool, String) {
    let gain = "How much quicker that is depends on the card: try it and compare.";
    match engine {
        Engine::Parakeet | Engine::Qwen | Engine::FunAsr => (
            true,
            format!("Runs the speech model on it, through {GPU_WAY}. {gain}"),
        ),
        Engine::Large => (
            true,
            format!(
                "Runs the speech model on it, through {GPU_WAY}. The larger models are offered for the graphics card; on the processor they have not been tried."
            ),
        ),
        Engine::System => (
            false,
            "The system decides for itself where its speech recognition runs.".into(),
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

/// What asking a provider for its models came to.
#[derive(Debug, Clone, PartialEq)]
enum Listing {
    Asking,
    Ready(Arc<Vec<catalog::Model>>),
    Failed(String),
}

/// Which model a row is about: the one that does everything, or the quick
/// one.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Slot {
    Main,
    Quick,
}

/// Whether a model's ID is being typed instead of chosen.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Typing {
    #[default]
    No,
    /// The field has just appeared and the keyboard has to go there.
    Begins,
    Yes,
}

/// A provider that is reached over the web, for adding one.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Api {
    Claude,
    OpenAi,
    Local,
}

/// Where a model on the user's own computer usually answers.
const LOCAL_URL: &str = "http://127.0.0.1:11434/v1";
const API_MODEL: &str = "claude-opus-5-5";

impl Api {
    const ALL: [Api; 3] = [Api::Claude, Api::OpenAi, Api::Local];

    /// The kind a provider is of. None for AI apps and commands.
    fn of(provider: &ProviderConfig) -> Option<Self> {
        match provider {
            ProviderConfig::Anthropic { .. } => Some(Api::Claude),
            ProviderConfig::Openai { base_url, .. } => {
                Some(if crate::providers::is_near(base_url) {
                    Api::Local
                } else {
                    Api::OpenAi
                })
            }
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Api::Claude => "Claude API",
            Api::OpenAi => "OpenAI-compatible service",
            Api::Local => "Local model",
        }
    }

    /// What is said about one that is not in the settings yet.
    fn adds(self) -> &'static str {
        match self {
            Api::Claude => "Adds it. It needs a key of your own.",
            Api::OpenAi => "Adds it. It needs an address, a key and a model.",
            Api::Local => "Adds a server on this computer, such as Ollama.",
        }
    }

    /// Its table in the settings file: the name, and what stands in it.
    fn table(self) -> (&'static str, Vec<(&'static str, &'static str)>) {
        match self {
            Api::Claude => ("claude", vec![("kind", "anthropic"), ("model", API_MODEL)]),
            Api::OpenAi => (
                "openai",
                vec![
                    ("kind", "openai"),
                    ("base_url", "https://api.openai.com/v1"),
                    ("api_key_env", "OPENAI_API_KEY"),
                    ("model", ""),
                ],
            ),
            Api::Local => (
                "local",
                vec![("kind", "openai"), ("base_url", LOCAL_URL), ("model", "")],
            ),
        }
    }
}

/// What choosing an entry of the provider list does.
#[derive(Debug, Clone, PartialEq)]
enum Choice {
    /// A provider that is in the settings, by its name there.
    Table(String),
    /// An AI app that is here and not in the settings yet.
    App(catalog::App),
    Add(Api),
    /// Only there to be read.
    Nothing,
}

/// The name for a new provider that no other has yet.
fn free_name(config: &Config, wanted: &str) -> String {
    std::iter::once(wanted.to_string())
        .chain((2..).map(|number| format!("{wanted}-{number}")))
        .find(|name| !config.providers.contains_key(name))
        .unwrap_or_default()
}

/// The providers to choose from: the AI apps that are here, what else is in
/// the settings, what can be added, and last the apps that are not here.
fn provider_entries(config: &Config, seen: &[catalog::Seen]) -> Vec<(Choice, Entry)> {
    let mut entries = Vec::new();
    let in_use = |name: &str| name == config.provider;
    let mut listed: Vec<&str> = Vec::new();
    for seen in seen.iter().filter(|seen| seen.installed) {
        let title = match &seen.version {
            Some(version) => format!("{} {version}", seen.app.name),
            None => seen.app.name.to_string(),
        };
        let tables: Vec<&str> = config
            .providers
            .iter()
            .filter(|(_, provider)| seen.app.is(provider))
            .map(|(name, _)| name.as_str())
            .collect();
        if tables.is_empty() {
            entries.push((Choice::App(seen.app), Entry::new(title, "", false)));
            continue;
        }
        for name in &tables {
            // Told apart only when there is something to tell apart.
            let note = if tables.len() > 1 {
                format!("\u{201c}{name}\u{201d} in your settings")
            } else {
                String::new()
            };
            entries.push((
                Choice::Table((*name).to_string()),
                Entry::new(title.clone(), note, in_use(name)),
            ));
        }
        listed.extend(tables);
    }
    let away: Vec<&catalog::Seen> = seen.iter().filter(|seen| !seen.installed).collect();
    for (name, provider) in &config.providers {
        let missing = away.iter().any(|seen| seen.app.is(provider));
        if listed.contains(&name.as_str()) || missing {
            continue;
        }
        let (title, note) = match provider {
            ProviderConfig::Openai { base_url, .. } => {
                let label = Api::of(provider).map_or("", Api::label);
                (
                    label.to_string(),
                    format!("\u{201c}{name}\u{201d}, {base_url}"),
                )
            }
            ProviderConfig::Anthropic { .. } => (
                Api::Claude.label().to_string(),
                format!("\u{201c}{name}\u{201d} in your settings"),
            ),
            _ => (name.clone(), describe(provider)),
        };
        entries.push((
            Choice::Table(name.clone()),
            Entry::new(title, note, in_use(name)),
        ));
    }
    for api in Api::ALL {
        if !config.providers.values().any(|p| Api::of(p) == Some(api)) {
            entries.push((Choice::Add(api), Entry::new(api.label(), api.adds(), false)));
        }
    }
    for seen in away {
        let entry = Entry::off(
            seen.app.name,
            format!("Not installed \u{b7} {}", seen.app.get),
        );
        entries.push((Choice::Nothing, entry));
    }
    entries
}

/// What the closed provider list says.
fn provider_shown(config: &Config, entries: &[(Choice, Entry)]) -> String {
    let provider = config.active_provider();
    entries
        .iter()
        .find(|(_, entry)| entry.selected)
        .map(|(_, entry)| entry.text.clone())
        .or_else(|| {
            catalog::apps()
                .iter()
                .find(|app| app.is(provider))
                .map(|app| format!("{} (not installed)", app.name))
        })
        .unwrap_or_else(|| config.provider.clone())
}

/// What choosing an entry of a model list does.
#[derive(Debug, Clone, PartialEq)]
enum Pick {
    /// The app uses the model it is set to itself.
    Own,
    Id(String),
    /// Type it.
    Other,
    Nothing,
}

/// The models to choose from. `current` is the one in the settings, empty
/// for none; `optional`: the provider can do without one.
fn model_entries(listing: &Listing, current: &str, optional: bool) -> Vec<(Pick, Entry)> {
    let mut entries = Vec::new();
    if optional {
        let note = "What the app is set to by itself.";
        let entry = Entry::new("Its own choice", note, current.is_empty());
        entries.push((Pick::Own, entry));
    }
    let models: &[catalog::Model] = match listing {
        Listing::Ready(models) => models,
        _ => &[],
    };
    if !current.is_empty() && !models.iter().any(|model| model.id == current) {
        let entry = Entry::new(current, "In your settings.", true);
        entries.push((Pick::Id(current.to_string()), entry));
    }
    for model in models {
        let note = if model.name == model.id {
            ""
        } else {
            model.id.as_str()
        };
        let entry = Entry::new(model.name.as_str(), note, model.id == current);
        entries.push((Pick::Id(model.id.clone()), entry));
    }
    match listing {
        Listing::Asking => {
            entries.push((Pick::Nothing, Entry::off("Reading the list\u{2026}", "")));
        }
        Listing::Failed(_) => {
            entries.push((Pick::Nothing, Entry::off("The list could not be read", "")));
        }
        Listing::Ready(_) => {}
    }
    let other = Entry::new("Other\u{2026}", "Type the ID of any model.", false);
    entries.push((Pick::Other, other));
    entries
}

/// What stands under the name of a model row.
fn model_note(about: &str, listing: &Listing) -> String {
    match listing {
        Listing::Failed(e) => format!(
            "{about} The list could not be read: {} Choose Other to type an ID.",
            sentence(e)
        ),
        _ => about.to_string(),
    }
}

/// The levels of effort to choose from: those the model has, when its
/// provider says so, else all there are. Each with what stands in the
/// settings for it.
fn effort_entries(levels: &[String], current: &str) -> Vec<(String, Entry)> {
    let mut keys = vec![String::new()];
    if levels.is_empty() {
        keys = EFFORTS.iter().map(|(key, _)| (*key).to_string()).collect();
    } else {
        keys.extend(levels.iter().cloned());
    }
    if !keys.iter().any(|key| key == current) {
        keys.push(current.to_string());
    }
    keys.into_iter()
        .map(|key| {
            let label = EFFORTS
                .iter()
                .find(|(known, _)| *known == key)
                .map_or_else(|| capital(&key), |(_, label)| (*label).to_string());
            let entry = Entry::new(label, "", key == current);
            (key, entry)
        })
        .collect()
}

/// The model in a provider's settings, and whether it can do without one.
fn model_of(provider: &ProviderConfig) -> (&str, bool) {
    match provider {
        ProviderConfig::Anthropic { model, .. } | ProviderConfig::Openai { model, .. } => {
            (model, false)
        }
        ProviderConfig::ClaudeCode { model, .. } | ProviderConfig::Harness { model, .. } => {
            (model.as_deref().unwrap_or_default(), true)
        }
        ProviderConfig::Command { .. } => ("", true),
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
    /// Where it is and the name of its key, when it is a service.
    address: String,
    key: String,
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
        let model = model_of(config.active_provider()).0.to_string();
        let quick_model = config
            .quick_provider
            .as_ref()
            .and_then(|name| config.providers.get(name))
            .map(|provider| model_of(provider).0.to_string())
            .unwrap_or_default();
        let (address, key) = match config.active_provider() {
            ProviderConfig::Openai {
                base_url,
                api_key_env,
                ..
            } => (base_url.clone(), api_key_env.clone().unwrap_or_default()),
            _ => Default::default(),
        };
        Self {
            endpoint: voice.stt_base_url.clone().unwrap_or_default(),
            endpoint_model: voice.stt_model.clone(),
            endpoint_key: voice.stt_api_key_env.clone().unwrap_or_default(),
            wake_word: voice.wake_word.clone(),
            vocabulary: voice.vocabulary.clone(),
            model,
            address,
            key,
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

/// The same, and what the user is to know of a config that used Gesit Cloud,
/// which has ended. It is put in order on the way.
fn load_settled() -> (Result<Config, String>, Option<String>) {
    let config = load_config();
    let told = config.as_ref().ok().map(setup::settle_ended);
    match told {
        Some(Ok(Some(text))) => (load_config(), Some(text)),
        Some(Err(e)) => (config, Some(sentence(&format!("{e:#}")))),
        _ => (config, None),
    }
}

fn store() -> Store {
    Store::at(crate::memory::path())
}

fn open_path(path: &Path) -> Result<()> {
    crate::os::open(path).with_context(|| format!("could not open {}", path.display()))
}

/// Pictures of the window, one per page, written to a directory: how its
/// design is looked at without a screenshot tool.
struct Pictures {
    dir: PathBuf,
    /// The picture being taken, as an index into [`shots`].
    page: usize,
    /// Frames drawn since the page was shown; a few pass before the picture
    /// so that fonts and textures are in.
    frames: u32,
    asked: bool,
}

/// One picture: the page, the name of its file, the browser whose steps
/// are open, and what Gesit is made to seem to be doing.
struct Shot {
    page: Page,
    name: String,
    steps: Option<Browser>,
    activity: Option<&'static str>,
    /// The larger models shown: the Voice page with their panel open, the
    /// Model page with the decision model on this computer open.
    larger: bool,
}

/// What is pictured: every page, Home once more as if Gesit listened and
/// as if it asked, and the Connect page with a browser's steps open.
fn shots() -> Vec<Shot> {
    let shot = |page: Page, name: &str, steps, activity| Shot {
        page,
        name: name.to_string(),
        steps,
        activity,
        larger: false,
    };
    let mut shots: Vec<Shot> = Page::ALL
        .iter()
        .map(|page| shot(*page, &page.name().to_lowercase(), None, None))
        .collect();
    shots.push(shot(Page::Home, "home-listening", None, Some("listening")));
    shots.push(shot(Page::Home, "home-asking", None, Some("asking")));
    shots.push(shot(
        Page::Connect,
        "connect-open",
        Some(Browser::Chrome),
        None,
    ));
    for (page, name) in [(Page::Voice, "voice-larger"), (Page::Model, "model-larger")] {
        shots.push(Shot {
            larger: true,
            ..shot(page, name, None, None)
        });
    }
    shots
}

/// What a picture shows Gesit doing, made up.
fn pictured_state(activity: &str) -> State {
    State {
        activity: activity.into(),
        listening: true,
        wants_listening: true,
        question: "Delete the 3 files in Downloads/old-invoices".into(),
        ..State::default()
    }
}

/// Made-up browsers for the pictures: one waiting, one not connected, one
/// connected.
fn pictured_browsers() -> (Vec<connect::Here>, Vec<String>) {
    let folder = config::data_dir().join("companion");
    let here = |browser, set_up, flavour| connect::Here {
        browser,
        program: None,
        set_up,
        folder: folder.join(flavour),
    };
    let found = vec![
        here(Browser::Chrome, true, "chrome"),
        here(Browser::Edge, false, "chrome"),
        here(Browser::Firefox, true, "firefox"),
    ];
    (found, vec!["Firefox".to_string()])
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
    /// The apps were looked at since the Model page was opened.
    asked_apps: bool,
    /// A decision model was chosen that needs a download first.
    decider: Option<RouterKind>,
    /// For each [`Slot`].
    typing: [Typing; 2],
    /// What was copied last, to say so.
    copied: Option<String>,
    /// The browsers were looked for since the Connect page was opened.
    asked_browsers: bool,
    /// When the Connect page last asked which browsers are connected.
    /// The browser whose steps are shown.
    steps: Option<Browser>,
    /// For a picture: what Gesit seems to be doing.
    made_up: Option<State>,
    /// The desktop asks for no animation.
    calm: bool,
    started: Instant,
    /// When the page last changed, for its short way in.
    page_at: Instant,
    badge: Badge,
    badge_scale: f32,
    mark: Option<egui::TextureHandle>,
    mark_mood: Option<Mood>,
    pictures: Option<Pictures>,
    /// The microphones the system has, as they were when last looked for.
    microphones: Vec<crate::voice::Source>,
    /// What this computer can run: which larger models are offered.
    machine: Machine,
    /// For a picture: the decision model on this computer is scrolled to.
    show_larger: bool,
    /// What Gesit remembers, as the files say now: of the user, of this
    /// computer and of the applications.
    memory: Memory,
    device: Device,
    pages: Vec<crate::memory::Page>,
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

        let (config, notice) = load_settled();
        let form = config.as_ref().map(Form::of).unwrap_or_default();
        let engine = config
            .as_ref()
            .map_or(Engine::Parakeet, |config| config.voice.engine());
        Self {
            theme,
            page: Page::Home,
            config,
            form,
            engine,
            autostart: setup::autostart_on(),
            shared,
            jobs,
            replaced,
            wants_close: false,
            left: false,
            notice,
            reload_at: None,
            focused: false,
            asked_checks: false,
            asked_apps: false,
            decider: None,
            typing: [Typing::No; 2],
            copied: None,
            asked_browsers: false,
            steps: None,
            made_up: None,
            calm: crate::overlay::wants_calm(),
            started: Instant::now(),
            page_at: Instant::now(),
            badge: Badge::new(MARK_SCALE * cc.egui_ctx.pixels_per_point()),
            badge_scale: MARK_SCALE * cc.egui_ctx.pixels_per_point(),
            mark: None,
            mark_mood: None,
            pictures: None,
            microphones: crate::mic::sources(),
            machine: Machine::here().clone(),
            show_larger: false,
            memory: Memory::load(),
            device: store().device(),
            pages: store().pages(),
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
        let shots = shots();
        if let Some(image) = taken {
            let file = pictures.dir.join(format!(
                "settings-{}-{}.jpg",
                shots[pictures.page].name,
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
            match shots.get(pictures.page) {
                Some(next) => {
                    self.go(next.page);
                    self.steps = next.steps;
                    self.made_up = next.activity.map(pictured_state);
                    if next.larger {
                        self.engine = Engine::Large;
                        self.decider = Some(RouterKind::Local);
                    }
                    self.show_larger = next.larger;
                }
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
        // Two pages fill in from the background: wait for that, though not
        // for ever when a provider does not answer.
        const PATIENCE: u32 = 330;
        let ready = match self.page {
            Page::About => shared.checks.is_some(),
            Page::Model => {
                let asking = shared
                    .models
                    .values()
                    .any(|listing| *listing == Listing::Asking);
                (shared.apps.is_some() && !asking) || pictures.frames >= PATIENCE
            }
            _ => true,
        };
        pictures.frames += 1;
        // A page scrolled to its end moves for a moment first.
        let settled = pictures.frames >= if self.show_larger { 30 } else { 8 };
        if ready && settled && !pictures.asked {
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
        self.reread_memory();
        // What could not be read may work now: a key was added, or an app
        // signed in. And an app may have been installed meanwhile.
        let config = self.config.as_ref().ok();
        let mut shared = self.shared.lock().unwrap();
        shared
            .models
            .retain(|_, listing| !matches!(listing, Listing::Failed(_)));
        if let Some(apps) = &shared.apps
            && apps
                .iter()
                .any(|seen| seen.app.here(config) != seen.installed)
        {
            self.asked_apps = false;
        }
    }

    /// Changes what Gesit remembers. The next request reads the file, so
    /// nothing has to start again.
    fn remember(&mut self, change: impl FnOnce(&mut Memory)) {
        self.remembered_as(crate::memory::change(&crate::memory::path(), change));
    }

    /// Says when something could not be kept, and shows what is kept now.
    fn remembered_as<T>(&mut self, result: Result<T>) {
        self.notice = result.err().map(|e| {
            let why = sentence(&format!("{e:#}"));
            format!("That was not saved. {why}")
        });
        self.reread_memory();
    }

    fn reread_memory(&mut self) {
        self.memory = Memory::load();
        self.device = store().device();
        self.pages = store().pages();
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

    /// Puts an engine that is on this computer to use.
    fn put_to_use(&mut self, what: Download) {
        self.save(&what.choice(), true);
    }

    fn start_fetch(&mut self, what: Fetch) {
        let total = what.what.missing_bytes(what.gpu);
        self.shared.lock().unwrap().fetch = Some(Fetching {
            what,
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
            match outcome {
                // Saved again even when it is in use already: Gesit starts
                // over and picks up the build that was just downloaded.
                Ok(()) => match what.what {
                    Item::Speech(engine) => self.put_to_use(engine),
                    Item::Decider(_) => self.decide_with(RouterKind::Local),
                    Item::Embedder(_) => self.decide_with(RouterKind::Embed),
                },
                Err(e) => {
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

    /// Shows another page.
    fn go(&mut self, page: Page) {
        if self.page == page {
            return;
        }
        self.page = page;
        self.page_at = Instant::now();
        self.notice = None;
        // Opened again: the apps may be other versions by now.
        self.asked_apps = false;
        self.asked_browsers = self.pictures.is_some();
        self.typing = [Typing::No; 2];
    }

    /// The seconds the orb has lived, and whether it moves now. It moves
    /// only while Gesit listens, works or asks, the window is seen and the
    /// desktop does not ask for calm.
    fn orb_time(&self, ctx: &egui::Context, orb: orb::Orb) -> f32 {
        let moving = orb.moves() && !self.calm && self.focused && self.pictures.is_none();
        if moving {
            ctx.request_repaint_after(Duration::from_millis(33));
        }
        self.started.elapsed().as_secs_f32()
    }

    /// The sidebar's mark: the on-screen bar at rest, alive while Gesit
    /// listens, so the window and the bar are visibly the same thing.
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
        let rail = Rect::from_min_max(full.min, pos2(full.left() + RAIL, full.bottom()));
        let content = Rect::from_min_max(pos2(rail.right(), full.top()), full.max);

        let painter = ui.painter().clone();
        painter.rect_filled(full, CornerRadius::same(radius), theme.ground);
        painter.rect_filled(
            rail,
            CornerRadius {
                nw: radius,
                ne: 0,
                sw: radius,
                se: 0,
            },
            theme.rail,
        );
        let line = Stroke::new(1.0_f32, theme.hairline);
        painter.line_segment([rail.right_top(), rail.right_bottom()], line);
        painter.rect_stroke(full, CornerRadius::same(radius), line, StrokeKind::Inside);

        let watch = matches!(self.page, Page::Home | Page::Connect) && self.pictures.is_none();
        if shared.watch != watch {
            self.shared.lock().unwrap().watch = watch;
        }

        self.rail(ui, rail, shared);
        // The page starts under the top strip, so that nothing scrolled
        // under it takes the press that moves the window.
        let page = Rect::from_min_max(pos2(content.left(), content.top() + GRIP), content.max);
        self.content(ui, page.shrink(1.0), shared);

        let corner = Rect::from_min_size(
            pos2(content.right() - 48.0, content.top() + 8.0),
            vec2(40.0, 40.0),
        );
        let mut close = ui.new_child(
            UiBuilder::new()
                .id_salt("close")
                .max_rect(corner)
                .layout(Layout::right_to_left(Align::Center)),
        );
        if widgets::close(&mut close, &theme)
            .on_hover_text("Close this window")
            .clicked()
        {
            self.wants_close = true;
        }

        // The top strip and the free room of the sidebar move the window;
        // the controls on them keep their press.
        let grip = Rect::from_min_max(full.min, pos2(full.right(), full.top() + GRIP));
        window::grab(ui.ctx(), &[grip, rail]);
    }

    /// The sidebar: Gesit and what it is doing at the top, the pages in
    /// their groups, the version at the bottom.
    fn rail(&mut self, ui: &mut Ui, rect: Rect, shared: &Shared) {
        let theme = self.theme.clone();
        let head = headline(shared);
        let orb = orb_of(shared);
        let moving = orb.moves() && !self.calm && self.focused && self.pictures.is_none();
        let (mark, side) = self.mark(ui.ctx(), head.mood, moving);
        if moving {
            ui.ctx().request_repaint_after(Duration::from_millis(40));
        }

        // Gesit and its state: a way back to Home.
        let brand =
            Rect::from_min_size(rect.min + vec2(12.0, 16.0), vec2(rect.width() - 24.0, 48.0));
        let response = ui.interact(brand, Id::new("gesit-brand"), Sense::click());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Link,
                true,
                format!("Gesit: {}", head.title),
            )
        });
        if response.hovered() || response.is_pointer_button_down_on() {
            let fill = if response.is_pointer_button_down_on() {
                theme.press(theme.rail)
            } else {
                theme.hover(theme.rail)
            };
            ui.painter()
                .rect_filled(brand, CornerRadius::same(theme::CONTROL_RADIUS), fill);
        }
        if response.clicked() {
            self.go(Page::Home);
        }
        let middle = pos2(
            brand.left() + 10.0 + Badge::DISC * MARK_SCALE / 2.0,
            brand.center().y,
        );
        ui.painter().image(
            mark,
            Rect::from_center_size(middle, vec2(side, side)),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        let name = ui.painter().layout_no_wrap(
            "Gesit".into(),
            FontId::new(16.0, theme::bold()),
            theme.text,
        );
        let short = match head.title {
            "Gesit is not running" => "Not running",
            "Gesit could not start" => "Could not start",
            title => title,
        };
        let state = ui.painter().layout_no_wrap(
            short.into(),
            FontId::new(theme::NOTE, FontFamily::Proportional),
            if head.mood == Mood::Fail {
                theme.fail
            } else {
                theme.quiet
            },
        );
        let left = brand.left() + 20.0 + Badge::DISC * MARK_SCALE;
        let top = brand.center().y - (name.size().y + state.size().y) / 2.0;
        ui.painter()
            .galley(pos2(left, top), name.clone(), Color32::PLACEHOLDER);
        ui.painter()
            .galley(pos2(left, top + name.size().y), state, Color32::PLACEHOLDER);
        if response.has_focus() {
            ui.painter().rect_stroke(
                brand,
                CornerRadius::same(theme::CONTROL_RADIUS),
                Stroke::new(2.0_f32, theme.accent),
                StrokeKind::Inside,
            );
        }

        let list = Rect::from_min_max(
            pos2(rect.left() + 12.0, brand.bottom() + 12.0),
            pos2(rect.right() - 12.0, rect.bottom() - 40.0),
        );
        let mut list = ui.new_child(
            UiBuilder::new()
                .id_salt("rail")
                .max_rect(list)
                .layout(Layout::top_down(Align::Min)),
        );
        list.spacing_mut().item_spacing.y = 2.0;
        for (group, pages) in Page::GROUPS {
            if group.is_empty() {
                list.add_space(20.0);
            } else {
                widgets::rail_group(&mut list, &theme, group);
            }
            for page in pages {
                if widgets::rail_item(&mut list, &theme, self.page == *page, page.name()).clicked()
                {
                    self.go(*page);
                }
            }
        }
        ui.painter().text(
            pos2(rect.left() + 28.0, rect.bottom() - 24.0),
            egui::Align2::LEFT_CENTER,
            concat!("Version ", env!("CARGO_PKG_VERSION")),
            FontId::new(theme::NOTE, FontFamily::Proportional),
            theme.quiet,
        );
    }

    fn content(&mut self, ui: &mut Ui, rect: Rect, shared: &Shared) {
        let theme = self.theme.clone();
        // A new page comes in: a short fade, 6 pixels up into place.
        let since = self.page_at.elapsed().as_secs_f32() / theme::PAGE;
        let come = egui::emath::easing::cubic_out(since.min(1.0));
        if come < 1.0 {
            ui.ctx().request_repaint();
        }
        let mut area = ui.new_child(
            UiBuilder::new()
                .id_salt("content")
                .max_rect(rect)
                .layout(Layout::top_down(Align::Min)),
        );
        area.set_clip_rect(rect);
        area.multiply_opacity(come);
        egui::ScrollArea::vertical()
            .id_salt(self.page.name())
            .auto_shrink([false, false])
            .scroll_source(window::SCROLL)
            .show(&mut area, |ui| {
                ui.add_space((1.0 - come) * 6.0);
                egui::Frame::new()
                    .inner_margin(egui::Margin {
                        left: MARGIN as i8,
                        right: MARGIN as i8,
                        top: 0,
                        bottom: 48,
                    })
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing = vec2(theme::STEP, 0.0);
                        if let Some(notice) = self.notice.clone() {
                            widgets::callout(ui, &theme, Tone::Fail, "", &notice);
                            ui.add_space(2.0 * theme::STEP);
                        }
                        match self.config.clone() {
                            Ok(config) => match self.page {
                                Page::Home => self.home(ui, &config, shared),
                                Page::General => self.general(ui, &config, shared),
                                Page::Voice => self.voice(ui, &config, shared),
                                Page::Hearing => self.hearing(ui, &config, shared),
                                Page::Memory => self.remembered(ui, &config),
                                Page::Model => self.model(ui, &config, shared),
                                Page::Connect => self.connect(ui, shared),
                                Page::Safety => self.safety(ui, &config),
                                Page::About => self.about(ui, shared),
                            },
                            Err(problem) => self.problem(ui, &problem),
                        }
                    });
            });
    }

    /// The first page: what Gesit is doing now, the one thing to do about
    /// it, and what is in use, each a way to its page.
    fn home(&mut self, ui: &mut Ui, config: &Config, shared: &Shared) {
        let theme = self.theme.clone();
        let head = headline(shared);
        let orb = orb_of(shared);
        let time = self.orb_time(ui.ctx(), orb);
        egui::Frame::new()
            .fill(theme.surface)
            .corner_radius(CornerRadius::same(16))
            .inner_margin(egui::Margin::same(28))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_top(|ui| {
                    let (space, _) = ui.allocate_exact_size(vec2(112.0, 112.0), Sense::hover());
                    orb::paint(ui.painter(), &theme, space.center(), 34.0, orb, time);
                    ui.add_space(20.0);
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width());
                        ui.add_space(6.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(head.line)
                                    .font(FontId::new(theme::STATUS, theme::bold()))
                                    .color(theme.text),
                            )
                            .wrap(),
                        );
                        ui.add_space(6.0);
                        // A question is what the user decides on: it stands in
                        // full ink.
                        let detail = match head.mood {
                            Mood::Fail => theme.fail,
                            Mood::Warm => theme.text,
                            _ => theme.quiet,
                        };
                        ui.add(
                            egui::Label::new(
                                RichText::new(&head.detail)
                                    .font(FontId::new(theme::BODY, FontFamily::Proportional))
                                    .color(detail),
                            )
                            .wrap(),
                        );
                        ui.add_space(20.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = theme::STEP;
                            self.main_action(ui, shared);
                        });
                    });
                });
            });

        widgets::section(ui, &theme, "In use");
        ui.add_space(theme::STEP);
        let state = shared.state.as_ref();
        let ai = catalog::apps()
            .into_iter()
            .find(|app| app.is(config.active_provider()))
            .map(|app| app.name.to_string())
            .or_else(|| Api::of(config.active_provider()).map(|api| api.label().to_string()))
            .unwrap_or_else(|| config.provider.clone());
        let speech = ENGINES
            .iter()
            .find(|(engine, ..)| *engine == config.voice.engine())
            .map_or("", |(_, title, _)| *title);
        let hearing = state.is_some_and(|state| {
            state.wants_listening
                && matches!(state.activity.as_str(), "listening" | "working" | "asking")
        });
        let microphone = microphone_label(&self.microphones, config.voice.microphone.trim());
        let browsers = match shared.connected.as_slice() {
            [] => "None connected".to_string(),
            [one] => one.clone(),
            many => format!("{} connected", many.len()),
        };
        let assist = state.is_some_and(|state| state.mode == Mode::Assist);
        let dot = |on: bool| Some(if on { theme.accent } else { theme.quiet });
        let cells = [
            ("AI", ai, None, Page::Model),
            ("Speech", speech.to_string(), None, Page::Voice),
            ("Microphone", microphone, dot(hearing), Page::Voice),
            (
                "Browsers",
                browsers,
                dot(!shared.connected.is_empty()),
                Page::Connect,
            ),
            (
                "Assist",
                if assist { "On" } else { "Off" }.to_string(),
                dot(assist),
                Page::Hearing,
            ),
        ];
        // Each as wide as its words, and what is left shared out.
        let room = ui.available_width() + 12.0;
        let natural: Vec<f32> = cells
            .iter()
            .map(|(name, value, dot, _)| {
                let font = FontId::new(theme::BODY, FontFamily::Proportional);
                let words = ui.painter().layout_no_wrap(value.clone(), font, theme.text);
                let label = ui.painter().layout_no_wrap(
                    (*name).into(),
                    FontId::new(theme::NOTE, FontFamily::Proportional),
                    theme.quiet,
                );
                let lead = if dot.is_some() { 14.0 } else { 0.0 };
                (words.size().x + lead).max(label.size().x) + 24.0
            })
            .collect();
        let spare = (room - natural.iter().sum::<f32>()) / cells.len() as f32;
        let mut went = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space(-12.0);
            for ((name, value, dot, page), natural) in cells.iter().zip(&natural) {
                let width = if spare >= 0.0 {
                    (natural + spare).floor()
                } else {
                    (room / cells.len() as f32).floor()
                };
                if widgets::summary(ui, &theme, name, value, *dot, width).clicked() {
                    went = Some(*page);
                }
            }
        });
        if let Some(page) = went {
            self.go(page);
        }
        if let Some(state) = state
            && config.screen.enabled
        {
            self.screen_share(ui, state.screen_shared);
        }
        if !shared.start_error.is_empty() && shared.state.is_none() {
            ui.add_space(3.0 * theme::STEP);
            widgets::callout(
                ui,
                &theme,
                Tone::Fail,
                "Why it did not start",
                &sentence(&shared.start_error),
            );
        }
    }

    /// Whether Gesit sees the screen, and a way to have the desktop ask
    /// again: after the user refused, or the shared screen was lost.
    fn screen_share(&mut self, ui: &mut Ui, sees: bool) {
        let theme = self.theme.clone();
        widgets::section(ui, &theme, "Screen");
        ui.add_space(theme::STEP);
        let asking = share::now();
        let waiting = asking == share::Asking::Waiting;
        let (line, ink) = if waiting {
            (
                "Your desktop is asking which screens Gesit may see and whether it may use the pointer and keyboard. Answer it there.",
                theme.text,
            )
        } else if sees {
            (
                "Gesit sees the screen and can use the pointer and keyboard.",
                theme.quiet,
            )
        } else {
            (
                "Gesit cannot see the screen: sharing was refused, stopped or is not available.",
                theme.fail,
            )
        };
        ui.add(
            egui::Label::new(
                RichText::new(line)
                    .font(FontId::new(theme::BODY, FontFamily::Proportional))
                    .color(ink),
            )
            .wrap(),
        );
        ui.add_space(theme::STEP);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = theme::STEP;
            let kind = if sees { Kind::Plain } else { Kind::Primary };
            let label = if waiting {
                "Waiting for your answer\u{2026}"
            } else {
                "Ask to share the screen again"
            };
            ui.add_enabled_ui(!waiting, |ui| {
                if widgets::button(ui, &theme, kind, label)
                    .on_hover_text("Your desktop asks again which screens Gesit may see and whether it may use the pointer and keyboard.")
                    .clicked()
                {
                    share::ask(ui.ctx());
                }
            });
        });
        if let share::Asking::Answered(answer) = asking {
            ui.add_space(2.0 * theme::STEP);
            match answer {
                Ok(text) => widgets::callout(ui, &theme, Tone::Info, "Screen shared", &text),
                Err(why) => widgets::callout(
                    ui,
                    &theme,
                    Tone::Fail,
                    "The screen is not shared",
                    &sentence(&why),
                ),
            }
        }
    }

    /// The one thing to do about what Gesit is doing.
    fn main_action(&mut self, ui: &mut Ui, shared: &Shared) {
        let theme = self.theme.clone();
        let activity = shared
            .state
            .as_ref()
            .map_or("", |state| state.activity.as_str());
        match &shared.state {
            None => {
                ui.add_enabled_ui(!shared.starting, |ui| {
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
                if widgets::button(ui, &theme, Kind::Primary, "Allow").clicked() {
                    self.send(Job::Tell(Request::Approve { yes: true }));
                }
                if widgets::button(ui, &theme, Kind::Plain, "Deny").clicked() {
                    self.send(Job::Tell(Request::Approve { yes: false }));
                }
            }
            Some(_) if activity == "working" => {
                if widgets::button(ui, &theme, Kind::Plain, "Stop").clicked() {
                    self.send(Job::Tell(Request::Stop));
                }
            }
            Some(_) if activity == "locked" => {}
            Some(state) => {
                let (kind, label, mode) = if state.wants_listening {
                    (Kind::Plain, "Stop listening", ListenMode::Off)
                } else {
                    (Kind::Primary, "Listen", ListenMode::On)
                };
                if widgets::button(ui, &theme, kind, label).clicked() {
                    self.send(Job::Tell(Request::Listen { mode }));
                }
            }
        }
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
            for &(engine, title, note) in engines(&self.machine) {
                let tag = (in_use == engine).then_some(("In use", theme.accent));
                let gap = stt::gap(engine, &config.voice.languages());
                let note = match gap {
                    Some(gap) => format!("{note} {gap}"),
                    None => note.to_string(),
                };
                if g.choice(self.engine == engine, true, title, &note, tag)
                    .clicked()
                {
                    picked = Some(engine);
                }
            }
        });
        if let Some(engine) = picked {
            self.pick_engine(engine, config);
        }

        match self.engine {
            Engine::Parakeet => {
                self.downloads(ui, config, shared, "Parakeet", &[Download::Parakeet]);
            }
            Engine::Qwen => {
                let sizes = QwenSize::ALL.map(Download::Qwen);
                self.downloads(ui, config, shared, "Qwen3-ASR model", &sizes);
            }
            Engine::FunAsr => {
                self.downloads(ui, config, shared, "Fun-ASR", &[Download::FunAsr]);
            }
            // Nothing to download and nothing to set.
            Engine::System => {}
            Engine::Endpoint => self.endpoint(ui, config),
            Engine::Large => {
                let models: Vec<Download> = large::fitting(&self.machine)
                    .into_iter()
                    .map(Download::Large)
                    .collect();
                self.downloads(ui, config, shared, "Larger model", &models);
                if !config.voice.gpu {
                    ui.add_space(12.0);
                    widgets::callout(
                        ui,
                        &theme,
                        Tone::Info,
                        "Meant for the graphics card",
                        "Turn on the graphics card below: these models are offered for it, and on the processor they have not been tried.",
                    );
                }
            }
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
                    let mut names = vec![String::new()];
                    let mut entries = vec![Entry::new("System default", "", chosen.is_empty())];
                    for source in &self.microphones {
                        names.push(source.name.clone());
                        entries.push(Entry::new(
                            source.label.as_str(),
                            "",
                            source.name == chosen,
                        ));
                    }
                    let shown = microphone_label(&self.microphones, chosen);
                    let next = widgets::dropdown(ui, &theme, "Microphone", &shown, 240.0, &entries)
                        .and_then(|index| names.get(index).cloned());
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
                let ink = theme.quiet;
                egui::ComboBox::from_id_salt("language")
                    .selected_text(language_summary(&chosen))
                    .width(240.0)
                    .height(320.0)
                    .icon(move |ui, rect, _, open| {
                        // The same chevron as every other list here.
                        let middle = pos2(rect.center().x - 4.0, rect.center().y);
                        let tip = if open { -2.5 } else { 2.5 };
                        for side in [-4.5, 4.5] {
                            ui.painter().line_segment(
                                [
                                    pos2(middle.x + side, middle.y - tip),
                                    pos2(middle.x, middle.y + tip),
                                ],
                                Stroke::new(1.6_f32, ink),
                            );
                        }
                    })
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
            "Assist",
            "Help beside you while you talk with people or work on code: what to answer, what was just said in plain words, what to write.",
        );
        ui.add_space(14.0);
        let state = shared.state.as_ref();
        let running = state.is_some() && self.reload_at.is_none();
        let mode = state.map_or(Mode::Assistant, |state| state.mode);
        let call = call_word(config).to_string();
        widgets::group(ui, &theme, |g| {
            let note = match (mode, state) {
                (Mode::Assist, Some(state)) => format!(
                    "Assist: what is said is being written to {}, and the panel shows what helps. Say \u{201c}{call}\u{201d} first to have Gesit do something.",
                    state.meeting_file,
                ),
                _ => "Requests: what you say gets done. Assist: Gesit follows the talk and your screen and helps in a panel. What is said is written down, with notes into Documents/Gesit when you turn it off.".to_string(),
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
                "A small window with the help and a field to type into. Tell it there what you are busy with, or give it a file or a folder to read. It shrinks to a dot. It is an ordinary window: a shared screen shows it too.",
                |ui| {
                    ui.add_enabled_ui(running, |ui| {
                        if widgets::button(ui, &theme, Kind::Plain, "Open the panel").clicked() {
                            self.send(Job::Tell(Request::Panel));
                        }
                    });
                },
            );
            g.row(
                "Keep the panel on top",
                "It stays above the other windows, where the desktop allows that. Off: it is a window like any other.",
                |ui| {
                    let mut on = config.hearing.panel_on_top;
                    if widgets::toggle(ui, &theme, &mut on, "Keep the panel on top").changed() {
                        self.send(Job::Tell(Request::Hear {
                            control: Control::PanelOnTop(on),
                        }));
                        self.save(&[(&["hearing", "panel_on_top"], Change::Flag(on))], false);
                    }
                },
            );
        });

        widgets::section(ui, &theme, "What it helps with");
        widgets::group(ui, &theme, |g| {
            g.row(
                "The language you talk in",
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
                "Help by itself",
                "On: the panel shows what fits as the talk goes: an answer when you are asked something, code when there is a problem to solve, and what you say yourself in the language above. Only mine: it words what you say. Off: it only writes down. The buttons in the panel always work.",
                |ui| {
                    let mut replies = config.hearing.reply;
                    let kinds = [
                        (Replies::Suggest, "On"),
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
                "The panel shows what is said as it is said. Off: only the help. It is written to the file either way.",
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
                "A language, such as Indonesian: captions are shown in it, the original underneath, and with Assist on you are told in it what a suggested reply means and what was just said. Each line goes to your quick model.",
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
                "Lets it write down what helps next time: your name, what you prefer, words it misheard, how an application is used and what you asked for there. Never passwords.",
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
                    self.remembered_as(store().remember(&Keep {
                        text: &fact,
                        ..Keep::default()
                    }));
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
        self.of_the_computer(ui, &theme);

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

    /// What is remembered of this computer and of each application: files of
    /// their own, which open in the user's editor.
    fn of_the_computer(&mut self, ui: &mut Ui, theme: &Theme) {
        widgets::section(ui, theme, "This computer and its applications");
        let (mut open, mut forget) = (None, None);
        widgets::group(ui, theme, |g| {
            let known = self.device.line();
            g.row(
                "This computer",
                if known.is_empty() {
                    "Gesit writes down its screens and its system when it runs."
                } else {
                    &known
                },
                |ui| {
                    if !known.is_empty()
                        && widgets::button(ui, theme, Kind::Plain, "Open").clicked()
                    {
                        open = Some(store().device_file());
                    }
                },
            );
            if self.pages.is_empty() {
                g.fact(
                    "No application yet",
                    "What Gesit learns about one, and what it did there, is kept in a file for each.",
                    |_| {},
                );
            }
            for page in &self.pages {
                let app = &page.app;
                let mut note = app.counts();
                if !app.about.is_empty() {
                    note = format!("{} ({note})", app.about);
                }
                g.row(&app.name, &note, |ui| {
                    if widgets::button(ui, theme, Kind::Plain, "Forget").clicked() {
                        forget = Some(page.file.clone());
                    }
                    if widgets::button(ui, theme, Kind::Plain, "Open").clicked() {
                        open = Some(page.file.clone());
                    }
                });
            }
        });
        if let Some(file) = open
            && let Err(e) = open_path(&file)
        {
            self.notice = Some(sentence(&format!("{e:#}")));
        }
        if let Some(file) = forget {
            let name = file.file_stem().unwrap_or_default().to_string_lossy();
            self.remembered_as(store().forget_app(&name));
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
            Engine::Parakeet => Download::Parakeet.ready(false),
            Engine::Qwen => Download::Qwen(config.voice.qwen_model).ready(false),
            Engine::FunAsr => Download::FunAsr.ready(false),
            Engine::Large => {
                let model = Download::Large(config.voice.large_model);
                model.fits(&self.machine).yes() && model.ready(false)
            }
            Engine::System => system_stt::OFFERED,
            Engine::Endpoint => config.voice.stt_base_url.is_some(),
        };
        if ready {
            self.set(&["voice", "engine"], Change::Text(engine.key().into()));
        }
    }

    /// The panel of an engine that is downloaded: a row for each size of its
    /// model, to download and to switch between.
    fn downloads(
        &mut self,
        ui: &mut Ui,
        config: &Config,
        shared: &Shared,
        section: &str,
        sizes: &[Download],
    ) {
        let theme = self.theme.clone();
        let gpu = config.voice.gpu;
        let in_use = Download::of(&config.voice);
        // The engine Gesit starts with may be on its way already, fetched by
        // Gesit itself.
        let own = shared.state.as_ref().and_then(|state| state.fetching);
        let busy = shared.fetch.is_some() || own.is_some();
        widgets::section(ui, &theme, section);
        widgets::group(ui, &theme, |g| {
            for &size in sizes {
                let chosen = in_use == Some(size);
                let (ready, usable) = (size.ready(gpu), size.ready(false));
                let fetching = shared
                    .fetch
                    .as_ref()
                    .filter(|fetching| fetching.what.what == Item::Speech(size))
                    .map(|fetching| (fetching.done, fetching.total))
                    .or(own.filter(|_| chosen));
                let title = match size {
                    Download::Parakeet => "Parakeet Unified English 0.6B",
                    Download::FunAsr => "Fun-ASR MLT Nano",
                    Download::Qwen(_) | Download::Large(_) => size.title(),
                };
                g.row(title, &download_note(size), |ui| {
                    if let Some((done, total)) = fetching {
                        fetch_progress(ui, &theme, done, total);
                    } else if ready && chosen {
                        widgets::tag(ui, &theme, theme.accent, "In use");
                    } else if ready || (usable && !chosen) {
                        if widgets::button(ui, &theme, Kind::Plain, "Use").clicked() {
                            self.put_to_use(size);
                        }
                    } else if size.available(gpu) {
                        ui.add_enabled_ui(!busy, |ui| {
                            let missing = size_label(size.missing_bytes(gpu));
                            let label = format!("Download \u{b7} {missing}");
                            if widgets::button(ui, &theme, Kind::Primary, &label).clicked() {
                                self.start_fetch(Fetch {
                                    what: Item::Speech(size),
                                    gpu,
                                });
                            }
                        });
                    } else {
                        widgets::remark(ui, theme.quiet, "Not for this computer");
                    }
                });
            }
        });
        let chosen = in_use.filter(|one| sizes.contains(one));
        let (tone, title, text) = if sizes.iter().all(|size| !size.available(gpu)) {
            (
                Tone::Info,
                "No ready-made program for this computer",
                "Its makers publish none for this system and processor. Choose another way to hear you above.",
            )
        } else if chosen.is_some_and(|size| !size.ready(false)) {
            (
                Tone::Warn,
                "Not downloaded yet",
                "Gesit cannot hear you until this is downloaded.",
            )
        } else if chosen.is_some_and(|size| !size.ready(gpu)) {
            (
                Tone::Info,
                "On the processor for now",
                "The graphics card takes its own copy of this engine. Until it is downloaded, the processor does the work.",
            )
        } else {
            return;
        };
        ui.add_space(12.0);
        widgets::callout(ui, &theme, tone, title, text);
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

    fn model(&mut self, ui: &mut Ui, config: &Config, shared: &Shared) {
        let theme = self.theme.clone();
        widgets::page(
            ui,
            &theme,
            "Model",
            "The AI that looks at the screen and decides what to do.",
        );
        if !self.asked_apps {
            self.asked_apps = true;
            self.send(Job::Apps);
        }
        if self.provider(ui, config, shared) {
            // What is below is about the one that was left.
            return;
        }

        let name = config.provider.as_str();
        let provider = config.active_provider();
        widgets::section(ui, &theme, "Its settings");
        widgets::group(ui, &theme, |g| {
            match provider {
                ProviderConfig::Openai {
                    base_url,
                    api_key_env,
                    ..
                } => self.service_rows(g, name, base_url, api_key_env.as_deref()),
                ProviderConfig::Command { command } => {
                    g.row("Command", &command.join(" "), |_| {});
                    return;
                }
                _ => {}
            }
            self.model_row(g, name, provider, Slot::Main);
            match provider {
                ProviderConfig::Anthropic { effort, speed, .. } => {
                    self.effort_row(g, name, provider, effort.as_deref());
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
                ProviderConfig::ClaudeCode { effort, .. }
                | ProviderConfig::Harness { effort, .. } => {
                    self.effort_row(g, name, provider, effort.as_deref());
                }
                _ => {}
            }
        });

        let check = setup::provider_check(config);
        let (model, optional) = model_of(provider);
        if !check.ok {
            ui.add_space(12.0);
            widgets::callout(
                ui,
                &theme,
                Tone::Warn,
                "This provider is not ready",
                &sentence(&check.hint),
            );
        } else if model.is_empty() && !optional {
            ui.add_space(12.0);
            widgets::callout(
                ui,
                &theme,
                Tone::Warn,
                "No model is chosen yet",
                "Gesit cannot answer until one is: choose it above.",
            );
        }

        self.quick_model(ui, config);
        self.decision_model(ui, config, shared);

        ui.add_space(16.0);
        widgets::group(ui, &theme, |g| {
            g.row(
                "More providers",
                "Other agent tools, commands and a second service are added in the settings file.",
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

    /// The browsers and the AI apps that can work with Gesit.
    fn connect(&mut self, ui: &mut Ui, shared: &Shared) {
        let theme = self.theme.clone();
        widgets::page(
            ui,
            &theme,
            "Connect",
            "Let Gesit work in your browser, and let your AI app work through Gesit.",
        );
        if !self.asked_browsers {
            self.asked_browsers = true;
            self.send(Job::Browsers);
            self.send(Job::Registered);
        }
        self.browsers(ui, shared);
        self.other_apps(ui, shared);
    }

    fn browsers(&mut self, ui: &mut Ui, shared: &Shared) {
        let theme = self.theme.clone();
        widgets::section(ui, &theme, "Browsers");
        ui.add_space(2.0);
        ui.label(RichText::new(WHY_STEPS).color(theme.quiet));
        ui.add_space(theme::STEP);
        let Some(found) = shared.browsers.clone() else {
            widgets::group(ui, &theme, |g| g.fact("Looking for browsers", "", |_| {}));
            return;
        };
        if found.is_empty() {
            widgets::group(ui, &theme, |g| {
                g.fact(
                    "No browser Gesit can connect was found",
                    "Gesit works with Chrome, Edge, Brave, Chromium and Firefox.",
                    |_| {},
                )
            });
            return;
        }
        let mut action = None;
        widgets::group(ui, &theme, |g| {
            for here in found.iter() {
                let state = connect::link(here.browser, here.set_up, &shared.connected);
                let open = self.steps == Some(here.browser);
                let note = if state == Link::Connected {
                    ""
                } else {
                    state.words()
                };
                g.row(here.browser.name(), note, |ui| match state {
                    Link::Connected => widgets::status(ui, &theme, theme.accent, "Connected"),
                    Link::Off => {
                        if widgets::button(ui, &theme, Kind::Primary, "Connect").clicked() {
                            action = Some(Act::Connect(here.browser));
                        }
                    }
                    Link::Waiting => {
                        let label = if open {
                            "Hide the steps"
                        } else {
                            "Show the steps"
                        };
                        if widgets::button(ui, &theme, Kind::Plain, label).clicked() {
                            action = Some(Act::Steps(here.browser, !open));
                        }
                    }
                });
                let shown = open && state != Link::Connected;
                let id = Id::new(("steps", here.browser.name()));
                widgets::reveal(g.ui(), id, shown, |ui| {
                    ui.add_space(4.0);
                    egui::Frame::new()
                        .fill(theme.surface)
                        .corner_radius(CornerRadius::same(12))
                        .inner_margin(egui::Margin::symmetric(20, 6))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            widgets::group(ui, &theme, |steps| {
                                if let Some(act) = self.browser_steps(steps, &theme, here) {
                                    action = Some(act);
                                }
                            });
                        });
                    ui.add_space(12.0);
                });
            }
        });
        if let Some(act) = action {
            self.act(ui, act, &found);
        }
    }

    /// The three steps that load the companion in one browser.
    fn browser_steps(&self, g: &mut Group<'_>, theme: &Theme, here: &connect::Here) -> Option<Act> {
        let mut action = None;
        let browser = here.browser;
        let name = browser.name();
        let page = browser.extensions_page();
        let first = if browser.opens_its_page() {
            format!("Starts {name} with {page}.")
        } else {
            format!(
                "{name} opens its own pages only from its address bar: this starts {name} and copies {page}, paste it there."
            )
        };
        g.row("1. Open the extensions page", &first, |ui| {
            let copied = self.copied.as_deref() == Some(page);
            if widgets::button(
                ui,
                theme,
                Kind::Plain,
                if copied { "Copied" } else { "Copy" },
            )
            .clicked()
            {
                action = Some(Act::Copy(page.to_string()));
            }
            if widgets::button(ui, theme, Kind::Primary, &format!("Open {name}")).clicked() {
                action = Some(Act::Open(browser));
            }
        });
        let folder = here.folder.display().to_string();
        let (second, third) = if browser == Browser::Firefox {
            (
                "2. Press Load Temporary Add-on and pick manifest.json in this folder",
                "Firefox keeps an add-on loaded this way until it is closed.",
            )
        } else {
            (
                "2. Turn on Developer mode, press Load unpacked and pick this folder",
                "",
            )
        };
        g.row(second, &folder, |ui| {
            if widgets::button(ui, theme, Kind::Plain, "Show folder").clicked() {
                action = Some(Act::Show(here.folder.clone()));
            }
            let copied = self.copied.as_deref() == Some(folder.as_str());
            let label = if copied { "Copied" } else { "Copy path" };
            if widgets::button(ui, theme, Kind::Plain, label).clicked() {
                action = Some(Act::Copy(folder.clone()));
            }
        });
        g.fact("3. This row says Connected when it worked.", third, |_| {});
        action
    }

    fn act(&mut self, ui: &Ui, act: Act, found: &[connect::Here]) {
        match act {
            Act::Connect(browser) => match connect::connect(browser) {
                Ok(_) => {
                    self.notice = None;
                    self.steps = Some(browser);
                    self.send(Job::Browsers);
                }
                Err(e) => {
                    self.notice = Some(format!(
                        "{} could not be connected. {}",
                        browser.name(),
                        sentence(&format!("{e:#}"))
                    ));
                }
            },
            Act::Steps(browser, open) => self.steps = open.then_some(browser),
            Act::Copy(text) => {
                ui.ctx().copy_text(text.clone());
                self.copied = Some(text);
            }
            Act::Open(browser) => {
                let Some(here) = found.iter().find(|here| here.browser == browser) else {
                    return;
                };
                let page = browser.extensions_page();
                if !browser.opens_its_page() {
                    ui.ctx().copy_text(page.to_string());
                    self.copied = Some(page.to_string());
                }
                if let Err(e) = connect::open_extensions(here) {
                    self.notice = Some(sentence(&format!("{e:#}")));
                }
            }
            Act::Show(folder) => {
                if let Err(e) = open_path(&folder) {
                    self.notice = Some(sentence(&format!("{e:#}")));
                }
            }
        }
    }

    /// How an AI app of the user's own gets to work through Gesit: a button
    /// that registers it with the app's own command where the app has one
    /// and is here, the steps otherwise.
    fn other_apps(&mut self, ui: &mut Ui, shared: &Shared) {
        let theme = self.theme.clone();
        widgets::section(ui, &theme, "AI apps");
        let mut copy = None;
        let mut register = None;
        let busy = shared.registering;
        widgets::group(ui, &theme, |g| {
            g.fact(
                "Your AI app thinks, Gesit works the computer",
                "Register Gesit in the app you already use. It can then see the screen, use your applications and ask you things, and work your browser once it is connected above. Gesit still asks you before anything risky, and has to be open.",
                |_| {},
            );
            if let Some(error) = &shared.register_error {
                g.fact("Gesit could not be registered", &sentence(error), |_| {});
            }
            for app in crate::connect::known_apps() {
                let known = shared.registered.as_ref().and_then(|all| all.get(app.key));
                let state = match known {
                    Some(connect::Registered::Missing) | None => None,
                    Some(state) => Some(state),
                };
                if let (Some(state), Some(_)) = (state, &app.register) {
                    let note = match state {
                        connect::Registered::Yes => {
                            "Gesit is registered here, for all your projects.".to_string()
                        }
                        connect::Registered::Unknown(why) if !why.is_empty() => {
                            format!("Not connected, as far as it says: {}", sentence(why))
                        }
                        _ => "Not connected. The button runs the app's own command for it."
                            .to_string(),
                    };
                    g.row(app.name, &note, |ui| match state {
                        connect::Registered::Yes => {
                            widgets::status(ui, &theme, theme.accent, "Connected")
                        }
                        _ if busy == Some(app.key) => {
                            widgets::status(ui, &theme, theme.quiet, "Connecting")
                        }
                        _ => {
                            if widgets::button(ui, &theme, Kind::Primary, "Connect").clicked()
                                && busy.is_none()
                            {
                                register = Some(app.key);
                            }
                        }
                    });
                    continue;
                }
                g.command(app.name, app.about, &app.copy, |ui| {
                    let label = if self.copied.as_deref() == Some(app.key) {
                        "Copied"
                    } else {
                        "Copy"
                    };
                    if widgets::button(ui, &theme, Kind::Plain, label).clicked() {
                        copy = Some((app.key, app.copy.clone()));
                    }
                });
            }
        });
        if let Some((key, text)) = copy {
            ui.ctx().copy_text(text);
            self.copied = Some(key.to_string());
        }
        if let Some(key) = register {
            let mut shared = self.shared.lock().unwrap();
            shared.registering = Some(key);
            shared.register_error = None;
            drop(shared);
            self.send(Job::Register(key));
        }
    }

    /// What decides before the user's own AI is asked: nothing, a small model
    /// on this computer, or the embedder on this computer; and what the
    /// chosen one needs.
    fn decision_model(&mut self, ui: &mut Ui, config: &Config, shared: &Shared) {
        let theme = self.theme.clone();
        widgets::section(ui, &theme, "Decision model");
        let in_use = config.router.kind;
        let shown = self.decider.unwrap_or(in_use);
        let mut picked = None;
        widgets::group(ui, &theme, |g| {
            for (kind, title, note) in DECIDERS {
                let tag = (in_use == kind).then_some(("In use", theme.accent));
                if g.choice(shown == kind, true, title, note, tag).clicked() {
                    picked = Some(kind);
                }
            }
        });
        if let Some(kind) = picked {
            self.pick_decider(kind, config);
            return;
        }
        match shown {
            RouterKind::Off => {}
            RouterKind::Local => {
                ui.add_space(12.0);
                self.local_decider(ui, config, shared);
            }
            RouterKind::Embed => {
                ui.add_space(12.0);
                self.embed_decider(ui, config, shared);
            }
        }
    }

    /// Choosing one shows what it needs; it is put to use at once when it can
    /// work as it is. The one in use goes on until then.
    fn pick_decider(&mut self, kind: RouterKind, config: &Config) {
        let ready = match kind {
            RouterKind::Off => true,
            RouterKind::Local => route::ready(&config.router),
            RouterKind::Embed => embed::ready(&config.router),
        };
        if ready && config.router.kind != kind {
            self.decide_with(kind);
        } else {
            self.decider = Some(kind);
        }
    }

    fn decide_with(&mut self, kind: RouterKind) {
        self.decider = None;
        self.set(&["router", "kind"], Change::Text(kind.key().into()));
    }

    /// The model on this computer: which one, where a larger one fits,
    /// downloading it, and the graphics card.
    fn local_decider(&mut self, ui: &mut Ui, config: &Config, shared: &Shared) {
        let theme = self.theme.clone();
        let gpu = config.router.gpu;
        let chosen = Decider::named(&config.router.model);
        let ready = route::ready(&config.router);
        // A file of the user's own has nothing to download.
        let missing = chosen.map_or(0, |decider| route::missing_bytes(decider, gpu));
        let fetching = shared
            .fetch
            .as_ref()
            .filter(|fetching| chosen.is_some_and(|one| fetching.what.what == Item::Decider(one)))
            .map(|fetching| (fetching.done, fetching.total));
        let busy = shared.fetch.is_some();
        // The larger ones only where they fit; elsewhere there is no list.
        let offered: Vec<Decider> = Decider::ALL
            .into_iter()
            .filter(|one| one.fits(&self.machine).yes())
            .collect();
        let (mut picked, mut download, mut licence, mut card) = (None, false, false, None);
        if self.show_larger {
            ui.scroll_to_cursor(Some(Align::Center));
        }
        widgets::group(ui, &theme, |g| {
            if offered.len() > 1 {
                let shown = match chosen {
                    Some(decider) => decider.title(),
                    None => config.router.model.as_str(),
                };
                let entries: Vec<Entry> = offered
                    .iter()
                    .map(|one| Entry::new(one.title(), "", Some(*one) == chosen))
                    .collect();
                g.row(
                    "Model",
                    "This computer can also run the larger ones. They were not tried by Gesit.",
                    |ui| {
                        ui.add_enabled_ui(!busy, |ui| {
                            picked = widgets::dropdown(ui, &theme, "Model", shown, 240.0, &entries)
                                .and_then(|index| offered.get(index).copied());
                        });
                    },
                );
            }
            let (title, note) = match chosen {
                None => (
                    config.router.model.clone(),
                    "A model file of your own, named in the settings file.".to_string(),
                ),
                Some(decider) if decider.is_large() => (
                    decider.title().to_string(),
                    format!(
                        "{} {}. Needs about {} of memory, worked out from its file, not measured.",
                        decider.note(),
                        route::LICENCE,
                        decider
                            .need()
                            .map_or_else(String::new, |need| hardware::gb(need.bytes))
                    ),
                ),
                Some(decider) => (
                    decider.title().to_string(),
                    format!("{}. {}", route::LICENCE, route::LICENCE_LIMIT),
                ),
            };
            g.row(&title, &note, |ui| {
                if let Some((done, total)) = fetching {
                    fetch_progress(ui, &theme, done, total);
                } else if chosen.is_none() && !ready {
                    widgets::remark(ui, theme.quiet, "Not found");
                } else if chosen.is_some() && missing > 0 {
                    ui.add_enabled_ui(!busy, |ui| {
                        let label = format!("Download \u{b7} {}", size_label(missing));
                        download = widgets::button(ui, &theme, Kind::Primary, &label).clicked();
                    });
                } else if config.router.kind == RouterKind::Local {
                    widgets::tag(ui, &theme, theme.accent, "In use");
                }
                if chosen.is_some() && fetching.is_none() {
                    licence = widgets::button(ui, &theme, Kind::Plain, "Licence").clicked();
                }
            });
            let note = format!(
                "Runs the decision model on it, through {GPU_WAY}. How much quicker that is depends on the card."
            );
            g.row("Use the graphics card", &note, |ui| {
                let mut on = gpu;
                if widgets::toggle(ui, &theme, &mut on, "Use the graphics card").changed() {
                    card = Some(on);
                }
            });
        });
        if let Some(one) = picked
            && Some(one) != chosen
        {
            self.set(&["router", "model"], Change::Text(one.name().into()));
        }
        if let Some(decider) = chosen {
            if download {
                self.start_fetch(Fetch {
                    what: Item::Decider(decider),
                    gpu,
                });
            }
            if licence {
                self.open_page(decider.licence_url());
            }
        }
        if let Some(on) = card {
            self.set(&["router", "gpu"], Change::Flag(on));
        }
        if ready && chosen.is_some() && missing > 0 && fetching.is_none() {
            ui.add_space(12.0);
            widgets::callout(
                ui,
                &theme,
                Tone::Info,
                "On the processor for now",
                "The graphics card takes its own copy of the program that runs the model. Until it is downloaded, the processor does the work.",
            );
        }
    }

    /// The embedder on this computer: which one, downloading it, and the
    /// graphics card.
    fn embed_decider(&mut self, ui: &mut Ui, config: &Config, shared: &Shared) {
        let theme = self.theme.clone();
        let gpu = config.router.gpu;
        let embedder = Embedder::named(&config.router.embedder).unwrap_or(Embedder::Clap2Xs);
        let ready = embed::ready(&config.router);
        let missing = embed::missing_bytes(embedder, gpu);
        let item = Item::Embedder(embedder);
        let fetching = shared
            .fetch
            .as_ref()
            .filter(|fetching| fetching.what.what == item)
            .map(|fetching| (fetching.done, fetching.total));
        let busy = shared.fetch.is_some();
        let (mut chosen, mut download, mut licence, mut card) = (None, false, false, None);
        widgets::group(ui, &theme, |g| {
            let entries: Vec<Entry> = Embedder::ALL
                .iter()
                .map(|one| Entry::new(one.title(), one.note(), *one == embedder))
                .collect();
            g.row("Model", embedder.note(), |ui| {
                ui.add_enabled_ui(!busy, |ui| {
                    chosen =
                        widgets::dropdown(ui, &theme, "Model", embedder.title(), 240.0, &entries);
                });
            });
            let note = format!("{} {}.", embedder.title(), embedder.licence());
            g.row(embedder.title(), &note, |ui| {
                if let Some((done, total)) = fetching {
                    fetch_progress(ui, &theme, done, total);
                } else if missing > 0 {
                    ui.add_enabled_ui(!busy, |ui| {
                        let label = format!("Download \u{b7} {}", size_label(missing));
                        download = widgets::button(ui, &theme, Kind::Primary, &label).clicked();
                    });
                } else if config.router.kind == RouterKind::Embed {
                    widgets::tag(ui, &theme, theme.accent, "In use");
                }
                if fetching.is_none() {
                    licence = widgets::button(ui, &theme, Kind::Plain, "Licence").clicked();
                }
            });
            let note = format!(
                "Runs the decision model on it, through {GPU_WAY}. How much quicker that is depends on the card."
            );
            g.row("Use the graphics card", &note, |ui| {
                let mut on = gpu;
                if widgets::toggle(ui, &theme, &mut on, "Use the graphics card").changed() {
                    card = Some(on);
                }
            });
        });
        if let Some(one) = chosen.and_then(|index| Embedder::ALL.get(index).copied())
            && one != embedder
        {
            self.set(&["router", "embedder"], Change::Text(one.name().into()));
        }
        if download {
            self.start_fetch(Fetch { what: item, gpu });
        }
        if licence {
            self.open_page(embedder.licence_url());
        }
        if let Some(on) = card {
            self.set(&["router", "gpu"], Change::Flag(on));
        }
        if ready && missing > 0 && fetching.is_none() {
            ui.add_space(12.0);
            widgets::callout(
                ui,
                &theme,
                Tone::Info,
                "On the processor for now",
                "The graphics card takes its own copy of the program that runs the model. Until it is downloaded, the processor does the work.",
            );
        }
    }

    fn open_page(&mut self, address: &str) {
        if let Err(e) = open_path(Path::new(address)) {
            self.notice = Some(sentence(&format!("{e:#}")));
        }
    }

    /// The list of providers. True when another one was chosen.
    fn provider(&mut self, ui: &mut Ui, config: &Config, shared: &Shared) -> bool {
        let theme = self.theme.clone();
        widgets::section(ui, &theme, "Who does the thinking");
        // Until each app has told its version, what is known is whether it
        // is here.
        let seen = shared.apps.clone().unwrap_or_else(|| {
            let look = |app: catalog::App| catalog::Seen {
                app,
                installed: app.here(Some(config)),
                version: None,
            };
            Arc::new(catalog::apps().into_iter().map(look).collect())
        });
        let choices = provider_entries(config, &seen);
        let entries: Vec<Entry> = choices.iter().map(|(_, entry)| entry.clone()).collect();
        let mut picked = None;
        let mut wanted = None;
        widgets::group(ui, &theme, |g| {
            g.row(
                "Provider",
                "An AI app on this computer gets your request and the use of the screen, the mouse and the keyboard. It signs in by itself: Gesit never sees that account.",
                |ui| {
                    let shown = provider_shown(config, &choices);
                    picked =
                        widgets::dropdown(ui, &theme, "Provider", &shown, 240.0, &entries);
                },
            );
            for seen in seen.iter().filter(|seen| !seen.installed) {
                g.fact(seen.app.name, "Not on this computer yet.", |ui| {
                    if widgets::button(ui, &theme, Kind::Plain, "How to get it").clicked() {
                        wanted = Some(seen.app.get);
                    }
                });
            }
        });
        if let Some(address) = wanted
            && let Err(e) = open_path(Path::new(address))
        {
            self.notice = Some(sentence(&format!("{e:#}")));
        }
        let choice = picked.and_then(|index| choices.into_iter().nth(index));
        match choice {
            Some((Choice::Table(name), entry)) if !entry.selected => {
                self.set(&["provider"], Change::Text(name));
            }
            Some((Choice::App(app), _)) => {
                let mut rows = vec![("kind", app.kind)];
                rows.extend(app.cli.map(|id| ("cli", id)));
                self.add_provider(&free_name(config, app.table), &rows);
            }
            Some((Choice::Add(api), _)) => {
                let (name, rows) = api.table();
                self.add_provider(&free_name(config, name), &rows);
            }
            _ => return false,
        }
        self.typing = [Typing::No; 2];
        true
    }

    /// Writes a new provider into the settings and uses it.
    fn add_provider(&mut self, name: &str, rows: &[(&str, &str)]) {
        let paths: Vec<[&str; 3]> = rows
            .iter()
            .map(|(key, _)| ["providers", name, *key])
            .collect();
        let mut changes: Vec<(&[&str], Change)> = paths
            .iter()
            .zip(rows)
            .map(|(path, (_, value))| (path.as_slice(), Change::Text((*value).into())))
            .collect();
        changes.push((&["provider"], Change::Text(name.into())));
        self.save(&changes, true);
    }

    /// Where an OpenAI-compatible service is, and its key.
    fn service_rows(&mut self, g: &mut Group<'_>, name: &str, address: &str, key: Option<&str>) {
        g.row(
            "Address",
            "Where the service is, up to and with its /v1.",
            |ui| {
                if !widgets::field(ui, &mut self.form.address, "https://", 230.0).lost_focus() {
                    return;
                }
                let wanted = self.form.address.trim().to_string();
                if wanted == address {
                    return;
                }
                let web = wanted.starts_with("https://") || wanted.starts_with("http://");
                if web {
                    self.set(&["providers", name, "base_url"], Change::Text(wanted));
                } else {
                    self.form.address = address.to_string();
                    self.notice = Some(
                        "That address was not saved. It has to begin with https:// or http://."
                            .into(),
                    );
                }
            },
        );
        g.row(
            "Key",
            "The name of the line in ~/.config/gesit/env that holds the service's key. Empty when it needs none.",
            |ui| {
                if !widgets::field(ui, &mut self.form.key, "None", 230.0).lost_focus() {
                    return;
                }
                let wanted = self.form.key.trim().to_string();
                if wanted == key.unwrap_or_default() {
                    return;
                }
                let change = if wanted.is_empty() {
                    Change::Remove
                } else {
                    Change::Text(wanted)
                };
                self.set(&["providers", name, "api_key_env"], change);
            },
        );
    }

    /// The models a provider offers, as far as they are known. The first
    /// time one is asked about, it is asked in the background; the answer
    /// is kept until the window closes.
    fn listing(&self, provider: &ProviderConfig) -> Listing {
        let key = catalog::source(provider);
        {
            let mut shared = self.shared.lock().unwrap();
            if let Some(listing) = shared.models.get(&key) {
                return listing.clone();
            }
            shared.models.insert(key.clone(), Listing::Asking);
        }
        self.send(Job::Models(key, provider.clone()));
        Listing::Asking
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
            let note = "Captions, what Assist shows and the notes are worded by the model above. Fine when that one answers fast.";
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
            if let Some(name) = quick.filter(|name| *name != config.provider)
                && let Some(provider) = config.providers.get(name)
                && !matches!(provider, ProviderConfig::Command { .. })
            {
                self.model_row(g, name, provider, Slot::Quick);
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

    /// The model of a provider: chosen from what it offers, or typed.
    fn model_row(&mut self, g: &mut Group<'_>, name: &str, provider: &ProviderConfig, slot: Slot) {
        let theme = self.theme.clone();
        let (current, optional) = model_of(provider);
        let listing = self.listing(provider);
        let (title, about) = match slot {
            Slot::Main => ("Model", "What the provider offers."),
            Slot::Quick => (
                "Its model",
                "A small, fast one words a reply in about a second.",
            ),
        };
        let choices = model_entries(&listing, current, optional);
        let entries: Vec<Entry> = choices.iter().map(|(_, entry)| entry.clone()).collect();
        let typing = self.typing[slot as usize];
        let shown = if typing == Typing::No {
            entries
                .iter()
                .find(|entry| entry.selected)
                .map_or("Choose one", |entry| entry.text.as_str())
        } else {
            "Other\u{2026}"
        };
        let mut picked = None;
        g.row(title, &model_note(about, &listing), |ui| {
            picked = widgets::dropdown(ui, &theme, title, shown, 240.0, &entries);
        });
        let path = ["providers", name, "model"];
        match picked.map(|index| choices[index].0.clone()) {
            Some(Pick::Other) => {
                self.typing[slot as usize] = Typing::Begins;
                *self.model_field(slot) = current.to_string();
            }
            Some(Pick::Own) => {
                self.typing[slot as usize] = Typing::No;
                if !current.is_empty() {
                    self.set(&path, Change::Remove);
                }
            }
            Some(Pick::Id(id)) => {
                self.typing[slot as usize] = Typing::No;
                if id != current {
                    self.set(&path, Change::Text(id));
                }
            }
            Some(Pick::Nothing) | None => {}
        }
        let typing = self.typing[slot as usize];
        if typing == Typing::No {
            return;
        }
        let title = match slot {
            Slot::Main => "Model ID",
            Slot::Quick => "Its model ID",
        };
        g.row(title, "As the provider writes it.", |ui| {
            let field = widgets::field(ui, self.model_field(slot), "", 230.0);
            if typing == Typing::Begins {
                field.request_focus();
                self.typing[slot as usize] = Typing::Yes;
                return;
            }
            if !field.lost_focus() {
                return;
            }
            self.typing[slot as usize] = Typing::No;
            let wanted = self.model_field(slot).trim().to_string();
            if !wanted.is_empty() && wanted != current {
                self.set(&path, Change::Text(wanted));
            }
        });
    }

    fn model_field(&mut self, slot: Slot) -> &mut String {
        match slot {
            Slot::Main => &mut self.form.model,
            Slot::Quick => &mut self.form.quick_model,
        }
    }

    fn effort_row(
        &mut self,
        g: &mut Group<'_>,
        name: &str,
        provider: &ProviderConfig,
        current: Option<&str>,
    ) {
        let theme = self.theme.clone();
        let current = current.unwrap_or_default();
        let levels = match self.listing(provider) {
            Listing::Ready(models) => models
                .iter()
                .find(|model| model.id == model_of(provider).0)
                .map(|model| model.efforts.clone())
                .unwrap_or_default(),
            _ => Vec::new(),
        };
        let choices = effort_entries(&levels, current);
        let entries: Vec<Entry> = choices.iter().map(|(_, entry)| entry.clone()).collect();
        g.row(
            "Effort",
            "How long the model thinks before it acts. Lower answers sooner.",
            |ui| {
                let shown = entries
                    .iter()
                    .find(|entry| entry.selected)
                    .map_or(current, |entry| entry.text.as_str());
                let picked = widgets::dropdown(ui, &theme, "Effort", shown, 240.0, &entries);
                if let Some(index) = picked
                    && choices[index].0 != current
                {
                    let key = choices[index].0.clone();
                    let change = if key.is_empty() {
                        Change::Remove
                    } else {
                        Change::Text(key)
                    };
                    self.set(&["providers", name, "effort"], change);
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
                    let current = config.agent.confirm_timeout_s;
                    let shown = WAITS
                        .iter()
                        .find(|(seconds, _)| *seconds == current)
                        .map_or_else(
                            || format!("{current} seconds"),
                            |(_, label)| (*label).to_string(),
                        );
                    let entries: Vec<Entry> = WAITS
                        .iter()
                        .map(|(seconds, label)| Entry::new(*label, "", *seconds == current))
                        .collect();
                    let picked = widgets::dropdown(
                        ui,
                        &theme,
                        "Wait for an answer",
                        &shown,
                        240.0,
                        &entries,
                    )
                    .and_then(|index| WAITS.get(index).map(|(seconds, _)| *seconds));
                    if let Some(seconds) = picked
                        && seconds != current
                    {
                        self.set(
                            &["agent", "confirm_timeout_s"],
                            Change::Number(seconds as f64),
                        );
                    }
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

        self.updates(ui, shared);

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
                        widgets::tag(ui, &theme, color, word);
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

    /// Newer versions of Gesit and the AI apps. Nothing is asked before the
    /// user presses the button.
    fn updates(&mut self, ui: &mut Ui, shared: &Shared) {
        let theme = self.theme.clone();
        widgets::section(ui, &theme, "Updates");
        let news = shared.news.as_deref();
        let note = match news {
            None => "Looks only when you press this. It asks GitHub for the newest Gesit and the makers of your AI apps for theirs, and installs nothing.".to_string(),
            Some(news) => update::verdict(&news.gesit),
        };
        let mut open = None;
        let mut copy = None;
        widgets::group(ui, &theme, |g| {
            let title = format!("Gesit {}", update::CURRENT);
            g.row(&title, &note, |ui| {
                ui.add_enabled_ui(!shared.looking, |ui| {
                    let label = if shared.looking {
                        "Checking\u{2026}"
                    } else {
                        "Check for updates"
                    };
                    if widgets::button(ui, &theme, Kind::Plain, label).clicked() {
                        self.shared.lock().unwrap().looking = true;
                        self.copied = None;
                        self.send(Job::Updates);
                    }
                });
            });
            let Some(news) = news else { return };
            if let Ok(release) = &news.gesit
                && release.is_newer()
            {
                let note = match &release.file {
                    Some(file) => format!("The file for this computer is {file}."),
                    None => "Pick the file for this computer there.".to_string(),
                };
                g.row("Get it", &note, |ui| {
                    let label = "Open the download page";
                    if widgets::button(ui, &theme, Kind::Primary, label).clicked() {
                        open = Some(release.page.clone());
                    }
                });
            }
            for app in &news.apps {
                // Where nobody can say what is newest, the app itself can.
                if !app.behind() && app.newest != update::Found::Nowhere {
                    g.fact(&app.line(), "", |_| {});
                    continue;
                }
                g.command(&app.line(), "To update it, run:", app.update, |ui| {
                    let label = if self.copied.as_deref() == Some(app.update) {
                        "Copied"
                    } else {
                        "Copy"
                    };
                    if widgets::button(ui, &theme, Kind::Plain, label).clicked() {
                        copy = Some(app.update);
                    }
                });
            }
        });
        if let Some(page) = open
            && let Err(e) = open_path(Path::new(&page))
        {
            self.notice = Some(sentence(&format!("{e:#}")));
        }
        if let Some(command) = copy {
            ui.ctx().copy_text(command.to_string());
            self.copied = Some(command.to_string());
        }
    }
}

/// A download under way, for a row's control column.
fn fetch_progress(ui: &mut Ui, theme: &Theme, done: u64, total: u64) {
    let fraction = if total > 0 {
        (done as f32 / total as f32).min(1.0)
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
        let mut shared = self.shared.lock().unwrap().clone();
        if let Some(state) = &self.made_up {
            shared.state = Some(state.clone());
        }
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
            if window.pictures.is_some() {
                // A strong computer that does not exist, so that the larger
                // models can be pictured on one that cannot run them.
                window.machine = Machine::pictured();
                let (found, connected) = pictured_browsers();
                let mut shared = window.shared.lock().unwrap();
                shared.browsers = Some(Arc::new(found));
                shared.connected = connected;
                drop(shared);
                window.asked_browsers = true;
                window.page = shots()[0].page;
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
        assert!(gpu_note(Engine::FunAsr).0 && !gpu_note(Engine::System).0);
        assert!(!gpu_note(Engine::Endpoint).0);
        assert!(gpu_note(Engine::Large).0);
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
        let strong = Machine::pictured();
        for engine in [
            Engine::Parakeet,
            Engine::Qwen,
            Engine::FunAsr,
            Engine::Endpoint,
            Engine::Large,
        ] {
            assert!(engines(&strong).any(|(offered, ..)| *offered == engine));
        }
        // The one Gesit starts with is the first, and the system's own is
        // there only where there is one.
        assert_eq!(
            ENGINES[0].0,
            Config::parse(config::EXAMPLE).unwrap().voice.engine()
        );
        let system = engines(&strong).any(|(engine, ..)| *engine == Engine::System);
        assert_eq!(system, !cfg!(target_os = "linux"));
        // A computer the larger models do not fit is not shown them at all.
        let mut weak = strong;
        weak.cards = vec![hardware::Card::new("Intel(R) Iris(R) Xe Graphics", None)];
        assert!(!engines(&weak).any(|(engine, ..)| *engine == Engine::Large));
        assert_eq!(
            engines(&weak).count() + 1,
            engines(&Machine::pictured()).count()
        );
        assert!(LANGUAGES.iter().any(|(code, _)| *code == "id"));
    }

    fn apps(installed: &[&str]) -> Vec<catalog::Seen> {
        catalog::apps()
            .into_iter()
            .map(|app| catalog::Seen {
                app,
                installed: installed.contains(&app.name),
                version: installed.contains(&app.name).then(|| "1.2.3".to_string()),
            })
            .collect()
    }

    fn config(text: &str) -> Config {
        Config::parse(text).unwrap()
    }

    const CLAUDE: &str =
        "provider = \"claude-code\"\n[providers.claude-code]\nkind = \"claude-code\"\n";

    #[test]
    fn only_what_can_be_used_can_be_chosen_as_provider() {
        let config = config(CLAUDE);
        let entries = provider_entries(&config, &apps(&["Claude Code", "Codex"]));
        assert_eq!(entries[0].0, Choice::Table("claude-code".into()));
        assert_eq!(entries[0].1.text, "Claude Code 1.2.3");
        assert!(entries[0].1.selected && entries[0].1.note.is_empty());
        assert!(matches!(entries[1].0, Choice::App(app) if app.name == "Codex"));
        for api in Api::ALL {
            assert!(
                entries
                    .iter()
                    .any(|(choice, _)| *choice == Choice::Add(api))
            );
        }
        for (choice, entry) in &entries {
            assert_eq!(*choice == Choice::Nothing, !entry.enabled, "{entry:?}");
        }
        let off: Vec<&Entry> = entries
            .iter()
            .map(|(_, entry)| entry)
            .filter(|entry| !entry.enabled)
            .collect();
        assert_eq!(off.len(), 2);
        for entry in off {
            assert!(entry.note.contains("Not installed"), "{entry:?}");
            assert!(entry.note.contains("https://"), "{entry:?}");
        }
        assert_eq!(provider_shown(&config, &entries), "Claude Code 1.2.3");
    }

    #[test]
    fn an_app_in_use_that_is_gone_is_named_as_gone() {
        let config = config(CLAUDE);
        let entries = provider_entries(&config, &apps(&[]));
        assert!(!entries.iter().any(|(_, entry)| entry.selected));
        assert_eq!(
            provider_shown(&config, &entries),
            "Claude Code (not installed)"
        );
    }

    #[test]
    fn a_provider_of_gesit_cloud_is_not_offered_any_more() {
        let hosted = "[providers.gesit-cloud]\nkind = \"gesit-cloud\"\n";
        for text in [
            format!("{CLAUDE}{hosted}"),
            format!("provider = \"gesit-cloud\"\n{hosted}[providers.a]\nkind = \"claude-code\"\n"),
        ] {
            let config = config(&text);
            let entries = provider_entries(&config, &apps(&["Claude Code"]));
            let cloud = Choice::Table("gesit-cloud".into());
            assert!(!entries.iter().any(|(choice, _)| *choice == cloud));
            assert!(entries.iter().any(|(_, entry)| entry.selected));
        }
    }

    #[test]
    fn two_settings_for_one_app_are_told_apart() {
        let text =
            format!("{CLAUDE}[providers.quick]\nkind = \"claude-code\"\nmodel = \"haiku\"\n");
        let entries = provider_entries(&config(&text), &apps(&["Claude Code"]));
        assert!(entries[0].1.note.contains("claude-code"));
        assert!(entries[1].1.note.contains("quick"));
        assert!(entries[0].1.selected && !entries[1].1.selected);
    }

    #[test]
    fn a_service_is_online_or_on_this_computer() {
        let text = "provider = \"a\"\n[providers.a]\nkind = \"openai\"\nbase_url = \"https://api.example.com/v1\"\nmodel = \"m\"\n[providers.b]\nkind = \"openai\"\nbase_url = \"http://127.0.0.1:11434/v1\"\nmodel = \"m\"\n";
        let config = config(text);
        assert_eq!(Api::of(&config.providers["a"]), Some(Api::OpenAi));
        assert_eq!(Api::of(&config.providers["b"]), Some(Api::Local));
        let entries = provider_entries(&config, &apps(&[]));
        assert_eq!(provider_shown(&config, &entries), Api::OpenAi.label());
        // Neither is offered a second time.
        let adds: Vec<&Choice> = entries
            .iter()
            .map(|(choice, _)| choice)
            .filter(|choice| matches!(choice, Choice::Add(_)))
            .collect();
        assert_eq!(adds, [&Choice::Add(Api::Claude)]);
    }

    #[test]
    fn what_the_window_adds_is_a_valid_provider() {
        for api in Api::ALL {
            let (name, rows) = api.table();
            let mut text = format!("provider = \"{name}\"\n[providers.{name}]\n");
            for (key, value) in rows {
                text.push_str(&format!("{key} = \"{value}\"\n"));
            }
            assert_eq!(Api::of(config(&text).active_provider()), Some(api));
        }
        let config = config(CLAUDE);
        assert_eq!(free_name(&config, "openai"), "openai");
        assert_eq!(free_name(&config, "claude-code"), "claude-code-2");
    }

    fn ready(ids: &[&str]) -> Listing {
        let models = ids.iter().map(|id| catalog::Model {
            id: (*id).to_string(),
            name: (*id).to_string(),
            efforts: Vec::new(),
        });
        Listing::Ready(Arc::new(models.collect()))
    }

    fn picks(entries: &[(Pick, Entry)]) -> Vec<&Pick> {
        entries.iter().map(|(pick, _)| pick).collect()
    }

    #[test]
    fn any_model_can_still_be_typed() {
        for listing in [ready(&["a"]), Listing::Asking, Listing::Failed("no".into())] {
            for optional in [true, false] {
                let entries = model_entries(&listing, "a", optional);
                assert_eq!(entries.last().unwrap().0, Pick::Other);
                assert_eq!(entries[0].0 == Pick::Own, optional);
                let chosen: Vec<&Entry> = entries
                    .iter()
                    .map(|(_, entry)| entry)
                    .filter(|entry| entry.selected)
                    .collect();
                assert_eq!(chosen.len(), 1, "{listing:?}");
                assert_eq!(chosen[0].text, "a");
            }
        }
    }

    #[test]
    fn a_model_that_is_not_listed_shows_as_chosen() {
        let entries = model_entries(&ready(&["a", "b"]), "mine", false);
        let id = |id: &str| Pick::Id(id.to_string());
        assert_eq!(
            picks(&entries),
            [&id("mine"), &id("a"), &id("b"), &Pick::Other]
        );
        assert!(entries[0].1.selected);
        let none = model_entries(&ready(&["a"]), "", false);
        assert!(!none.iter().any(|(_, entry)| entry.selected));
        let own = model_entries(&ready(&["a"]), "", true);
        assert!(own[0].1.selected && own[0].0 == Pick::Own);
    }

    #[test]
    fn a_list_that_cannot_be_read_says_why() {
        let failed = Listing::Failed("OPENAI_API_KEY is not set".into());
        let note = model_note("About.", &failed);
        assert!(note.contains("OPENAI_API_KEY is not set."), "{note}");
        assert_eq!(model_note("About.", &ready(&["a"])), "About.");
    }

    #[test]
    fn effort_offers_what_the_model_has() {
        let keys = |entries: &[(String, Entry)]| -> Vec<String> {
            entries.iter().map(|(key, _)| key.clone()).collect()
        };
        assert_eq!(effort_entries(&[], "").len(), EFFORTS.len());
        let levels = ["low".to_string(), "ultra".to_string()];
        let entries = effort_entries(&levels, "max");
        // The one in the settings stays, also when the model lacks it.
        assert_eq!(keys(&entries), ["", "low", "ultra", "max"]);
        assert_eq!(entries[2].1.text, "Ultra");
        assert!(entries[3].1.selected);
    }

    #[test]
    fn no_engine_is_praised_over_another() {
        for (engine, _, note) in &ENGINES {
            let said = note.to_lowercase();
            for claim in ["faster", "accurate", "better", "best", "strong"] {
                assert!(!said.contains(claim), "{engine:?}: {said}");
            }
        }
    }

    #[test]
    fn the_header_says_how_far_the_speech_model_is() {
        let mut first = running("listening");
        first.state.as_mut().unwrap().fetching = Some((90_000_000, 450_000_000));
        let head = headline(&first);
        assert_eq!(head.title, "Getting its speech model");
        assert!(
            head.detail.starts_with("90 MB of 450 MB"),
            "{}",
            head.detail
        );
    }
}

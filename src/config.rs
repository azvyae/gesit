//! Configuration: `~/.config/gesit/config.toml`. Every key has a default, so
//! a config with only a provider is complete.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::OnceLock;

use anyhow::{Context, Result, bail};
use serde::Deserialize;

pub const EXAMPLE: &str = include_str!("../config.example.toml");

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Name of the `[providers.<name>]` table that drives the agent.
    pub provider: String,
    /// Name of the `[providers.<name>]` table for what has to be quick and
    /// needs no screen: translating, wording a reply in a meeting, notes.
    /// Left out: the same as `provider`.
    #[serde(default)]
    pub quick_provider: Option<String>,
    #[serde(default)]
    pub providers: BTreeMap<String, ProviderConfig>,
    #[serde(default)]
    pub screen: Screen,
    #[serde(default)]
    pub agent: Agent,
    #[serde(default)]
    pub voice: Voice,
    #[serde(default)]
    pub camera: Camera,
    #[serde(default)]
    pub app: App,
    #[serde(default)]
    pub hearing: Hearing,
    #[serde(default)]
    pub memory: Remembering,
    #[serde(default)]
    pub router: Routing,
    /// Write what was heard, what the model wrote and every action to the
    /// log. For finding out why a request went wrong; off otherwise, because
    /// the log is then a record of what the user said.
    #[serde(default)]
    pub debug: bool,
    /// What an older file held of Gesit Cloud, which has ended: see
    /// [`leave_cloud`].
    #[serde(skip)]
    pub ended: Ended,
    /// A larger model the file names that this computer cannot run: see
    /// [`Config::fit_to`].
    #[serde(skip)]
    pub unfit: Unfit,
    /// `read_memory` of each `[providers.<name>]` table that has it: whether
    /// the memory notes of that harness are read (`Config::reads_memory`).
    #[serde(skip)]
    pub read_memory: BTreeMap<String, bool>,
}

/// The larger models a settings file names where they do not fit
/// (`hardware::fits`): the file loads, the default of each kind is used,
/// and these say why, in words, to be told once.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Unfit {
    /// The speech model: Parakeet listens instead.
    pub voice: Option<String>,
    /// The decision model: d1-omni-600M decides instead.
    pub router: Option<String>,
}

/// What a settings file written for Gesit Cloud, a paid service that has
/// ended, was read as. Such a file loads: what it asked of the service is
/// turned off, and its keys are left alone.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ended {
    /// `router.kind` was "remote": it is off now.
    pub router: bool,
    /// Gesit Cloud was the AI: this provider of the file does that now.
    pub provider: Option<String>,
    /// That provider had to be added: the file had no other.
    pub added: Option<&'static str>,
    /// The quick provider was Gesit Cloud and was left out.
    pub quick: bool,
    /// Keys that mean nothing any more, as the file writes them.
    pub leftovers: Vec<String>,
}

impl Ended {
    /// Something the user used is gone, which the file has to be told.
    pub fn changed(&self) -> bool {
        self.router || self.provider.is_some() || self.quick
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum ProviderConfig {
    /// The Claude API (Messages).
    Anthropic {
        #[serde(default = "default_anthropic_url")]
        base_url: String,
        model: String,
        #[serde(default = "default_anthropic_key_env")]
        api_key_env: String,
        /// `low`, `medium`, `high`, `xhigh` or `max`. Lower is faster.
        #[serde(default)]
        effort: Option<String>,
        /// `fast` for fast mode on models that have it (costs more).
        #[serde(default)]
        speed: Option<String>,
        #[serde(default = "default_max_tokens")]
        max_tokens: u32,
        /// Let the API retry a declined request on another model.
        #[serde(default = "yes")]
        refusal_fallback: bool,
    },
    /// Any OpenAI-compatible chat completions endpoint: hosted or local.
    Openai {
        base_url: String,
        model: String,
        #[serde(default)]
        api_key_env: Option<String>,
        /// Extra request fields, merged into the body as they are.
        #[serde(default)]
        extra: BTreeMap<String, toml::Value>,
    },
    /// A persistent Claude Code session (uses your Claude Code sign-in).
    ClaudeCode {
        #[serde(default = "default_claude_bin")]
        bin: String,
        #[serde(default)]
        model: Option<String>,
        #[serde(default)]
        effort: Option<String>,
        #[serde(default)]
        extra_args: Vec<String>,
    },
    /// Any command that reads a prompt and prints the reply. One process per
    /// turn, so this is the slowest kind.
    Command {
        /// Program and arguments. `{prompt}` is replaced by the prompt and
        /// `{image}` by the path of the newest screenshot. Without `{prompt}`
        /// the prompt is written to the command's standard input.
        command: Vec<String>,
    },
    /// An agent on this computer that does the thinking by itself, with its
    /// own sign-in, and reaches the desktop through Gesit's tool.
    Harness {
        /// `codex`, `opencode` or `agy`; any name together with `command`.
        cli: String,
        /// Where the program is, when it is not found by its name.
        #[serde(default)]
        bin: Option<String>,
        /// Starts another agent that speaks the Agent Client Protocol.
        #[serde(default)]
        command: Vec<String>,
        /// Empty for the agent's own choice.
        #[serde(default)]
        model: Option<String>,
        #[serde(default)]
        effort: Option<String>,
    },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Screen {
    /// False to never look at or control the screen: requests are answered
    /// from text, files and the camera only.
    pub enabled: bool,
    /// Long edge of the screenshots the model sees, in pixels. Smaller is
    /// faster; larger reads small text better.
    pub max_edge: u32,
    pub jpeg_quality: u8,
    /// The most frames a second the desktop is asked for (Linux). 0 for as
    /// many as it draws.
    pub max_fps: u32,
}

impl Default for Screen {
    fn default() -> Self {
        Self {
            enabled: true,
            max_edge: 1280,
            jpeg_quality: 70,
            max_fps: 30,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Agent {
    /// Model turns allowed per task.
    pub max_steps: u32,
    /// `ask` pauses on risky actions; `auto` runs them. What an AI app does
    /// through `gesit mcp` is asked about either way.
    pub autonomy: Autonomy,
    /// Screenshots kept in the conversation when older ones are dropped.
    pub history_frames: usize,
    /// How many pile up before that happens, all the older ones at once: each
    /// time it does, the model's prompt cache starts over. Left out: three
    /// times `history_frames`. Never fewer than four more than it.
    pub history_most_frames: Option<usize>,
    /// The screen counts as settled after this long without a change.
    pub settle_quiet_ms: u64,
    /// Stop waiting for a settled screen after this long.
    pub settle_max_ms: u64,
    /// How long to wait on a screen that was moving before Gesit acted, as a
    /// game or a video does: it will not settle.
    pub settle_moving_ms: u64,
    /// Pause between typed characters.
    pub type_delay_ms: u64,
    /// How long an approval request waits before it counts as denied.
    pub confirm_timeout_s: u64,
}

impl Default for Agent {
    fn default() -> Self {
        Self {
            max_steps: 30,
            autonomy: Autonomy::Ask,
            history_frames: 4,
            history_most_frames: None,
            settle_quiet_ms: 150,
            settle_max_ms: 1500,
            settle_moving_ms: 120,
            type_delay_ms: 2,
            confirm_timeout_s: 60,
        }
    }
}

impl Agent {
    /// The number of screenshots at which the older ones are dropped.
    pub fn most_frames(&self) -> usize {
        self.history_most_frames
            .unwrap_or(self.history_frames.saturating_mul(3))
            .max(self.history_frames.saturating_add(4))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Autonomy {
    Ask,
    Auto,
}

/// Which speech-to-text engine `voice.engine` asks for.
#[derive(Debug, Clone, Copy, PartialEq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EngineChoice {
    /// The endpoint when `stt_base_url` is set, Parakeet otherwise. This is
    /// what configs written before there was a choice mean.
    #[default]
    Auto,
    Parakeet,
    Qwen,
    #[serde(rename = "fun-asr", alias = "funasr")]
    FunAsr,
    System,
    Endpoint,
    /// One of the larger models (`large.rs`), in `large_model`.
    Large,
    /// Engines Gesit had until 0.3. A config that still names one loads, and
    /// Parakeet takes its place: see [`Voice::retired`].
    Whisper,
    Cohere,
}

/// Which Qwen3-ASR model runs when that engine is chosen.
#[derive(Debug, Clone, Copy, PartialEq, Default, Deserialize)]
pub enum QwenSize {
    /// 0.6B: a gigabyte, and quick enough to talk to.
    #[default]
    #[serde(rename = "0.6b", alias = "0.6B", alias = "0.6")]
    Small,
    /// 1.7B: more accurate, about twice the wait and 3 GB of memory.
    #[serde(rename = "1.7b", alias = "1.7B", alias = "1.7")]
    Large,
}

impl QwenSize {
    pub const ALL: [QwenSize; 2] = [QwenSize::Small, QwenSize::Large];

    pub fn key(self) -> &'static str {
        match self {
            QwenSize::Small => "0.6b",
            QwenSize::Large => "1.7b",
        }
    }
}

/// Which larger speech model the `large` engine runs. Offered only where it
/// fits (`large::fits`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub enum LargeAsr {
    /// Microsoft's VibeVoice-ASR, 8.3B.
    #[default]
    #[serde(rename = "vibevoice-asr")]
    VibeVoice,
    /// Qwen3-Omni 30B-A3B Instruct, which also transcribes.
    #[serde(rename = "qwen3-omni-30b")]
    QwenOmni,
}

impl LargeAsr {
    pub const ALL: [LargeAsr; 2] = [LargeAsr::VibeVoice, LargeAsr::QwenOmni];

    pub fn key(self) -> &'static str {
        match self {
            LargeAsr::VibeVoice => "vibevoice-asr",
            LargeAsr::QwenOmni => "qwen3-omni-30b",
        }
    }
}

/// The speech-to-text engine in use, once `auto` is resolved.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Engine {
    /// Parakeet Unified English, through a CrispASR server Gesit runs on
    /// this machine.
    Parakeet,
    /// Qwen3-ASR, through a llama.cpp server Gesit runs on this machine.
    Qwen,
    /// Fun-ASR, through the same kind of server as Parakeet.
    FunAsr,
    /// The speech recognition of Windows or macOS.
    System,
    /// An OpenAI-compatible speech-to-text endpoint.
    Endpoint,
    /// A larger model through llama.cpp's server, where it fits.
    Large,
}

impl Engine {
    pub fn key(self) -> &'static str {
        match self {
            Engine::Parakeet => "parakeet",
            Engine::Qwen => "qwen",
            Engine::FunAsr => "fun-asr",
            Engine::System => "system",
            Engine::Endpoint => "endpoint",
            Engine::Large => "large",
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Voice {
    /// Listen from the moment Gesit starts.
    pub listen_on_start: bool,
    /// `parakeet`, `qwen`, `fun-asr`, `system`, `endpoint` or `large`. Left out: see
    /// [`EngineChoice::Auto`].
    pub engine: EngineChoice,
    /// Which Qwen3-ASR model the `qwen` engine runs: `0.6b` or `1.7b`.
    pub qwen_model: QwenSize,
    /// Which model the `large` engine runs: `vibevoice-asr` or
    /// `qwen3-omni-30b`. Used only where the computer can run it.
    pub large_model: LargeAsr,
    /// The Whisper model of Gesit until 0.3. Read so that such a config still
    /// loads; that it is there says the config is from then.
    #[serde(rename = "model")]
    pub old_model: Option<serde::de::IgnoredAny>,
    /// The Cohere Transcribe model of then.
    #[serde(rename = "cohere_model")]
    pub _old_cohere_model: serde::de::IgnoredAny,
    /// A word every request must open with, e.g. `computer`. Empty: act on
    /// everything that is said.
    pub wake_word: String,
    /// Names and terms the speech model should expect, on top of the names
    /// of the installed applications: people, projects, commands.
    pub vocabulary: String,
    /// Send speech to an OpenAI-compatible speech-to-text endpoint instead
    /// of transcribing it here, e.g. `https://api.openai.com/v1`.
    pub stt_base_url: Option<String>,
    pub stt_model: String,
    pub stt_api_key_env: Option<String>,
    /// The languages the user speaks, as ISO 639-1 codes separated by
    /// commas: `"en"`, or `"en,id"`. One is used as it is, several limit
    /// what the model may detect, none lets it detect any language.
    /// Qwen3-ASR keeps to them. Parakeet knows English only.
    pub language: String,
    /// Silence that ends an utterance.
    pub silence_ms: u64,
    /// Silence after which transcription and the model start speculatively,
    /// before the utterance is known to be over.
    pub speculate_ms: u64,
    pub speculate: bool,
    /// `fast` waits for shorter silences than the two above.
    pub pace: Pace,
    /// Microphone level, 0 to 1, above which sound counts as speech.
    pub threshold: f32,
    /// Which microphone to listen to, by the name the system gives it.
    /// Empty: whatever the system's default input is, also when that
    /// changes.
    pub microphone: String,
    /// Run the speech model on the graphics card, through the Vulkan build
    /// of the engine's server (Metal on a Mac).
    pub gpu: bool,
    /// Which graphics card, counted from 0, when there are several. Parakeet
    /// and Fun-ASR take it; Qwen3-ASR's server chooses for itself.
    pub gpu_device: u32,
    /// Take what the computer plays out of what the microphone hears, so
    /// that a video or music does not pass for speech. Off: the system's own
    /// sound processing does that work. Where the computer cannot be heard
    /// this does nothing.
    pub echo_cancel: bool,
    /// What tells speech from other sound: `level`, or `neural` for a small
    /// model that knows a voice from a noise (`sense.rs`).
    pub detector: Detector,
    /// Ask a small model at the short pause whether the user has finished,
    /// and end there or wait longer. Needs `speculate`, whose pause it is.
    pub smart_turn: bool,
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            listen_on_start: true,
            engine: EngineChoice::Auto,
            qwen_model: QwenSize::Small,
            large_model: LargeAsr::VibeVoice,
            old_model: None,
            _old_cohere_model: serde::de::IgnoredAny,
            wake_word: String::new(),
            vocabulary: String::new(),
            stt_base_url: None,
            stt_model: "whisper-1".into(),
            stt_api_key_env: None,
            language: String::new(),
            silence_ms: 700,
            speculate_ms: 250,
            speculate: true,
            pace: Pace::Normal,
            threshold: 0.015,
            microphone: String::new(),
            gpu: false,
            gpu_device: 0,
            echo_cancel: false,
            detector: Detector::Level,
            smart_turn: false,
        }
    }
}

impl Voice {
    pub fn engine(&self) -> Engine {
        match self.engine {
            EngineChoice::Qwen => Engine::Qwen,
            EngineChoice::FunAsr => Engine::FunAsr,
            EngineChoice::System => Engine::System,
            EngineChoice::Endpoint => Engine::Endpoint,
            EngineChoice::Large => Engine::Large,
            EngineChoice::Auto if self.stt_base_url.is_some() => Engine::Endpoint,
            EngineChoice::Parakeet
            | EngineChoice::Whisper
            | EngineChoice::Cohere
            | EngineChoice::Auto => Engine::Parakeet,
        }
    }

    /// The engine this config was written for, when Gesit no longer has it
    /// and Parakeet listens in its place.
    pub fn retired(&self) -> Option<&'static str> {
        match self.engine {
            EngineChoice::Whisper => Some("Whisper"),
            EngineChoice::Cohere => Some("Cohere Transcribe"),
            // Without an engine named, Whisper was the one.
            EngineChoice::Auto if self.stt_base_url.is_none() && self.old_model.is_some() => {
                Some("Whisper")
            }
            _ => None,
        }
    }

    /// The languages in `language`, in the order written.
    pub fn languages(&self) -> Vec<String> {
        languages(&self.language)
    }

    /// The language to name to an engine that takes one or none: the one
    /// in the settings, or nothing when there are none or several.
    pub fn one_language(&self) -> String {
        let mut all = self.languages();
        if all.len() == 1 {
            all.remove(0)
        } else {
            String::new()
        }
    }
}

/// Splits a list of language codes written with commas or spaces, lower
/// case, each code once.
pub fn languages(list: &str) -> Vec<String> {
    let mut codes: Vec<String> = Vec::new();
    for code in list.split([',', ' ', ';']) {
        let code = code.trim().to_ascii_lowercase();
        if !code.is_empty() && !codes.contains(&code) {
            codes.push(code);
        }
    }
    codes
}

/// What tells speech from other sound.
#[derive(Debug, Clone, Copy, PartialEq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Detector {
    /// How much louder it is than the room.
    #[default]
    Level,
    /// A model that knows a voice.
    Neural,
}

/// How soon what was said counts as said.
#[derive(Debug, Clone, Copy, PartialEq, Default, Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Pace {
    /// After the silences in the settings.
    #[default]
    Normal,
    /// After much shorter ones.
    Fast,
}

impl Pace {
    pub fn key(self) -> &'static str {
        match self {
            Pace::Normal => "normal",
            Pace::Fast => "fast",
        }
    }
}

/// Where the on-screen bar sits.
#[derive(Debug, Clone, Copy, PartialEq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Edge {
    #[default]
    Bottom,
    Top,
}

/// How the on-screen bar looks.
#[derive(Debug, Clone, Copy, PartialEq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    /// A plain dark capsule with one small light: nothing glows.
    #[default]
    Quiet,
    /// The same, light, for a light desktop.
    Paper,
    /// Flowing colour and a glow around the bar.
    Aurora,
}

impl Theme {
    pub const ALL: [Theme; 3] = [Theme::Quiet, Theme::Paper, Theme::Aurora];

    pub fn key(self) -> &'static str {
        match self {
            Theme::Quiet => "quiet",
            Theme::Paper => "paper",
            Theme::Aurora => "aurora",
        }
    }
}

/// How Gesit helps the user answer in a meeting.
#[derive(Debug, Clone, Copy, PartialEq, Default, Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Replies {
    /// Words what the user could answer, whenever the talk turns to them,
    /// and puts what they say in their own language into the meeting's.
    #[default]
    Suggest,
    /// Only puts what the user says or types into the meeting's language.
    Translate,
    /// Neither: only what the user types is put into words.
    Off,
}

impl Replies {
    pub const ALL: [Replies; 3] = [Replies::Suggest, Replies::Translate, Replies::Off];

    pub fn key(self) -> &'static str {
        match self {
            Replies::Suggest => "suggest",
            Replies::Translate => "translate",
            Replies::Off => "off",
        }
    }
}

/// What Gesit hears besides requests, and what it does with it.
#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Hearing {
    /// Also listen to what the computer plays: a call, a video, a meeting.
    pub computer: bool,
    /// Show what is heard on the bar, as captions.
    pub captions: bool,
    /// Translate captions into this language, written as a name or a code:
    /// `"English"`, `"id"`. Empty: show what was said as it was said. In a
    /// meeting it is also the language the user is told what a reply means.
    pub translate: String,
    /// The language meetings are held in: replies are worded in it.
    pub meeting_language: String,
    /// How Gesit helps the user answer in a meeting.
    pub reply: Replies,
    /// Show the conversation in the panel as it goes.
    pub transcript: bool,
    /// Keep the panel above the other windows.
    pub panel_on_top: bool,
}

impl Default for Hearing {
    fn default() -> Self {
        Self {
            computer: false,
            captions: false,
            translate: String::new(),
            meeting_language: "English".into(),
            reply: Replies::Suggest,
            transcript: true,
            panel_on_top: true,
        }
    }
}

/// What Gesit keeps between requests.
#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Remembering {
    /// Let the model write down what it learns about the user.
    pub learn: bool,
    /// Before 0.7: also read what Claude Code remembers. Still read, as the
    /// default of `read_memory` for every provider.
    pub shared: Option<bool>,
}

impl Default for Remembering {
    fn default() -> Self {
        Self {
            learn: true,
            shared: None,
        }
    }
}

/// What decides, before the model is asked, what is to become of something
/// that was said (`route.rs`).
#[derive(Debug, Clone, Copy, PartialEq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RouterKind {
    /// Nothing: everything said is a request to the model.
    #[default]
    Off,
    /// A small model on this machine.
    Local,
    /// An embedding model on this machine that compares the sound of what
    /// was said with the commands at hand (`embed.rs`).
    Embed,
}

impl RouterKind {
    /// How the settings file writes it.
    pub fn key(self) -> &'static str {
        match self {
            RouterKind::Off => "off",
            RouterKind::Local => "local",
            RouterKind::Embed => "embed",
        }
    }
}

/// The step between hearing something and starting on it. Experimental.
#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Routing {
    pub kind: RouterKind,
    /// How sure the local router has to be, 0 to 1. Below it the model
    /// decides, as it does without a router. The embedder has limits of its
    /// own.
    pub threshold: f32,
    /// How long it may take. After that the model decides.
    pub timeout_ms: u64,
    /// The local router's model: `d1-omni-600m`, where it fits `d1-omni-2b`
    /// or `d1-3b` (`route::Decider`), or the path of a `.gguf`.
    pub model: String,
    /// Run it on the graphics card. The embedder too.
    pub gpu: bool,
    /// The embedding model of `kind = "embed"`: one of `embed::NAMES`.
    pub embedder: String,
}

impl Default for Routing {
    fn default() -> Self {
        Self {
            kind: RouterKind::Off,
            threshold: 0.8,
            timeout_ms: 800,
            model: crate::route::MODEL_NAME.into(),
            gpu: false,
            embedder: crate::embed::DEFAULT.into(),
        }
    }
}

/// How Gesit shows itself on the desktop.
#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct App {
    /// What the assistant is called: the name it gives itself, and the one
    /// it answers to in a meeting.
    pub name: String,
    /// The look of the on-screen bar.
    pub theme: Theme,
    /// Closing the settings window leaves Gesit running in the tray. False:
    /// closing the window quits Gesit.
    pub close_to_tray: bool,
    /// Show what Gesit hears and does in a small bar at the edge of the
    /// screen. False: desktop notifications instead.
    pub overlay: bool,
    pub overlay_position: Edge,
}

impl Default for App {
    fn default() -> Self {
        Self {
            name: "Gesit".into(),
            theme: Theme::default(),
            close_to_tray: true,
            overlay: true,
            overlay_position: Edge::Bottom,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Camera {
    pub device: String,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            device: "/dev/video0".into(),
        }
    }
}

fn default_anthropic_url() -> String {
    "https://api.anthropic.com".into()
}
fn default_anthropic_key_env() -> String {
    "ANTHROPIC_API_KEY".into()
}
fn default_claude_bin() -> String {
    "claude".into()
}
fn default_max_tokens() -> u32 {
    16000
}
fn yes() -> bool {
    true
}

/// The user's home directory.
pub fn home() -> PathBuf {
    let name = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    PathBuf::from(std::env::var_os(name).unwrap_or_default())
}

/// The user's login name, for things that are one per user.
pub fn user() -> String {
    let name = if cfg!(windows) { "USERNAME" } else { "USER" };
    let user: String = std::env::var(name)
        .unwrap_or_default()
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '.'))
        .collect();
    if user.is_empty() { "user".into() } else { user }
}

/// A directory of the user's: the one `var` names, else the system's own
/// place for it. Linux and macOS share the XDG layout (`~/.config`,
/// `~/.local/share`); Windows keeps settings under `%APPDATA%` and the rest
/// under `%LOCALAPPDATA%`.
fn env_dir(var: &str, fallback: &str) -> PathBuf {
    if let Some(dir) = std::env::var_os(var).filter(|dir| !dir.is_empty()) {
        return PathBuf::from(dir);
    }
    if cfg!(windows) {
        let own = if var == "XDG_CONFIG_HOME" {
            "APPDATA"
        } else {
            "LOCALAPPDATA"
        };
        if let Some(dir) = std::env::var_os(own).filter(|dir| !dir.is_empty()) {
            return PathBuf::from(dir);
        }
    }
    home().join(fallback)
}

pub fn config_path() -> PathBuf {
    env_dir("XDG_CONFIG_HOME", ".config").join("gesit/config.toml")
}

/// Keys for a Gesit that was not started from a shell: see [`env_var`].
pub fn env_path() -> PathBuf {
    env_dir("XDG_CONFIG_HOME", ".config").join("gesit/env")
}

/// Where the speech model and the icon are kept.
pub fn data_dir() -> PathBuf {
    env_dir("XDG_DATA_HOME", ".local/share").join("gesit")
}

/// The `applications`, `icons`... directories of the user's desktop.
pub fn desktop_data_dir() -> PathBuf {
    env_dir("XDG_DATA_HOME", ".local/share")
}

pub fn config_home() -> PathBuf {
    env_dir("XDG_CONFIG_HOME", ".config")
}

/// Reads `NAME=value` lines; `#` comments, `export` and quotes are allowed.
pub fn parse_env(text: &str) -> BTreeMap<String, String> {
    let mut values = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        let line = line.strip_prefix("export ").unwrap_or(line);
        if line.starts_with('#') {
            continue;
        }
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        let unquoted = ['"', '\'']
            .iter()
            .find_map(|&q| value.strip_prefix(q)?.strip_suffix(q))
            .unwrap_or(value);
        if !name.trim().is_empty() && !unquoted.is_empty() {
            values.insert(name.trim().to_string(), unquoted.to_string());
        }
    }
    values
}

/// A setting such as an API key: from the environment, or else from
/// `~/.config/gesit/env`. A Gesit started from the application menu does not
/// see what a shell profile exports, so that file is where its keys go.
pub fn env_var(name: &str) -> Option<String> {
    if let Ok(value) = std::env::var(name)
        && !value.trim().is_empty()
    {
        return Some(value.trim().to_string());
    }
    static FILE: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    FILE.get_or_init(|| parse_env(&std::fs::read_to_string(env_path()).unwrap_or_default()))
        .get(name)
        .cloned()
}

/// Where the portal permission token is remembered.
pub fn state_dir() -> PathBuf {
    env_dir("XDG_STATE_HOME", ".local/state").join("gesit")
}

/// Socket and scratch files; cleared by the system on logout.
pub fn runtime_dir() -> PathBuf {
    match std::env::var_os("XDG_RUNTIME_DIR") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir).join("gesit"),
        _ => std::env::temp_dir().join(format!("gesit-{}", user())),
    }
}

#[cfg(unix)]
pub fn socket_path() -> PathBuf {
    runtime_dir().join("gesit.sock")
}

impl Config {
    pub fn parse(text: &str) -> Result<Self> {
        let mut table: toml::Table = toml::from_str(text)?;
        let ended = leave_cloud(&mut table);
        let read_memory = take_read_memory(&mut table)?;
        // Read from the text where it can be, for errors with a line number.
        let mut config: Config = if ended == Ended::default() && read_memory.is_empty() {
            toml::from_str(text)?
        } else {
            toml::Value::Table(table).try_into()?
        };
        config.ended = ended;
        config.read_memory = read_memory;
        config.validate()?;
        Ok(config)
    }

    /// The settings file, fitted to this computer ([`Config::fit_to`]).
    pub fn load() -> Result<Self> {
        let path = config_path();
        let text = std::fs::read_to_string(&path).with_context(|| {
            format!(
                "no config at {} (run `gesit setup` to create one)",
                path.display()
            )
        })?;
        let mut config = Self::parse(&text).with_context(|| format!("in {}", path.display()))?;
        config.fit_to(crate::hardware::Machine::here);
        Ok(config)
    }

    /// A larger model the file names that `machine` cannot run gives way to
    /// the default of its kind, and [`Unfit`] says why. The file is left as
    /// it is: on a computer that can run it, it is used again. `machine` is
    /// asked for only when the file names a larger model.
    pub fn fit_to<'a>(&mut self, machine: impl FnOnce() -> &'a crate::hardware::Machine) {
        use crate::hardware::Fit;
        let large = (self.voice.engine() == Engine::Large).then_some(self.voice.large_model);
        let decider = crate::route::Decider::named(&self.router.model).filter(|one| one.is_large());
        if large.is_none() && decider.is_none() {
            return;
        }
        let machine = machine();
        if let Some(model) = large
            && let Fit::No(why) = crate::large::fits(model, machine)
        {
            self.unfit.voice = Some(why);
            self.voice.engine = EngineChoice::Parakeet;
        }
        if let Some(decider) = decider
            && let Fit::No(why) = decider.fits(machine)
        {
            self.unfit.router = Some(why);
            self.router.model = crate::route::MODEL_NAME.into();
        }
    }

    fn validate(&self) -> Result<()> {
        if !self.providers.contains_key(&self.provider) {
            let known: Vec<&str> = self.providers.keys().map(String::as_str).collect();
            bail!(
                "provider \"{}\" has no [providers.{}] table (defined: {})",
                self.provider,
                self.provider,
                if known.is_empty() {
                    "none".to_string()
                } else {
                    known.join(", ")
                }
            );
        }
        if self.screen.max_edge < 320 {
            bail!("screen.max_edge must be at least 320");
        }
        if self.agent.history_frames == 0 {
            bail!("agent.history_frames must be at least 1");
        }
        if !(0.0..=1.0).contains(&self.router.threshold) {
            bail!("router.threshold must be between 0 and 1");
        }
        if self.router.timeout_ms == 0 {
            bail!("router.timeout_ms must be at least 1");
        }
        crate::route::model_path(&self.router.model)?;
        crate::embed::Embedder::named(&self.router.embedder)?;
        if self.voice.speculate_ms >= self.voice.silence_ms {
            bail!("voice.speculate_ms must be shorter than voice.silence_ms");
        }
        for code in self.voice.languages() {
            if !(2..=3).contains(&code.len()) || !code.bytes().all(|b| b.is_ascii_lowercase()) {
                bail!(
                    "voice.language: \"{code}\" is not a language code; write codes such as \"en\", or several as \"en,id\""
                );
            }
        }
        if self.voice.engine == EngineChoice::Endpoint && self.voice.stt_base_url.is_none() {
            bail!("voice.engine is \"endpoint\" but voice.stt_base_url is not set");
        }
        if let Some(ProviderConfig::Command { command }) = self.providers.get(&self.provider)
            && command.is_empty()
        {
            bail!("providers.{}.command is empty", self.provider);
        }
        for (name, provider) in &self.providers {
            if let ProviderConfig::Harness { cli, command, .. } = provider
                && command.is_empty()
                && crate::providers::harness::known(cli).is_none()
            {
                bail!(
                    "providers.{name}.cli is \"{cli}\": write codex, opencode or agy, or give the command that starts it"
                );
            }
        }
        if let Some(quick) = &self.quick_provider
            && !self.providers.contains_key(quick)
        {
            bail!("quick_provider \"{quick}\" has no [providers.{quick}] table");
        }
        Ok(())
    }

    pub fn active_provider(&self) -> &ProviderConfig {
        &self.providers[&self.provider]
    }

    /// The provider for what has to be quick: the one named for it, or the
    /// one that does everything.
    pub fn quick_provider(&self) -> &ProviderConfig {
        self.quick_provider
            .as_ref()
            .and_then(|name| self.providers.get(name))
            .unwrap_or_else(|| self.active_provider())
    }

    /// Whether the memory notes of the harness in use are read: its own
    /// `read_memory`, else the old `memory.shared`, else yes for a harness
    /// and no for a plain API, whose notes would go to a service that does
    /// not have them already.
    pub fn reads_memory(&self) -> bool {
        self.read_memory
            .get(&self.provider)
            .copied()
            .or(self.memory.shared)
            .unwrap_or_else(|| crate::memory::harness::of(self.active_provider()).is_some())
    }
}

/// Takes `read_memory` out of every `[providers.<name>]` table, where the
/// kinds of provider do not know it.
fn take_read_memory(table: &mut toml::Table) -> Result<BTreeMap<String, bool>> {
    let mut found = BTreeMap::new();
    let Some(providers) = table
        .get_mut("providers")
        .and_then(toml::Value::as_table_mut)
    else {
        return Ok(found);
    };
    for (name, provider) in providers.iter_mut() {
        let Some(provider) = provider.as_table_mut() else {
            continue;
        };
        if let Some(value) = provider.remove("read_memory") {
            let Some(on) = value.as_bool() else {
                bail!("providers.{name}.read_memory is true or false");
            };
            found.insert(name.clone(), on);
        }
    }
    Ok(found)
}

/// Takes out of a settings file what was there for Gesit Cloud, which has
/// ended, so that the file loads with `deny_unknown_fields`. Its router is
/// off, its keys are ignored, and where it was the AI the user's own one
/// takes over: the one in use before it, any other in the file, or the one a
/// new file would start with.
fn leave_cloud(table: &mut toml::Table) -> Ended {
    use toml::Value;
    let mut ended = Ended::default();
    if let Some(router) = table.get_mut("router").and_then(Value::as_table_mut) {
        if router.get("kind").and_then(Value::as_str) == Some("remote") {
            router.insert("kind".into(), "off".into());
            ended.router = true;
        }
        for key in ["cloud_timeout_ms", "screen"] {
            if router.remove(key).is_some() {
                ended.leftovers.push(format!("router.{key}"));
            }
        }
    }
    let mut before = None;
    if let Some(cloud) = table.remove("cloud") {
        before = cloud
            .get("before")
            .and_then(Value::as_str)
            .map(String::from);
        ended.leftovers.push("[cloud]".into());
    }
    let Some(providers) = table.get_mut("providers").and_then(Value::as_table_mut) else {
        return ended;
    };
    let hosted: Vec<String> = providers
        .iter()
        .filter(|(_, provider)| provider.get("kind").and_then(Value::as_str) == Some("gesit-cloud"))
        .map(|(name, _)| name.clone())
        .collect();
    for name in &hosted {
        providers.remove(name);
        ended.leftovers.push(format!("[providers.{name}]"));
    }
    let was_hosted = |table: &toml::Table, key: &str| {
        let name = table.get(key).and_then(Value::as_str);
        name.is_some_and(|name| hosted.iter().any(|hosted| hosted == name))
    };
    if was_hosted(table, "quick_provider") {
        table.remove("quick_provider");
        ended.quick = true;
    }
    if !was_hosted(table, "provider") {
        return ended;
    }
    let Some(providers) = table.get_mut("providers").and_then(Value::as_table_mut) else {
        return ended;
    };
    let own = before
        .filter(|name| providers.contains_key(name))
        .or_else(|| providers.keys().next().cloned());
    let own = own.unwrap_or_else(|| {
        let name = crate::setup::found_provider();
        let example: toml::Table = EXAMPLE.parse().expect("a test parses it");
        providers.insert(name.into(), example["providers"][name].clone());
        ended.added = Some(name);
        name.to_string()
    });
    table.insert("provider".into(), own.clone().into());
    ended.provider = Some(own);
    ended
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_example_is_valid() {
        let config = Config::parse(EXAMPLE).unwrap();
        assert!(config.providers.contains_key(&config.provider));
        // What it shows as the defaults are the defaults.
        assert_eq!(config.screen.max_fps, Screen::default().max_fps);
        assert_eq!(config.voice.echo_cancel, Voice::default().echo_cancel);
        assert_eq!(config.voice.engine(), Voice::default().engine());
        // It is what new users start with: nothing of it is of the past.
        assert_eq!(config.voice.retired(), None);
        assert_eq!(
            config.agent.settle_moving_ms,
            Agent::default().settle_moving_ms
        );
    }

    #[test]
    fn a_quick_model_is_a_provider_of_its_own_or_the_one_that_does_everything() {
        let base = r#"
            provider = "main"
            [providers.main]
            kind = "claude-code"
            model = "claude-opus-5-5"
            [providers.quick]
            kind = "claude-code"
            model = "claude-haiku-5-5"
            "#;
        let model = |config: &Config| match config.quick_provider() {
            ProviderConfig::ClaudeCode { model, .. } => model.clone().unwrap_or_default(),
            _ => String::new(),
        };
        let same = Config::parse(base).unwrap();
        assert_eq!(model(&same), "claude-opus-5-5");
        let quick = Config::parse(&format!("quick_provider = \"quick\"\n{base}")).unwrap();
        assert_eq!(model(&quick), "claude-haiku-5-5");
        let error = Config::parse(&format!("quick_provider = \"fast\"\n{base}"))
            .unwrap_err()
            .to_string();
        assert!(error.contains("[providers.fast]"), "{error}");
        // Meetings are helped from the start, in English, with the talk shown.
        assert_eq!(same.hearing.meeting_language, "English");
        assert_eq!(same.hearing.reply, Replies::Suggest);
        assert!(same.hearing.transcript);
        let off = Config::parse(&format!(
            "{base}\n[hearing]\nreply = \"off\"\ntranscript = false\n"
        ))
        .unwrap();
        assert_eq!(off.hearing.reply, Replies::Off);
        assert!(!off.hearing.transcript);
    }

    #[test]
    fn a_minimal_config_gets_defaults() {
        let config = Config::parse(
            r#"
            provider = "local"
            [providers.local]
            kind = "openai"
            base_url = "http://127.0.0.1:11434/v1"
            model = "some-vision-model"
            "#,
        )
        .unwrap();
        assert_eq!(config.screen.max_edge, 1280);
        assert_eq!(config.agent.autonomy, Autonomy::Ask);
        assert!(config.voice.speculate);
        // Voice works with nothing configured: on from the start, on this machine.
        assert!(config.voice.listen_on_start);
        assert!(config.voice.wake_word.is_empty());
        assert!(config.voice.stt_base_url.is_none());
        assert_eq!(config.voice.engine(), Engine::Parakeet);
        assert_eq!(config.voice.retired(), None);
        assert!(!config.voice.echo_cancel);
        // The settings window closes to the tray and the bar is on.
        assert!(config.app.close_to_tray);
        assert!(config.app.overlay);
        assert_eq!(config.app.overlay_position, Edge::Bottom);
    }

    #[test]
    fn screenshots_pile_up_to_a_mark_well_above_what_is_kept() {
        let most = |history_frames, history_most_frames| {
            Agent {
                history_frames,
                history_most_frames,
                ..Agent::default()
            }
            .most_frames()
        };
        assert_eq!(Agent::default().most_frames(), 12);
        assert_eq!(most(1, None), 5);
        assert_eq!(most(6, None), 18);
        assert_eq!(most(4, Some(20)), 20);
        assert_eq!(most(4, Some(5)), 8);
    }

    fn with_voice(voice: &str) -> Result<Config> {
        Config::parse(&format!(
            "provider = \"c\"\n[providers.c]\nkind = \"claude-code\"\n[voice]\n{voice}\n"
        ))
    }

    #[test]
    fn the_router_is_off_until_asked_for() {
        let with = |router: &str| {
            Config::parse(&format!(
                "provider = \"c\"\n[providers.c]\nkind = \"claude-code\"\n[router]\n{router}\n"
            ))
        };
        let router = with("").unwrap().router;
        assert_eq!(router.kind, RouterKind::Off);
        assert_eq!((router.threshold, router.timeout_ms), (0.8, 800));
        assert!(!router.gpu);
        assert_eq!(
            with("kind = \"local\"").unwrap().router.kind,
            RouterKind::Local
        );
        for wrong in [
            "threshold = 1.5",
            "threshold = nan",
            "timeout_ms = 0",
            "model = \"gpt\"",
            "kind = \"cloud\"",
            "embedder = \"clap3\"",
        ] {
            assert!(with(wrong).is_err(), "{wrong}");
        }
        assert!(with("model = \"/models/router.gguf\"").is_ok());
        assert_eq!(router.embedder, "clap2-xs");
        let embed = with("kind = \"embed\"\nembedder = \"embeddinggemma-2\"")
            .unwrap()
            .router;
        assert_eq!(embed.kind, RouterKind::Embed);
        assert_eq!(embed.embedder, "embeddinggemma-2");
        let message = format!("{:#}", with("embedder = \"clap3\"").unwrap_err());
        assert!(message.contains("clap2-xxs") && message.contains("embeddinggemma-2"));
    }

    #[test]
    fn a_file_written_for_gesit_cloud_loads_with_it_off() {
        let own = "provider = \"c\"\n[providers.c]\nkind = \"claude-code\"\n";
        let config = Config::parse(own).unwrap();
        assert_eq!(config.ended, Ended::default());
        let old = format!(
            "{own}[router]\nkind = \"remote\"\ncloud_timeout_ms = 1500\nscreen = true\nthreshold = 0.9\n[cloud]\nurl = \"https://gesit-cloud.azvya.dev\"\nbefore = \"c\"\n"
        );
        let config = Config::parse(&old).unwrap();
        assert_eq!(config.router.kind, RouterKind::Off);
        assert_eq!(config.router.threshold, 0.9, "the rest is read as ever");
        assert!(config.ended.router && config.ended.changed());
        assert_eq!(
            config.ended.leftovers,
            ["router.cloud_timeout_ms", "router.screen", "[cloud]"]
        );
        // Only leftovers: nothing to change, something to delete.
        let keys = Config::parse(&format!("{own}[cloud]\nurl = \"x\"\n")).unwrap();
        assert!(!keys.ended.changed() && keys.ended.leftovers == ["[cloud]"]);
        // A key that was never Gesit's is still an error.
        assert!(Config::parse(&format!("{old}[router.what]\n")).is_err());
        assert!(Config::parse(&format!("{own}[clouds]\n")).is_err());
    }

    #[test]
    fn a_file_that_thought_with_gesit_cloud_goes_on_with_the_users_own_ai() {
        let hosted = "provider = \"gesit-cloud\"\n";
        let tables = "[providers.gesit-cloud]\nkind = \"gesit-cloud\"\n[providers.a]\nkind = \"claude-code\"\n[providers.z]\nkind = \"claude-code\"\n[voice]\nlanguage = \"id\"\n";
        let read = |text: String| Config::parse(&text).unwrap();
        let config = read(format!("{hosted}{tables}"));
        assert_eq!(config.provider, "a");
        assert_eq!(config.router.kind, RouterKind::Off);
        assert!(!config.providers.contains_key("gesit-cloud"));
        assert_eq!(config.voice.language, "id");
        assert_eq!(config.ended.provider.as_deref(), Some("a"));
        assert_eq!(config.ended.leftovers, ["[providers.gesit-cloud]"]);
        // The one that was in use before it, where that is still there.
        let before = |name: &str| {
            let text = format!("{hosted}{tables}[cloud]\nbefore = \"{name}\"\n");
            read(text).provider
        };
        assert_eq!(before("z"), "z");
        assert_eq!(before("gone"), "a");
        assert_eq!(before("gesit-cloud"), "a");
        // There never was another: the one a new file would start with.
        let alone = read(format!(
            "{hosted}[providers.gesit-cloud]\nkind = \"gesit-cloud\"\n"
        ));
        assert_eq!(alone.ended.added, Some(alone.provider.as_str()));
        assert!(alone.providers.contains_key(&alone.provider));
        // Only in the file, or only for the quick work.
        let unused = read(format!("provider = \"a\"\n{tables}"));
        assert!(!unused.ended.changed());
        let quick = read(format!(
            "provider = \"a\"\nquick_provider = \"gesit-cloud\"\n{tables}"
        ));
        assert!(quick.quick_provider.is_none() && quick.ended.quick);
        assert_eq!(quick.ended.provider, None);
    }

    #[test]
    fn the_graphics_card_is_off_until_asked_for() {
        let voice = with_voice("language = \"\"").unwrap().voice;
        assert!(!voice.gpu);
        assert_eq!(voice.gpu_device, 0);
        let voice = with_voice("gpu = true\ngpu_device = 1").unwrap().voice;
        assert!(voice.gpu);
        assert_eq!(voice.gpu_device, 1);
        assert!(with_voice("gpu_device = -1").is_err());
    }

    #[test]
    fn the_languages_are_a_list_of_codes() {
        assert!(languages("").is_empty());
        assert_eq!(languages("id"), ["id"]);
        assert_eq!(languages("en, ID ,en"), ["en", "id"]);
        assert_eq!(languages("en id;yue"), ["en", "id", "yue"]);

        let none = with_voice("language = \"\"").unwrap().voice;
        assert_eq!(none.one_language(), "");
        let one = with_voice("language = \"ID\"").unwrap().voice;
        assert_eq!(one.one_language(), "id");
        let several = with_voice("language = \"en,id\"").unwrap().voice;
        assert_eq!(several.languages(), ["en", "id"]);
        assert_eq!(several.one_language(), "");

        for wrong in ["english", "e", "en-US", "e1"] {
            let error = with_voice(&format!("language = \"{wrong}\"")).unwrap_err();
            assert!(
                error.to_string().contains("voice.language"),
                "{wrong}: {error}"
            );
        }
    }

    #[test]
    fn the_speech_engine_follows_the_endpoint_unless_one_is_named() {
        let endpoint = "stt_base_url = \"http://127.0.0.1:9000/v1\"";
        assert_eq!(
            with_voice(endpoint).unwrap().voice.engine(),
            Engine::Endpoint
        );
        let named = format!("engine = \"parakeet\"\n{endpoint}");
        assert_eq!(with_voice(&named).unwrap().voice.engine(), Engine::Parakeet);
        for engine in [
            Engine::Parakeet,
            Engine::Qwen,
            Engine::FunAsr,
            Engine::System,
        ] {
            let voice = with_voice(&format!("engine = \"{}\"", engine.key()))
                .unwrap()
                .voice;
            assert_eq!(voice.engine(), engine);
            assert_eq!(voice.retired(), None);
        }
        assert!(with_voice("engine = \"sphinx\"").is_err());
        assert_eq!(
            with_voice("engine = \"qwen\"").unwrap().voice.engine(),
            Engine::Qwen
        );
        assert_eq!(
            with_voice("engine = \"qwen\"").unwrap().voice.qwen_model,
            QwenSize::Small
        );
        for size in QwenSize::ALL {
            let voice = with_voice(&format!("qwen_model = \"{}\"", size.key()))
                .unwrap()
                .voice;
            assert_eq!(voice.qwen_model, size);
        }
        assert!(with_voice("qwen_model = \"7b\"").is_err());
    }

    #[test]
    fn a_larger_model_that_does_not_fit_gives_way_and_says_why() {
        let text = format!(
            "{}\n[voice]\nengine = \"large\"\nlarge_model = \"qwen3-omni-30b\"\n[router]\nmodel = \"d1-3b\"\n",
            "provider = \"p\"\n[providers.p]\nkind = \"claude-code\""
        );
        let strong = crate::hardware::Machine::pictured();
        let mut weak = strong.clone();
        weak.cards.clear();

        let mut kept = Config::parse(&text).unwrap();
        kept.fit_to(|| &strong);
        assert_eq!(kept.voice.engine(), Engine::Large);
        assert_eq!(kept.voice.large_model, LargeAsr::QwenOmni);
        assert_eq!(kept.router.model, "d1-3b");
        assert_eq!(kept.unfit, Unfit::default());

        let mut fitted = Config::parse(&text).unwrap();
        fitted.fit_to(|| &weak);
        assert_eq!(fitted.voice.engine(), Engine::Parakeet);
        assert_eq!(fitted.router.model, crate::route::MODEL_NAME);
        let voice = fitted.unfit.voice.unwrap();
        assert!(voice.starts_with("Qwen3-Omni 30B-A3B needs"), "{voice}");
        assert!(
            fitted
                .unfit
                .router
                .unwrap()
                .starts_with("d1-3B by Liquid AI needs")
        );

        // Nothing larger named: the computer is not even looked at.
        let mut plain = Config::parse(EXAMPLE).unwrap();
        plain.fit_to(|| panic!("asked about the computer"));
        assert_eq!(plain.unfit, Unfit::default());
    }

    #[test]
    fn every_larger_speech_model_has_a_key() {
        for model in LargeAsr::ALL {
            let voice = with_voice(&format!(
                "engine = \"large\"\nlarge_model = \"{}\"",
                model.key()
            ))
            .unwrap()
            .voice;
            assert_eq!((voice.engine(), voice.large_model), (Engine::Large, model));
        }
        assert!(with_voice("large_model = \"whisper-9b\"").is_err());
    }

    #[test]
    fn a_config_of_a_retired_engine_loads_and_parakeet_takes_over() {
        for (voice, engine, retired) in [
            // As Gesit 0.3 wrote it: no engine named, its Whisper model is.
            ("model = \"base-q5_1\"", Engine::Parakeet, Some("Whisper")),
            (
                "engine = \"auto\"\nmodel = \"small-q5_1\"",
                Engine::Parakeet,
                Some("Whisper"),
            ),
            (
                "engine = \"whisper\"\nmodel = \"~/models/mine.bin\"",
                Engine::Parakeet,
                Some("Whisper"),
            ),
            (
                "engine = \"cohere\"\ncohere_model = \"2b\"\nmodel = \"base-q5_1\"",
                Engine::Parakeet,
                Some("Cohere Transcribe"),
            ),
            // Engines that stayed are left alone, whatever else is there.
            (
                "engine = \"qwen\"\nmodel = \"base-q5_1\"\nqwen_model = \"0.6b\"",
                Engine::Qwen,
                None,
            ),
            (
                "engine = \"parakeet\"\nmodel = \"base-q5_1\"\ncohere_model = \"nano\"",
                Engine::Parakeet,
                None,
            ),
            (
                "stt_base_url = \"http://127.0.0.1:9000/v1\"\nmodel = \"base-q5_1\"",
                Engine::Endpoint,
                None,
            ),
        ] {
            let read = with_voice(voice).unwrap().voice;
            assert_eq!(read.engine(), engine, "{voice}");
            assert_eq!(read.retired(), retired, "{voice}");
        }
    }

    #[test]
    fn the_endpoint_engine_needs_an_endpoint() {
        let error = format!("{:#}", with_voice("engine = \"endpoint\"").unwrap_err());
        assert!(error.contains("stt_base_url"), "{error}");
    }

    #[test]
    fn a_config_written_before_voice_was_built_in_still_loads() {
        let config = Config::parse(
            r#"
            provider = "c"
            [providers.c]
            kind = "claude-code"
            [voice]
            stt_model = "whisper-1"
            language = ""
            silence_ms = 700
            "#,
        )
        .unwrap();
        assert!(config.voice.listen_on_start);
    }

    #[test]
    fn the_env_file_takes_plain_exported_and_quoted_lines() {
        let values = parse_env(
            "# keys\nOPENAI_API_KEY=sk-1\nexport GROQ_API_KEY=\"gsk 2\"\n\nEMPTY=\nnot a line\n X = 'y' \n",
        );
        assert_eq!(values["OPENAI_API_KEY"], "sk-1");
        assert_eq!(values["GROQ_API_KEY"], "gsk 2");
        assert_eq!(values["X"], "y");
        assert_eq!(values.len(), 3);
    }

    #[test]
    fn an_undefined_provider_is_rejected() {
        let error = Config::parse("provider = \"ghost\"")
            .unwrap_err()
            .to_string();
        assert!(error.contains("ghost"), "{error}");
    }

    #[test]
    fn unknown_keys_are_rejected() {
        let error = Config::parse(
            r#"
            provider = "c"
            [providers.c]
            kind = "claude-code"
            [agent]
            max_stepz = 3
            "#,
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("max_stepz"), "{error}");
    }

    #[test]
    fn speculation_must_start_before_the_utterance_ends() {
        let error = Config::parse(
            r#"
            provider = "c"
            [providers.c]
            kind = "claude-code"
            [voice]
            speculate_ms = 900
            "#,
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("speculate_ms"), "{error}");
    }

    #[test]
    fn every_provider_kind_parses() {
        let config = Config::parse(
            r#"
            provider = "a"
            [providers.a]
            kind = "anthropic"
            model = "claude-opus-5-5"
            effort = "low"
            [providers.b]
            kind = "openai"
            base_url = "https://example.test/v1"
            model = "m"
            api_key_env = "SOME_KEY"
            extra = { temperature = 0.2 }
            [providers.c]
            kind = "claude-code"
            model = "haiku"
            [providers.d]
            kind = "command"
            command = ["my-agent", "--image", "{image}", "{prompt}"]
            "#,
        )
        .unwrap();
        assert_eq!(config.providers.len(), 4);
        match config.active_provider() {
            ProviderConfig::Anthropic {
                max_tokens,
                refusal_fallback,
                ..
            } => {
                assert_eq!(*max_tokens, 16000);
                assert!(*refusal_fallback);
            }
            other => panic!("unexpected {other:?}"),
        }
    }
}

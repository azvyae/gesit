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
    /// A second provider for quick work, which Gesit had until 0.6. Read so
    /// that such a file loads; the one provider does everything now.
    #[serde(default, rename = "quick_provider")]
    pub _quick_provider: Option<serde::de::IgnoredAny>,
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
    /// `read_memory` of each `[providers.<name>]` table that has it: whether
    /// the memory notes of that harness are read (`Config::reads_memory`).
    #[serde(skip)]
    pub read_memory: BTreeMap<String, bool>,
}

/// What a settings file written for Gesit Cloud, a paid service that has
/// ended, was read as. Such a file loads: what it asked of the service is
/// turned off, and its keys are left alone.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ended {
    /// `router.kind` was "remote": the embedder on this computer decides now.
    pub router: bool,
    /// Gesit Cloud was the AI: this provider of the file does that now.
    pub provider: Option<String>,
    /// That provider had to be added: the file had no other.
    pub added: Option<&'static str>,
    /// Keys that mean nothing any more, as the file writes them.
    pub leftovers: Vec<String>,
}

impl Ended {
    /// Something the user used is gone, which the file has to be told.
    pub fn changed(&self) -> bool {
        self.router || self.provider.is_some()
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
    /// Parakeet, or the endpoint of an older file that named one: see
    /// [`Voice::retired`].
    #[default]
    Auto,
    Parakeet,
    System,
    /// Engines Gesit had once. A config that still names one loads, and
    /// Parakeet takes its place: see [`Voice::retired`].
    Whisper,
    Cohere,
    Qwen,
    #[serde(rename = "fun-asr", alias = "funasr")]
    FunAsr,
    Endpoint,
    Large,
}

/// The speech-to-text engine in use, once `auto` is resolved.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Engine {
    /// Parakeet Unified English, through a CrispASR server Gesit runs on
    /// this machine.
    Parakeet,
    /// The speech recognition of Windows or macOS.
    System,
}

impl Engine {
    pub fn key(self) -> &'static str {
        match self {
            Engine::Parakeet => "parakeet",
            Engine::System => "system",
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Voice {
    /// Listen from the moment Gesit starts.
    pub listen_on_start: bool,
    /// `parakeet`, or `system` for the recognizer of Windows or macOS.
    pub engine: EngineChoice,
    /// The Whisper model of Gesit until 0.3. Read so that such a config still
    /// loads; that it is there says the config is from then.
    #[serde(rename = "model")]
    pub old_model: Option<serde::de::IgnoredAny>,
    /// The speech-to-text endpoint Gesit had until 0.6. That it is there
    /// with no engine named says the endpoint was the one.
    #[serde(rename = "stt_base_url")]
    pub old_endpoint: Option<serde::de::IgnoredAny>,
    /// Keys of engines and settings Gesit had once, read so that such a
    /// config still loads, and ignored: the Cohere and Qwen3-ASR models, the
    /// larger models, the endpoint's model and key, the languages (Gesit
    /// hears English), the pace (it always listens the quick way) and the
    /// graphics card (always tried).
    #[serde(rename = "cohere_model")]
    pub _old_cohere_model: serde::de::IgnoredAny,
    #[serde(rename = "qwen_model")]
    pub _old_qwen_model: serde::de::IgnoredAny,
    #[serde(rename = "large_model")]
    pub _old_large_model: serde::de::IgnoredAny,
    #[serde(rename = "stt_model")]
    pub _old_stt_model: serde::de::IgnoredAny,
    #[serde(rename = "stt_api_key_env")]
    pub _old_stt_key: serde::de::IgnoredAny,
    #[serde(rename = "language")]
    pub _old_language: serde::de::IgnoredAny,
    #[serde(rename = "pace")]
    pub _old_pace: serde::de::IgnoredAny,
    #[serde(rename = "gpu")]
    pub _old_gpu: serde::de::IgnoredAny,
    /// A word every request must open with, e.g. `computer`. Empty: act on
    /// everything that is said.
    pub wake_word: String,
    /// Names and terms the speech model should expect, on top of the names
    /// of the installed applications: people, projects, commands.
    pub vocabulary: String,
    /// Silence that ends an utterance. Gesit listens the quick way, which
    /// waits for shorter silences still where these are longer.
    pub silence_ms: u64,
    /// Silence after which transcription and the model start speculatively,
    /// before the utterance is known to be over.
    pub speculate_ms: u64,
    pub speculate: bool,
    /// Microphone level, 0 to 1, above which sound counts as speech.
    pub threshold: f32,
    /// Which microphone to listen to, by the name the system gives it.
    /// Empty: whatever the system's default input is, also when that
    /// changes.
    pub microphone: String,
    /// Which graphics card, counted from 0, when there are several. The
    /// card is always tried; where it cannot be used the processor works.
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
        use serde::de::IgnoredAny;
        Self {
            listen_on_start: true,
            engine: EngineChoice::Auto,
            old_model: None,
            old_endpoint: None,
            _old_cohere_model: IgnoredAny,
            _old_qwen_model: IgnoredAny,
            _old_large_model: IgnoredAny,
            _old_stt_model: IgnoredAny,
            _old_stt_key: IgnoredAny,
            _old_language: IgnoredAny,
            _old_pace: IgnoredAny,
            _old_gpu: IgnoredAny,
            wake_word: String::new(),
            vocabulary: String::new(),
            silence_ms: 700,
            speculate_ms: 250,
            speculate: true,
            threshold: 0.015,
            microphone: String::new(),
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
            EngineChoice::System => Engine::System,
            _ => Engine::Parakeet,
        }
    }

    /// The engine this config was written for, when Gesit no longer has it
    /// and Parakeet listens in its place.
    pub fn retired(&self) -> Option<&'static str> {
        match self.engine {
            EngineChoice::Whisper => Some("Whisper"),
            EngineChoice::Cohere => Some("Cohere Transcribe"),
            EngineChoice::Qwen => Some("Qwen3-ASR"),
            EngineChoice::FunAsr => Some("Fun-ASR"),
            EngineChoice::Large => Some("The larger speech model"),
            EngineChoice::Endpoint => Some("The speech-to-text endpoint"),
            EngineChoice::Auto if self.old_endpoint.is_some() => {
                Some("The speech-to-text endpoint")
            }
            // Without an engine named, Whisper was the one.
            EngineChoice::Auto if self.old_model.is_some() => Some("Whisper"),
            EngineChoice::Auto | EngineChoice::Parakeet | EngineChoice::System => None,
        }
    }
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

/// The step between hearing something and starting on it: the embedder
/// (`embed.rs`), which compares the sound of what was said with the commands
/// at hand. Everything it is not sure of goes to the user's AI.
#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Routing {
    /// The embedding model: one of `embed::NAMES`.
    pub embedder: String,
    /// How long it may take. After that the user's AI decides.
    pub timeout_ms: u64,
    /// Keys Gesit had until 0.6, read so that such a config still loads, and
    /// ignored: which router decided (`off`, `local`, `embed`, `remote`: the
    /// embedder decides now), how sure the local one had to be, its model,
    /// and the graphics card (always tried).
    #[serde(rename = "kind")]
    pub _old_kind: serde::de::IgnoredAny,
    #[serde(rename = "threshold")]
    pub _old_threshold: serde::de::IgnoredAny,
    #[serde(rename = "model")]
    pub _old_model: serde::de::IgnoredAny,
    #[serde(rename = "gpu")]
    pub _old_gpu: serde::de::IgnoredAny,
}

impl Default for Routing {
    fn default() -> Self {
        use serde::de::IgnoredAny;
        Self {
            embedder: crate::embed::DEFAULT.into(),
            timeout_ms: 800,
            _old_kind: IgnoredAny,
            _old_threshold: IgnoredAny,
            _old_model: IgnoredAny,
            _old_gpu: IgnoredAny,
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

    /// The settings file.
    pub fn load() -> Result<Self> {
        let path = config_path();
        let text = std::fs::read_to_string(&path).with_context(|| {
            format!(
                "no config at {} (run `gesit setup` to create one)",
                path.display()
            )
        })?;
        Self::parse(&text).with_context(|| format!("in {}", path.display()))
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
        if self.router.timeout_ms == 0 {
            bail!("router.timeout_ms must be at least 1");
        }
        crate::embed::Embedder::named(&self.router.embedder)?;
        if self.voice.speculate_ms >= self.voice.silence_ms {
            bail!("voice.speculate_ms must be shorter than voice.silence_ms");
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
        Ok(())
    }

    pub fn active_provider(&self) -> &ProviderConfig {
        &self.providers[&self.provider]
    }

    /// Whether the memory notes of the harness in use are read: its own
    /// `read_memory`, else the old `memory.shared`, else yes for a harness
    /// and no for a plain API, whose notes would go to a service that does
    /// not have them already.
    pub fn reads_memory(&self) -> bool {
        self.reads_memory_of(&self.provider)
    }

    /// The same for the provider of this name, in use or not.
    pub fn reads_memory_of(&self, name: &str) -> bool {
        self.read_memory
            .get(name)
            .copied()
            .or(self.memory.shared)
            .unwrap_or_else(|| {
                self.providers
                    .get(name)
                    .is_some_and(|provider| crate::memory::harness::of(provider).is_some())
            })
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
/// ended, so that the file loads with `deny_unknown_fields`. Its router
/// gives way to the embedder, its keys are ignored, and where it was the AI the user's own one
/// takes over: the one in use before it, any other in the file, or the one a
/// new file would start with.
fn leave_cloud(table: &mut toml::Table) -> Ended {
    use toml::Value;
    let mut ended = Ended::default();
    if let Some(router) = table.get_mut("router").and_then(Value::as_table_mut) {
        if router.get("kind").and_then(Value::as_str) == Some("remote") {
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
    fn a_quick_model_of_old_loads_and_the_one_provider_does_everything() {
        let base = r#"
            provider = "main"
            [providers.main]
            kind = "claude-code"
            model = "claude-opus-5-5"
            "#;
        let same = Config::parse(base).unwrap();
        // Named, or named with no table of its own: either way it loads.
        for quick in ["quick_provider = \"main\"", "quick_provider = \"fast\""] {
            let config = Config::parse(&format!("{quick}\n{base}")).unwrap();
            assert_eq!(config.provider, "main");
        }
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
    fn the_embedder_decides_whatever_router_an_older_file_names() {
        let with = |router: &str| {
            Config::parse(&format!(
                "provider = \"c\"\n[providers.c]\nkind = \"claude-code\"\n[router]\n{router}\n"
            ))
        };
        let router = with("").unwrap().router;
        assert_eq!(router.timeout_ms, 800);
        assert_eq!(router.embedder, "clap2-xs");
        // What older files wrote loads, and changes nothing.
        for old in [
            "kind = \"off\"",
            "kind = \"local\"\nmodel = \"d1-3b\"\nthreshold = 0.9",
            "kind = \"embed\"\ngpu = true",
            "kind = \"remote\"",
            "model = \"/models/router.gguf\"",
        ] {
            let read = with(old).unwrap().router;
            assert_eq!(read.embedder, "clap2-xs", "{old}");
        }
        for wrong in ["timeout_ms = 0", "embedder = \"clap3\"", "what = 1"] {
            assert!(with(wrong).is_err(), "{wrong}");
        }
        let embed = with("kind = \"embed\"\nembedder = \"embeddinggemma-2\"")
            .unwrap()
            .router;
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
            "{own}[router]\nkind = \"remote\"\ncloud_timeout_ms = 1500\nscreen = true\ntimeout_ms = 900\n[cloud]\nurl = \"https://gesit-cloud.azvya.dev\"\nbefore = \"c\"\n"
        );
        let config = Config::parse(&old).unwrap();
        assert_eq!(config.router.timeout_ms, 900, "the rest is read as ever");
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
        assert!(!config.providers.contains_key("gesit-cloud"));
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
        assert!(!quick.ended.changed());
        assert_eq!(quick.ended.provider, None);
    }

    #[test]
    fn the_graphics_card_and_the_pace_of_old_load_and_change_nothing() {
        let voice = with_voice("").unwrap().voice;
        assert_eq!(voice.gpu_device, 0);
        for old in [
            "gpu = false",
            "gpu = true\ngpu_device = 1",
            "pace = \"normal\"",
            "pace = \"fast\"",
        ] {
            assert!(with_voice(old).is_ok(), "{old}");
        }
        let voice = with_voice("gpu = false\ngpu_device = 1").unwrap().voice;
        assert_eq!(voice.gpu_device, 1);
        assert!(with_voice("gpu_device = -1").is_err());
    }

    #[test]
    fn languages_of_old_load_and_are_ignored() {
        // Gesit hears English: whatever the file says, even what was never
        // a language code.
        for old in [
            "language = \"\"",
            "language = \"en,id\"",
            "language = \"english\"",
        ] {
            let voice = with_voice(old).unwrap().voice;
            assert_eq!(voice.engine(), Engine::Parakeet, "{old}");
        }
    }

    #[test]
    fn the_speech_engine_is_parakeet_or_the_systems_own() {
        for engine in [Engine::Parakeet, Engine::System] {
            let voice = with_voice(&format!("engine = \"{}\"", engine.key()))
                .unwrap()
                .voice;
            assert_eq!(voice.engine(), engine);
            assert_eq!(voice.retired(), None);
        }
        assert!(with_voice("engine = \"sphinx\"").is_err());
    }

    #[test]
    fn a_config_of_a_retired_engine_loads_and_parakeet_takes_over() {
        for (voice, retired) in [
            // As Gesit 0.3 wrote it: no engine named, its Whisper model is.
            ("model = \"base-q5_1\"", "Whisper"),
            ("engine = \"auto\"\nmodel = \"small-q5_1\"", "Whisper"),
            (
                "engine = \"whisper\"\nmodel = \"~/models/mine.bin\"",
                "Whisper",
            ),
            (
                "engine = \"cohere\"\ncohere_model = \"2b\"\nmodel = \"base-q5_1\"",
                "Cohere Transcribe",
            ),
            // Those of 0.6.
            ("engine = \"qwen\"\nqwen_model = \"1.7b\"", "Qwen3-ASR"),
            ("engine = \"fun-asr\"", "Fun-ASR"),
            ("engine = \"funasr\"", "Fun-ASR"),
            (
                "engine = \"large\"\nlarge_model = \"qwen3-omni-30b\"",
                "The larger speech model",
            ),
            (
                "engine = \"endpoint\"\nstt_base_url = \"http://127.0.0.1:9000/v1\"\nstt_model = \"whisper-1\"\nstt_api_key_env = \"KEY\"",
                "The speech-to-text endpoint",
            ),
            ("engine = \"endpoint\"", "The speech-to-text endpoint"),
            (
                "stt_base_url = \"http://127.0.0.1:9000/v1\"\nmodel = \"base-q5_1\"",
                "The speech-to-text endpoint",
            ),
        ] {
            let read = with_voice(voice).unwrap().voice;
            assert_eq!(read.engine(), Engine::Parakeet, "{voice}");
            assert_eq!(read.retired(), Some(retired), "{voice}");
        }
        // Engines that stayed are left alone, whatever else is there.
        for voice in [
            "engine = \"parakeet\"\nmodel = \"base-q5_1\"\ncohere_model = \"nano\"",
            "engine = \"parakeet\"\nstt_base_url = \"http://127.0.0.1:9000/v1\"",
            "engine = \"system\"\nqwen_model = \"0.6b\"",
        ] {
            assert_eq!(with_voice(voice).unwrap().voice.retired(), None, "{voice}");
        }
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

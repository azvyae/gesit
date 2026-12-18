//! Gesit: a fast, model-agnostic desktop agent. Linux first; Windows and
//! macOS build from the same source with their own screen, input and audio.

mod logging {
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Instant;

    static START: OnceLock<Instant> = OnceLock::new();
    static DEBUG: AtomicBool = AtomicBool::new(false);

    /// Debug logging writes what was heard, what the model wrote and every
    /// action to the log. Off unless the user turns it on.
    pub fn set_debug(on: bool) {
        DEBUG.store(on, Ordering::Relaxed);
    }

    pub fn debug() -> bool {
        DEBUG.load(Ordering::Relaxed)
    }

    pub fn write(args: std::fmt::Arguments<'_>) {
        let start = START.get_or_init(Instant::now);
        eprintln!("[{:>9.3}] {args}", start.elapsed().as_secs_f64());
    }
}

macro_rules! log {
    ($($arg:tt)*) => { $crate::logging::write(format_args!($($arg)*)) };
}
pub(crate) use log;

macro_rules! debug {
    ($($arg:tt)*) => {
        if $crate::logging::debug() {
            $crate::logging::write(format_args!($($arg)*))
        }
    };
}
pub(crate) use debug;

mod actions;
mod agent;
mod browser_host;
mod calls;
mod companion;
mod config;
mod connect;
mod context;
mod crisp;
mod crossing;
mod daemon;
#[cfg(target_os = "linux")]
mod desktop;
#[cfg(not(target_os = "linux"))]
#[path = "desktop_native.rs"]
mod desktop;
mod echo;
mod edit;
mod embed;
mod frames;
mod front;
mod funasr;
mod gui;
mod hands;
mod hardware;
mod hearing;
mod ipc;
mod keys;
mod large;
mod live;
mod mcp;
mod media;
mod memory;
#[cfg(target_os = "linux")]
mod mic;
#[cfg(not(target_os = "linux"))]
#[path = "mic_native.rs"]
mod mic;
mod os;
mod overlay;
mod pad;
mod parakeet;
mod pipe;
mod prepared;
mod private;
mod prompt;
mod providers;
mod qwen;
#[cfg(any(not(target_os = "linux"), test))]
mod resample;
mod risk;
mod route;
mod sense;
mod session;
mod setup;
mod sidecar;
mod stt;
mod system_stt;
mod tray;
mod update;
mod voice;
mod wake;
mod wishes;

use std::io::{BufRead, IsTerminal, Read, Write};
use std::process::{ExitCode, Stdio};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};

use ipc::{ListenMode, Reply, Request, Want};
use os::Quiet;
use wishes::Control;

const USAGE: &str = "\
gesit - say or type what you want; it sees the screen and does it

Open Gesit from the application menu (or run `gesit launch`): its settings
window opens, and Gesit itself sits in the system tray, shares the screen and
listens. Say what you want done. Closing the window leaves Gesit running.

Usage:
  gesit launch [--background]
                            start in the tray, listening, and open the settings
                            window (what the menu entry runs); --background
                            leaves the window closed (what starting at login runs)
  gesit settings            open the settings window
  gesit ask [options] <what you want>   run a request (reads stdin if no text)
      -f, --file <path>     attach a text file or image (repeatable)
      -c, --camera          attach a picture from the webcam
      -n, --no-screen       answer without looking at or touching the screen
      -v, --verbose         show timings for every step
  gesit listen [on|off]     turn voice input on or off (toggles without argument)
  gesit mode assistant|assist
                            what Gesit is there for. assistant: what you say
                            gets done. assist: it follows the talk and helps in
                            a panel that stays on top: what you can answer, what
                            was just said in plain words, the code to write; the
                            notes are written when the mode is left. (meeting
                            and coding, the two modes it was before, mean assist)
  gesit assist [--read <path>] [<what it is about>]
                            turn Assist on and say what you need help with: a
                            few words, a file or a folder to read, or both
  gesit meeting on|off      the same as mode assist, and back
  gesit panel               open the panel, or bring it to the front
  gesit tell <text>         as if typed into the panel: in Assist what you want
                            to say or a question, else a request
  gesit suggest [reply|plain|code]
                            in Assist: what helps now, or only what I could
                            answer, what was just said, the code to write
  gesit captions on|off     show what the computer plays as text on the bar
  gesit translate <language> | off
                            show those captions in another language
  gesit hear on|off         listen to what the computer plays, or stop
  gesit stop                stop what it is doing right now
  gesit approve | deny      answer a pending risky action
  gesit status              show what Gesit is doing
  gesit daemon              run in the foreground (normally started for you)
  gesit quit                stop the daemon
  gesit setup [--autostart | --no-autostart]
              [--parakeet | --qwen | --qwen-1.7b | --fun-asr |
               --vibevoice-asr | --qwen3-omni]
                            write a config, add Gesit to the application menu and
                            fetch the speech model; the flags turn starting at
                            login on or off, or download a speech engine and put
                            it to use: --parakeet (English, 450 MB, the one
                            Gesit starts with), --qwen (Qwen3-ASR 0.6B, 1 GB),
                            --qwen-1.7b (its larger model, 2.5 GB), --fun-asr
                            (Fun-ASR, 31 languages, 1.3 GB); on a computer that
                            can run them (`gesit doctor` says), --vibevoice-asr
                            (VibeVoice-ASR 8.3B, 9 GB) or --qwen3-omni
                            (Qwen3-Omni 30B-A3B, 20 GB), neither tried by Gesit
  gesit setup --pad         say what the game controller needs on this computer
  gesit setup --router [name]
                            download the model of the local router (experimental,
                            off until router.kind = \"local\"): d1-omni-600M by
                            Liquid AI, 410 MB, LFM Open License v1.0
                            (https://huggingface.co/LiquidAI/d1-omni-600M-GGUF/blob/main/LICENSE);
                            on a computer that can run them, d1-omni-2b or
                            d1-3b, by the same makers and licence, not tried by
                            Gesit; without a name, the one in the settings
  gesit setup --embedder [name]
                            download the embedder that matches the sound of what
                            was said to the commands at hand (experimental, off
                            until router.kind = \"embed\"): clap2-xxs, clap2-xs,
                            clap2-small, clap2-medium (by LAION, with clap.cpp)
                            or embeddinggemma-2 (by Google, with llama.cpp);
                            without a name, the one in the settings
  gesit setup --mcp [app]   say how Gesit is registered in your AI app: claude,
                            codex, opencode, antigravity, t3code, amp, herdr or
                            other; without a name, in all of them. It only says
                            it and changes nothing
  gesit setup --browser chrome|chromium|edge|brave|firefox
                            let that browser reach Gesit, and say how to load
                            the browser companion
  gesit mcp                 the server such an app starts, to see and work this
                            computer through Gesit
  gesit screens [--reshare] list the screens Gesit can look at; --reshare has
                            the desktop ask again which ones to share
  gesit memory              what Gesit remembers: how many rows, and of what
  gesit memory show <app>   the rows about one application
  gesit memory forget <app | words>
                            drop everything about an application of that name,
                            or else every row with all of these words in it
  gesit memory clear        empty the memory (one backup is kept beside it),
                            then find again what this computer is
  gesit memory ground       find again what this computer is and how it is used
  gesit doctor              check that everything Gesit needs is here
  gesit update              look whether there is a newer Gesit, and newer
                            versions of the AI apps on this computer; it says
                            so and installs nothing. Gesit never looks by itself
  gesit transcribe <file.wav>   hear a 16 kHz mono WAV as the microphone would be
                            heard, and print each request with its timing;
                            --words up,down looks for live commands instead,
                            and --sound has the embedder of the settings hear
                            each stretch beside the speech engine, as Gesit
                            does: which of the two acted, and when;
                            --detector level|neural and --smart-turn try the
                            two models of the voice settings on it
  gesit route \"<text>\" [--app <title>] [--commands a,b,c]
                            what the local router would do with something said,
                            and how long it takes to decide; nothing is done
  gesit route --sound <file.wav> --commands a,b,c
                            the same for the embedder of the settings, on a
                            recording: the two nearest commands, how near, what
                            it would do and how long it took; nothing is done
";

/// What the command line asked for.
#[derive(Debug, PartialEq)]
enum Command {
    Help,
    Version,
    Daemon,
    Launch {
        background: bool,
    },
    /// `pictures`: write a picture of each page there and close.
    Settings {
        pictures: Option<String>,
    },
    /// The panel's own window, which Gesit opens. `pictures` as above.
    PanelWindow {
        pictures: Option<String>,
    },
    Setup {
        autostart: Option<bool>,
        /// A speech engine to download and switch to.
        engine: Option<stt::Download>,
    },
    /// Says how to make the game controller possible.
    SetupPad,
    /// Downloads the local router's model.
    SetupRouter(Option<route::Decider>),
    /// Downloads an embedder, or the one in the settings.
    SetupEmbedder(Option<embed::Embedder>),
    /// Says how an AI app is told about `gesit mcp`.
    SetupMcp(Option<String>),
    /// Connects a browser and says how the companion is loaded.
    SetupBrowser(connect::Browser),
    /// The tools of Gesit for any AI app.
    Mcp,
    /// What a browser starts for its companion.
    BrowserHost,
    /// Asks the local router about something said, and does nothing.
    Route(route::RouteState),
    /// Asks the embedder about a recording, and does nothing.
    RouteSound {
        file: String,
        state: route::RouteState,
    },
    /// Says what the user wants help with, and turns Assist on.
    Assist {
        about: String,
        path: String,
    },
    /// `gesit cloud ...`, from when there was a Gesit Cloud: says that it has
    /// ended, for whoever still types it.
    CloudEnded,
    /// Writes pictures of the on-screen bar, to look at its design.
    OverlayPreview {
        dir: String,
    },
    /// Plays the on-screen bar's moments on the real screen.
    OverlayDemo,
    Doctor,
    /// Shows what is remembered, or drops some of it.
    Memory(memory::Wanted),
    /// Looks for newer versions, and only says what it found.
    Update,
    /// The tool an agent reaches the desktop with, for one request.
    Hands {
        token: String,
    },
    Transcribe {
        file: String,
        /// Live commands to look for in it.
        words: Option<String>,
        /// Instead of the one in the settings.
        detector: Option<config::Detector>,
        /// Also when the settings have it off.
        smart_turn: bool,
        /// With `words`: the embedder hears each stretch as well.
        sound: bool,
    },
    Send {
        request: Request,
        verbose: bool,
    },
}

fn parse_args(args: &[String]) -> Result<Command> {
    if browser_host::started_by_browser(args) {
        return Ok(Command::BrowserHost);
    }
    let Some(command) = args.first() else {
        return Ok(Command::Help);
    };
    let rest = &args[1..];
    let send = |request| {
        Ok(Command::Send {
            request,
            verbose: false,
        })
    };
    match command.as_str() {
        "help" | "-h" | "--help" => Ok(Command::Help),
        "version" | "-V" | "--version" => Ok(Command::Version),
        "daemon" => Ok(Command::Daemon),
        "launch" => match rest.first().map(String::as_str) {
            None => Ok(Command::Launch { background: false }),
            Some("--background") => Ok(Command::Launch { background: true }),
            Some(other) => bail!("launch takes --background, not \"{other}\""),
        },
        "settings" => match rest {
            [] => Ok(Command::Settings { pictures: None }),
            [flag, dir] if flag == "--pictures" => Ok(Command::Settings {
                pictures: Some(dir.clone()),
            }),
            _ => bail!("settings takes --pictures <directory> or nothing"),
        },
        "panel-window" => match rest {
            [] => Ok(Command::PanelWindow { pictures: None }),
            [flag, dir] if flag == "--pictures" => Ok(Command::PanelWindow {
                pictures: Some(dir.clone()),
            }),
            _ => bail!("panel-window takes --pictures <directory> or nothing"),
        },
        "panel" => send(Request::Panel),
        "suggest" => {
            let want = match rest.first().map(String::as_str) {
                None => Want::Best,
                Some("reply") => Want::Reply,
                Some("plain") => Want::Plain,
                Some("code") => Want::Code,
                Some(other) => bail!("suggest takes reply, plain or code, not \"{other}\""),
            };
            send(Request::Help { want })
        }
        "assist" => {
            let (mut path, mut words) = (String::new(), Vec::new());
            let mut rest = rest.iter();
            while let Some(arg) = rest.next() {
                if arg == "--read" {
                    let given = rest.next().context("--read needs a file or a folder")?;
                    path = std::path::absolute(given)?.to_string_lossy().into_owned();
                } else {
                    words.push(arg.as_str());
                }
            }
            Ok(Command::Assist {
                about: words.join(" "),
                path,
            })
        }
        "tell" => {
            let text = rest.join(" ");
            if text.trim().is_empty() {
                bail!("tell what? e.g. gesit tell \"saya setuju dengan usulan itu\"");
            }
            send(Request::Tell { text })
        }
        "mode" => {
            let wanted = rest.first().map(String::as_str).unwrap_or_default();
            let Some(mode) = wishes::Mode::named(wanted) else {
                bail!("mode takes assistant or assist");
            };
            send(Request::Hear {
                control: Control::Mode(mode),
            })
        }
        "overlay-preview" => Ok(Command::OverlayPreview {
            dir: rest
                .first()
                .context("overlay-preview needs a directory")?
                .clone(),
        }),
        "overlay-demo" => Ok(Command::OverlayDemo),
        "hands" => Ok(Command::Hands {
            token: rest
                .first()
                .context("hands is started by an agent that Gesit asked, not by hand")?
                .clone(),
        }),
        // By itself: it only says something and changes nothing.
        "setup" if rest == ["--pad"] => Ok(Command::SetupPad),
        "setup" if rest.first().is_some_and(|flag| flag == "--router") => match rest {
            [_] => Ok(Command::SetupRouter(None)),
            [_, name] => match route::Decider::named(name) {
                Some(decider) => Ok(Command::SetupRouter(Some(decider))),
                None => {
                    let known: Vec<&str> =
                        route::Decider::ALL.iter().map(|one| one.name()).collect();
                    bail!(
                        "setup --router takes {} or nothing, not \"{name}\"",
                        known.join(", ")
                    )
                }
            },
            _ => bail!("setup --router takes one name at most"),
        },
        "setup" if rest.first().is_some_and(|flag| flag == "--embedder") => match rest {
            [_] => Ok(Command::SetupEmbedder(None)),
            [_, name] => Ok(Command::SetupEmbedder(Some(embed::Embedder::named(name)?))),
            _ => bail!("setup --embedder takes one name at most"),
        },
        "setup" if rest.first().is_some_and(|flag| flag == "--mcp") => {
            let name = rest[1..].join(" ");
            Ok(Command::SetupMcp((!name.is_empty()).then_some(name)))
        }
        "setup" if rest.first().is_some_and(|flag| flag == "--browser") => match rest {
            [_, browser] => Ok(Command::SetupBrowser(connect::Browser::named(browser)?)),
            _ => bail!("setup --browser takes chrome, chromium, edge, brave or firefox"),
        },
        "mcp" => Ok(Command::Mcp),
        "browser-host" => Ok(Command::BrowserHost),
        "route" => {
            let mut state = route::RouteState::default();
            let (mut words, mut sound) = (Vec::new(), None);
            let mut rest = rest.iter();
            while let Some(arg) = rest.next() {
                match arg.as_str() {
                    "--sound" => {
                        sound = Some(rest.next().context("--sound needs a WAV file")?.clone());
                    }
                    "--app" => {
                        state.app =
                            Some(rest.next().context("--app needs a window title")?.clone());
                    }
                    "--commands" => {
                        let list = rest
                            .next()
                            .context("--commands needs words, with commas between them")?;
                        state.commands = list
                            .split(',')
                            .map(|word| word.trim().to_string())
                            .filter(|word| !word.is_empty())
                            .collect();
                    }
                    flag if flag.starts_with("--") => bail!("route does not know \"{flag}\""),
                    word => words.push(word.to_string()),
                }
            }
            state.transcript = words.join(" ");
            if let Some(file) = sound {
                if state.commands.is_empty() {
                    bail!(
                        "route --sound needs the commands, e.g. --commands \"new tab,close tab\""
                    );
                }
                return Ok(Command::RouteSound { file, state });
            }
            if state.transcript.trim().is_empty() {
                bail!("route what? e.g. gesit route \"go left\" --commands left,right");
            }
            Ok(Command::Route(state))
        }
        "setup" => {
            let (mut autostart, mut engine) = (None, None);
            for flag in rest {
                match flag.as_str() {
                    "--autostart" => autostart = Some(true),
                    "--no-autostart" => autostart = Some(false),
                    "--parakeet" => engine = Some(stt::Download::Parakeet),
                    "--qwen" => engine = Some(stt::Download::Qwen(config::QwenSize::Small)),
                    "--qwen-1.7b" => engine = Some(stt::Download::Qwen(config::QwenSize::Large)),
                    "--fun-asr" => engine = Some(stt::Download::FunAsr),
                    "--vibevoice-asr" => {
                        engine = Some(stt::Download::Large(config::LargeAsr::VibeVoice))
                    }
                    "--qwen3-omni" => {
                        engine = Some(stt::Download::Large(config::LargeAsr::QwenOmni))
                    }
                    other => bail!(
                        "setup takes --autostart, --no-autostart, --parakeet, --qwen, --qwen-1.7b, --fun-asr, --vibevoice-asr or --qwen3-omni, or --pad, --router, --embedder, --mcp or --browser by itself, not \"{other}\""
                    ),
                }
            }
            Ok(Command::Setup { autostart, engine })
        }
        "cloud" => Ok(Command::CloudEnded),
        "doctor" => Ok(Command::Doctor),
        "memory" => {
            let what = rest.get(1..).unwrap_or_default().join(" ");
            Ok(Command::Memory(match rest.first().map(String::as_str) {
                None => memory::Wanted::List,
                Some("show") if !what.is_empty() => memory::Wanted::Show(what),
                Some("forget") if !what.is_empty() => memory::Wanted::Forget(what),
                Some("clear") if what.is_empty() => memory::Wanted::Clear,
                Some("ground") if what.is_empty() => memory::Wanted::Ground,
                _ => bail!(
                    "memory takes nothing, show <app>, forget <app or words>, clear or ground"
                ),
            }))
        }
        "update" if rest.is_empty() => Ok(Command::Update),
        "update" => bail!("update takes nothing: it only looks, and installs nothing"),
        "transcribe" => {
            let mut rest = rest.iter();
            let file = rest.next().context("transcribe needs a WAV file")?.clone();
            let (mut words, mut detector, mut smart_turn, mut sound) = (None, None, false, false);
            while let Some(flag) = rest.next() {
                match flag.as_str() {
                    "--words" => {
                        words = Some(
                            rest.next()
                                .context("--words needs words, with commas between them")?
                                .clone(),
                        );
                    }
                    "--detector" => {
                        detector = Some(match rest.next().map(String::as_str) {
                            Some("level") => config::Detector::Level,
                            Some("neural") => config::Detector::Neural,
                            _ => bail!("--detector takes level or neural"),
                        });
                    }
                    "--smart-turn" => smart_turn = true,
                    "--sound" => sound = true,
                    other => bail!("transcribe does not know \"{other}\""),
                }
            }
            if words.is_some() && (detector.is_some() || smart_turn) {
                bail!("--words goes by itself: live commands have their own pauses");
            }
            if sound && words.is_none() {
                bail!("--sound goes with --words: the embedder only names live commands");
            }
            Ok(Command::Transcribe {
                file,
                words,
                detector,
                smart_turn,
                sound,
            })
        }
        "screens" => match rest {
            [] => send(Request::Screens { reshare: false }),
            [flag] if flag == "--reshare" => send(Request::Screens { reshare: true }),
            _ => bail!("screens takes --reshare or nothing"),
        },
        "stop" => send(Request::Stop),
        "status" => send(Request::Status),
        "quit" => send(Request::Quit),
        "approve" => send(Request::Approve { yes: true }),
        "deny" => send(Request::Approve { yes: false }),
        "listen" => {
            let mode = match rest.first().map(String::as_str) {
                None | Some("toggle") => ListenMode::Toggle,
                Some("on") => ListenMode::On,
                Some("off") => ListenMode::Off,
                Some(other) => bail!("listen takes on or off, not \"{other}\""),
            };
            send(Request::Listen { mode })
        }
        "captions" | "hear" | "meeting" => {
            let on = match rest.first().map(String::as_str) {
                Some("on" | "start") => true,
                Some("off" | "stop") => false,
                _ => bail!("{command} takes on or off"),
            };
            let control = match command.as_str() {
                "captions" => Control::Captions(on),
                "hear" => Control::HearComputer(on),
                _ => Control::Meeting(on),
            };
            send(Request::Hear { control })
        }
        "translate" => {
            let language = match rest.join(" ").trim() {
                "" => bail!("translate takes a language, such as English, or off"),
                "off" | "stop" | "none" => String::new(),
                language => language.to_string(),
            };
            send(Request::Hear {
                control: Control::Translate(language),
            })
        }
        "ask" => {
            let (mut files, mut words) = (Vec::new(), Vec::new());
            let (mut camera, mut screen, mut verbose) = (false, true, false);
            let mut rest = rest.iter();
            while let Some(arg) = rest.next() {
                match arg.as_str() {
                    "-f" | "--file" => {
                        let path = rest.next().context("--file needs a path")?;
                        let path = std::path::absolute(path)
                            .with_context(|| format!("bad path {path}"))?;
                        files.push(path.to_string_lossy().into_owned());
                    }
                    "-c" | "--camera" => camera = true,
                    "-n" | "--no-screen" => screen = false,
                    "-v" | "--verbose" => verbose = true,
                    "--" => words.extend(rest.by_ref().cloned()),
                    flag if flag.starts_with('-') && words.is_empty() => {
                        bail!("unknown option {flag}")
                    }
                    _ => words.push(arg.clone()),
                }
            }
            let request = Request::Ask {
                text: words.join(" "),
                files,
                camera,
                screen,
            };
            Ok(Command::Send { request, verbose })
        }
        other => bail!("unknown command \"{other}\" (see gesit help)"),
    }
}

fn running() -> bool {
    pipe::connect().is_ok()
}

/// Starts Gesit in the tray unless it is already there.
pub(crate) fn ensure_daemon() -> Result<()> {
    connect().map(drop)
}

/// What the application menu entry runs: Gesit in the tray, listening, and
/// its settings window on screen. `background` leaves the window closed, as
/// when Gesit starts at login.
fn launch(background: bool) -> Result<()> {
    // Opened from the menu before `gesit setup` ever ran: start from the
    // example config rather than from an error.
    setup::ensure_config()?;
    let started = ensure_daemon();
    if background {
        if let Err(e) = &started {
            // Nobody reads a terminal when this ran at login.
            daemon::notify("Gesit could not start", &format!("{e:#}"));
        }
        return started;
    }
    // The window opens either way: it is where a Gesit that cannot start
    // says why, and where that is put right.
    gui::run(started.err().map(|e| format!("{e:#}")), None)
}

/// Checks voice without a microphone: runs a recording through the same
/// speech detection and speech to text the microphone goes through, and
/// prints each request it would have heard, with how long the text took.
fn transcribe(
    file: &str,
    words: Option<&str>,
    detector: Option<config::Detector>,
    smart_turn: bool,
    sound: bool,
) -> Result<()> {
    use voice::{SAMPLE_RATE, Vad};

    let config = config::Config::load()?;
    let router = config.router.clone();
    let fast = config.voice.pace == config::Pace::Fast;
    let mut voice = config.voice;
    voice.detector = detector.unwrap_or(voice.detector);
    voice.smart_turn |= smart_turn;
    let bytes = std::fs::read(file).with_context(|| format!("could not read {file}"))?;
    let mut samples = voice::parse_wav(&bytes)?;
    // Enough silence for the last utterance to count as finished, also when
    // Smart Turn has more of it waited for.
    samples.resize(samples.len() + 4 * SAMPLE_RATE as usize, 0);
    if let Some(words) = words {
        return live_words(&voice, &samples, words, sound.then_some(&router));
    }
    let mut vad = Vad::new(&voice);
    if fast {
        vad.set_manner(voice::Manner::Fast);
    }
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()?;
    let http = providers::http_client()?;
    // A model that does not work ends this, where the microphone would go
    // on without it: it is the models that are being tried.
    let neural = voice.detector == config::Detector::Neural;
    let mut hearer = neural
        .then(|| sense::open_hearer(&runtime.block_on(sense::fetch(&http, &sense::HEARER))?))
        .transpose()?;
    let mut turn = voice
        .smart_turn
        .then(|| {
            let turn = sense::Turn::open(&runtime.block_on(sense::fetch(&http, &sense::TURN))?)?;
            anyhow::Ok(move |audio: &[i16]| turn.finished(audio))
        })
        .transpose()?;
    if voice.smart_turn && !voice.speculate {
        eprintln!("voice.speculate is off: without its short pause Smart Turn is never asked");
    }
    let utterances = sense::cut(
        &mut vad,
        &samples,
        hearer.as_mut().map(|model| model as sense::Ask),
        turn.as_mut().map(|model| model as sense::Ask),
        |line| eprintln!("{line}"),
    )?;
    if utterances.is_empty() {
        if neural {
            bail!("no voice found in {file}");
        }
        bail!("no speech found in {file} (voice.threshold decides what counts as speech)");
    }

    runtime.block_on(async {
        let loading = Instant::now();
        let mut last = 0;
        let engine = stt::Stt::open(&voice, &http, false, |done, total| {
            if done == 0 {
                eprintln!(
                    "Downloading the speech model ({} MB), once...",
                    total / 1_000_000
                );
            }
            let tenth = (done * 10).checked_div(total).unwrap_or(0);
            if tenth > last {
                last = tenth;
                eprintln!("  {}%", tenth * 10);
            }
        })
        .await?;
        eprintln!(
            "speech to text: {}, ready after {} ms",
            engine.label(),
            loading.elapsed().as_millis()
        );
        for (number, said) in utterances.into_iter().enumerate() {
            let (from, to) = (sense::seconds(said.from), sense::seconds(said.to));
            let started = Instant::now();
            let text = engine.transcribe(&voice, said.audio, None).await?;
            eprintln!(
                "utterance {}: {:.1} s of audio, {from:.2} to {to:.2} s, text after {} ms",
                number + 1,
                to - from,
                started.elapsed().as_millis()
            );
            println!("{text}");
        }
        Ok(())
    })
}

/// The same for live commands: prints each word that would have been acted
/// on, when it was said and how long it took to make out. With `router`, the
/// embedder hears each stretch beside the speech engine, as in Gesit: at a
/// pause the one that names a command first acts, the embedder only on a
/// stretch as short as one command (`Live::by_sound`); at the end of what
/// was said, what is left goes both ways again, without that limit.
fn live_words(
    voice: &config::Voice,
    samples: &[i16],
    words: &str,
    router: Option<&config::Routing>,
) -> Result<()> {
    use live::{Does, Live, Said};
    use voice::{FRAME, Manner, SAMPLE_RATE, Vad, VadEvent};

    let words = words
        .split(',')
        .map(|word| (word.trim().to_string(), Does::Keys("space".into())))
        .collect();
    let live = Live::new(&words)?;
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?
        .block_on(async {
            let http = providers::http_client()?;
            let engine = stt::Stt::open(voice, &http, false, |_, _| {}).await?;
            eprintln!("speech to text: {}", engine.label());
            let embed = match router {
                Some(router) => Some((embed::Embed::open(router, &http, None).await?, router)),
                None => None,
            };
            let mut vad = Vad::new(voice);
            vad.set_manner(Manner::Words);
            let frames = samples.as_chunks::<FRAME>().0;
            // A pause since the start or the last cut was no command
            // (`Takes::went_on`'s neighbour, `paused_in_it`).
            let mut paused_in_it = false;
            for (at_frame, frame) in frames.iter().enumerate() {
                let event = vad.feed(frame);
                if matches!(
                    event,
                    Some(VadEvent::Started | VadEvent::Ended { .. } | VadEvent::Dropped)
                ) {
                    paused_in_it = false;
                }
                let (audio, pause) = match event {
                    Some(VadEvent::Paused(audio)) => (audio, true),
                    Some(VadEvent::Ended { audio, .. }) if embed.is_some() => (audio, false),
                    _ => continue,
                };
                let clip = vad.clip(audio);
                let voiced = clip.voiced_ms();
                let last = clip.voiced.last().copied().unwrap_or(clip.end);
                let at = last as f64 / SAMPLE_RATE as f64;
                // How long the silence was waited for before anything began.
                let waited = (clip.end - last) * 1000 / u64::from(SAMPLE_RATE);
                let started = Instant::now();
                let by_words = async {
                    let ask = |words: Option<String>| {
                        let (engine, audio) = (&engine, clip.audio.clone());
                        async move { engine.transcribe(voice, audio, words.as_deref()).await }
                    };
                    // At the end it is heard as any sentence is.
                    let made = if pause {
                        live::transcript(&live, voiced, ask).await
                    } else {
                        ask(None).await.map(|text| (text, None))
                    };
                    (made, started.elapsed().as_millis())
                };
                let by_sound = async {
                    let (embed, router) = embed.as_ref()?;
                    let state = route::RouteState {
                        commands: live.words(),
                        audio: Some(route::recording(&clip.audio)),
                        ..route::RouteState::default()
                    };
                    let limit = Duration::from_millis(router.timeout_ms);
                    let scores = tokio::time::timeout(limit, embed.scores(&state)).await;
                    let ms = started.elapsed().as_millis();
                    Some(match scores {
                        Ok(Ok(Some(scores))) => {
                            let decision = embed::matched(&scores.ranked, scores.limits);
                            (Some((decision, scores.ranked)), ms)
                        }
                        Ok(Ok(None)) => (None, ms),
                        Ok(Err(e)) => {
                            eprintln!("the embedder failed: {e:#}");
                            (None, ms)
                        }
                        Err(_) => (None, ms),
                    })
                };
                let ((made, words_ms), sound) = tokio::join!(by_words, by_sound);
                let (text, again) = made?;
                if let Some(heard) = again {
                    println!("{at:.2} {heard} words, asked again without the expected ones");
                }
                let said = live.read(&text, voiced);
                let Some((decided, sound_ms)) = sound else {
                    match said {
                        Some(Said::Commands(hits)) => {
                            vad.consume(clip.end);
                            let hits: Vec<String> =
                                hits.into_iter().map(|(word, _)| word).collect();
                            println!("{at:.2} {} ({words_ms} ms)", hits.join(" "));
                        }
                        Some(Said::Stop) => println!("{at:.2} stop ({words_ms} ms)"),
                        Some(Said::TooMany) => {
                            vad.consume(clip.end);
                            println!("{at:.2} - too many words, none taken ({words_ms} ms)");
                        }
                        None => println!("{at:.2} - heard \"{text}\" ({words_ms} ms)"),
                    }
                    continue;
                };
                // What each of the two would carry out.
                let named = decided.as_ref().and_then(|(decision, _)| match &decision.route {
                    route::Route::Direct(command) => Some(command.clone()),
                    _ => None,
                });
                let from_sound = named.as_deref().and_then(|command| {
                    if pause {
                        live.by_sound(command, voiced).map(|(word, _)| word)
                    } else {
                        Some(command.to_string())
                    }
                });
                let from_words = match &said {
                    Some(Said::Commands(hits)) => Some(
                        hits.iter()
                            .map(|(word, _)| word.as_str())
                            .collect::<Vec<_>>()
                            .join(" "),
                    ),
                    _ => None,
                };
                // The user went on speaking before the embedder answered:
                // Gesit leaves the stretch to its words then (`Takes::went_on`).
                let mut ahead = vad.clone();
                let went_on = pause
                    && frames[at_frame + 1..]
                        .iter()
                        .take((sound_ms / 20) as usize)
                        .any(|frame| matches!(ahead.feed(frame), Some(VadEvent::Resumed)));
                let unbroken = !paused_in_it;
                let from_sound = from_sound.filter(|_| !went_on && unbroken);
                let sound_first = sound_ms < words_ms;
                let (acted, road, ms) = match (from_sound, from_words) {
                    (Some(word), _) if sound_first => (Some(word), "by sound", sound_ms),
                    (_, Some(words)) => (Some(words), "by words", words_ms),
                    (Some(word), None) if !pause => (Some(word), "by sound", sound_ms),
                    _ => (None, "", 0),
                };
                if acted.is_some() || matches!(said, Some(Said::TooMany)) {
                    vad.consume(clip.end);
                    paused_in_it = false;
                } else if pause {
                    paused_in_it = true;
                }
                let when = if pause { "pause" } else { "end" };
                let outcome = match &acted {
                    Some(word) => format!(
                        "{word} {road}, {} ms after the voice",
                        u128::from(waited) + ms
                    ),
                    None => "-".to_string(),
                };
                let heard_by_sound = match &decided {
                    Some((decision, ranked)) => {
                        let best = ranked.first().map_or("", |(command, _)| command.as_str());
                        let what = match &named {
                            Some(command) if pause && live.by_sound(command, voiced).is_none() => {
                                format!("direct \"{command}\", too long for one command")
                            }
                            Some(command) if pause && !unbroken => {
                                format!("direct \"{command}\", but with a pause in it")
                            }
                            Some(command) if went_on => {
                                format!("direct \"{command}\", but the voice went on")
                            }
                            Some(command) => format!("direct \"{command}\""),
                            None => format!("think (nearest \"{best}\")"),
                        };
                        let ahead = match ranked.get(..2) {
                            Some([(_, first), (_, second)]) => first - second,
                            _ => 0.0,
                        };
                        format!("{what} {:.2}, {ahead:.3} ahead", decision.confidence)
                    }
                    None => "nothing".to_string(),
                };
                println!(
                    "{at:.2} {when} {voiced} ms voiced: {outcome} | sound {sound_ms} ms: {heard_by_sound} | words {words_ms} ms: \"{text}\""
                );
            }
            Ok(())
        })
}

fn connect() -> Result<pipe::Client> {
    if let Ok(stream) = pipe::connect() {
        return Ok(stream);
    }
    // Not running: start it and wait until it answers.
    config::Config::load()?;
    let state = config::state_dir();
    private::folder(&state)?;
    let log_path = state.join("daemon.log");
    let log_file = private::create(&log_path)?;
    std::process::Command::new(os::own_program()?)
        .arg("daemon")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(log_file)
        .quiet()
        .spawn()
        .context("could not start the gesit daemon")?;
    let deadline = Instant::now() + daemon::START_TIMEOUT;
    while Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
        if let Ok(stream) = pipe::connect() {
            return Ok(stream);
        }
    }
    bail!("the gesit daemon did not start; see {}", log_path.display())
}

fn send_once(request: &Request) -> Result<Reply> {
    let mut stream = connect()?;
    let mut line = serde_json::to_vec(request)?;
    line.push(b'\n');
    stream.write_all(&line)?;
    let mut reply = String::new();
    std::io::BufReader::new(stream).read_line(&mut reply)?;
    Ok(serde_json::from_str(&reply)?)
}

/// Sends a request and prints replies until the final one.
fn converse(mut request: Request, verbose: bool) -> Result<ExitCode> {
    if let Request::Ask { text, .. } = &mut request {
        if text.trim().is_empty() && !std::io::stdin().is_terminal() {
            std::io::stdin().read_to_string(text)?;
        }
        if text.trim().is_empty() {
            bail!("ask what? e.g. gesit ask \"open the calculator\"");
        }
    }
    let mut stream = connect()?;
    let mut line = serde_json::to_vec(&request)?;
    line.push(b'\n');
    stream.write_all(&line)?;

    for line in std::io::BufReader::new(stream).lines() {
        let line = line?;
        let reply: Reply = serde_json::from_str(&line).context("bad reply from the daemon")?;
        match reply {
            Reply::Status(text) => {
                if verbose {
                    eprintln!("  {text}");
                }
            }
            Reply::Say(text) => println!("{text}"),
            Reply::Confirm(text) => {
                if std::io::stdin().is_terminal() {
                    eprint!("Allow: {text}? [y/N] ");
                    let mut answer = String::new();
                    std::io::stdin().read_line(&mut answer)?;
                    let yes = matches!(answer.trim(), "y" | "Y" | "yes");
                    // Already answered elsewhere is fine.
                    let _ = send_once(&Request::Approve { yes });
                } else {
                    eprintln!("Waiting for approval: {text} (gesit approve | gesit deny)");
                }
            }
            Reply::Done(text) => {
                if !text.is_empty() {
                    println!("{text}");
                }
                return Ok(ExitCode::SUCCESS);
            }
            Reply::Error(text) => {
                eprintln!("gesit: {text}");
                return Ok(ExitCode::FAILURE);
            }
        }
    }
    bail!("the daemon closed the connection")
}

fn run(command: Command) -> Result<ExitCode> {
    match command {
        Command::Help => print!("{USAGE}"),
        Command::Version => println!("gesit {}", env!("CARGO_PKG_VERSION")),
        Command::Setup { autostart, engine } => {
            // A larger model this computer cannot run is refused before
            // anything is written.
            if let Some(engine) = engine {
                setup::may_fetch(engine)?;
            }
            setup::setup(autostart)?;
            if let Some(engine) = engine {
                setup::fetch_engine(engine)?;
            }
        }
        Command::SetupPad => println!("{}", setup::pad_steps()),
        Command::SetupRouter(wanted) => setup::fetch_router(wanted)?,
        Command::SetupEmbedder(embedder) => setup::fetch_embedder(embedder)?,
        Command::SetupMcp(app) => println!("{}", connect::mcp_steps(app.as_deref())?),
        Command::SetupBrowser(browser) => println!("{}", connect::set_up_browser(browser)?),
        Command::Mcp => mcp::serve()?,
        Command::BrowserHost => browser_host::serve()?,
        Command::Route(state) => route::command(&state)?,
        Command::RouteSound { file, state } => embed::command(std::path::Path::new(&file), state)?,
        Command::CloudEnded => println!("Gesit Cloud has ended: Gesit is free, with your own AI."),
        Command::Launch { background } => launch(background)?,
        Command::Settings { pictures } => {
            let pictures = match pictures {
                Some(dir) => {
                    std::fs::create_dir_all(&dir)
                        .with_context(|| format!("could not create {dir}"))?;
                    Some(std::path::PathBuf::from(dir))
                }
                None => None,
            };
            gui::run(None, pictures)?;
        }
        Command::PanelWindow { pictures } => {
            let pictures = match pictures {
                Some(dir) => {
                    std::fs::create_dir_all(&dir)
                        .with_context(|| format!("could not create {dir}"))?;
                    Some(std::path::PathBuf::from(dir))
                }
                None => None,
            };
            gui::panel::run(pictures)?;
        }
        Command::OverlayPreview { dir } => overlay::preview(std::path::Path::new(&dir))?,
        Command::OverlayDemo => {
            let (edge, theme) = config::Config::load().map_or_else(
                |_| (config::Edge::Bottom, config::Theme::default()),
                |config| (config.app.overlay_position, config.app.theme),
            );
            overlay::demo(edge, theme)?;
        }
        Command::Transcribe {
            file,
            words,
            detector,
            smart_turn,
            sound,
        } => transcribe(&file, words.as_deref(), detector, smart_turn, sound)?,
        Command::Hands { token } => hands::serve(&token)?,
        Command::Doctor => {
            let all_required = setup::doctor();
            if let Ok(config) = config::Config::load() {
                sense::doctor(&config.voice);
            }
            if !all_required {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::Memory(wanted) => memory::command(&wanted)?,
        Command::Update => update::command()?,
        Command::Daemon => {
            // Two workers: the daemon waits on I/O almost all the time.
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()?
                .block_on(daemon::run())?;
        }
        // Stopping or asking after something that is not running must not
        // start it first.
        Command::Send {
            request: Request::Stop | Request::Quit,
            ..
        } if !running() => println!("gesit is not running"),
        Command::Send {
            request: Request::Status,
            ..
        } if !running() => {
            println!("not running");
            return Ok(ExitCode::FAILURE);
        }
        Command::Assist { about, path } => {
            if !(about.is_empty() && path.is_empty()) {
                let control = Control::Context { about, path };
                let code = converse(Request::Hear { control }, false)?;
                if code != ExitCode::SUCCESS {
                    return Ok(code);
                }
            }
            let control = Control::Mode(wishes::Mode::Assist);
            return converse(Request::Hear { control }, false);
        }
        Command::Send { request, verbose } => return converse(request, verbose),
    }
    Ok(ExitCode::SUCCESS)
}

/// A Mac opens an application by running the program inside its bundle
/// with nothing after it. That is the menu entry of that system, so it
/// means what `gesit launch` means.
fn opened_as_app(program: &std::path::Path, args: &[String]) -> bool {
    args.is_empty() && program.to_string_lossy().contains(".app/Contents/MacOS/")
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if std::env::current_exe().is_ok_and(|program| opened_as_app(&program, &args)) {
        args.push("launch".into());
    }
    match parse_args(&args).and_then(run) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("gesit: {e:#}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(line: &str) -> Vec<String> {
        line.split_whitespace().map(str::to_string).collect()
    }

    #[test]
    fn no_arguments_shows_help() {
        assert_eq!(parse_args(&[]).unwrap(), Command::Help);
    }

    #[test]
    fn a_mac_application_opened_from_the_finder_launches() {
        let bundled = std::path::Path::new("/Users/u/Applications/Gesit.app/Contents/MacOS/gesit");
        assert!(opened_as_app(bundled, &[]));
        // Asked for something: that is what it does.
        assert!(!opened_as_app(bundled, &args("status")));
        assert!(!opened_as_app(
            std::path::Path::new("/usr/local/bin/gesit"),
            &[]
        ));
    }

    #[test]
    fn ask_collects_words_and_options() {
        let command = parse_args(&args("ask -v --camera -n open the settings")).unwrap();
        assert_eq!(
            command,
            Command::Send {
                request: Request::Ask {
                    text: "open the settings".into(),
                    files: vec![],
                    camera: true,
                    screen: false,
                },
                verbose: true,
            }
        );
    }

    #[test]
    fn ask_makes_file_paths_absolute() {
        let Command::Send {
            request: Request::Ask { files, .. },
            ..
        } = parse_args(&args("ask -f notes.md summarize this")).unwrap()
        else {
            panic!("expected ask")
        };
        let file = std::path::Path::new(&files[0]);
        assert!(
            file.is_absolute() && file.ends_with("notes.md"),
            "{files:?}"
        );
    }

    #[test]
    fn words_that_look_like_options_are_kept_once_text_started() {
        let Command::Send {
            request: Request::Ask { text, .. },
            ..
        } = parse_args(&args("ask type -5 in the box")).unwrap()
        else {
            panic!("expected ask")
        };
        assert_eq!(text, "type -5 in the box");
    }

    #[test]
    fn memory_is_listed_shown_and_forgotten() {
        use memory::Wanted;
        let wanted = |line: &str| parse_args(&args(line)).map_err(drop);
        assert_eq!(wanted("memory"), Ok(Command::Memory(Wanted::List)));
        assert_eq!(
            wanted("memory show Google Chrome"),
            Ok(Command::Memory(Wanted::Show("Google Chrome".into())))
        );
        assert_eq!(
            wanted("memory forget Kdenlive"),
            Ok(Command::Memory(Wanted::Forget("Kdenlive".into())))
        );
        assert_eq!(wanted("memory clear"), Ok(Command::Memory(Wanted::Clear)));
        assert_eq!(wanted("memory ground"), Ok(Command::Memory(Wanted::Ground)));
        for wrong in [
            "memory show",
            "memory forget",
            "memory drop x",
            "memory clear all",
        ] {
            assert_eq!(wanted(wrong), Err(()), "{wrong}");
        }
    }

    #[test]
    fn launch_and_setup_flags_parse() {
        assert_eq!(
            parse_args(&args("launch")).unwrap(),
            Command::Launch { background: false }
        );
        assert_eq!(
            parse_args(&args("launch --background")).unwrap(),
            Command::Launch { background: true }
        );
        assert!(parse_args(&args("launch --loudly")).is_err());
        assert_eq!(
            parse_args(&args("settings")).unwrap(),
            Command::Settings { pictures: None }
        );
        assert_eq!(
            parse_args(&args("settings --pictures /tmp/w")).unwrap(),
            Command::Settings {
                pictures: Some("/tmp/w".into())
            }
        );
        assert!(parse_args(&args("settings --pictures")).is_err());
        assert_eq!(
            parse_args(&args("setup")).unwrap(),
            Command::Setup {
                autostart: None,
                engine: None
            }
        );
        assert_eq!(
            parse_args(&args("setup --autostart")).unwrap(),
            Command::Setup {
                autostart: Some(true),
                engine: None
            }
        );
        assert_eq!(
            parse_args(&args("setup --no-autostart --qwen")).unwrap(),
            Command::Setup {
                autostart: Some(false),
                engine: Some(stt::Download::Qwen(config::QwenSize::Small))
            }
        );
        assert_eq!(
            parse_args(&args("setup --qwen-1.7b")).unwrap(),
            Command::Setup {
                autostart: None,
                engine: Some(stt::Download::Qwen(config::QwenSize::Large))
            }
        );
        for wanted in [
            stt::Download::Parakeet,
            stt::Download::FunAsr,
            stt::Download::Large(config::LargeAsr::VibeVoice),
            stt::Download::Large(config::LargeAsr::QwenOmni),
        ] {
            assert_eq!(
                parse_args(&args(&format!("setup {}", wanted.flag()))).unwrap(),
                Command::Setup {
                    autostart: None,
                    engine: Some(wanted)
                }
            );
        }
        assert!(parse_args(&args("setup --everything")).is_err());
        assert_eq!(parse_args(&args("setup --pad")).unwrap(), Command::SetupPad);
        assert!(parse_args(&args("setup --pad --qwen")).is_err());
        assert_eq!(
            parse_args(&args("setup --router")).unwrap(),
            Command::SetupRouter(None)
        );
        assert_eq!(
            parse_args(&args("setup --router d1-3b")).unwrap(),
            Command::SetupRouter(Some(route::Decider::D1x3b))
        );
        assert!(parse_args(&args("setup --router d1-27b")).is_err());
        assert_eq!(
            parse_args(&args("setup --embedder")).unwrap(),
            Command::SetupEmbedder(None)
        );
        assert_eq!(
            parse_args(&args("setup --embedder clap2-small")).unwrap(),
            Command::SetupEmbedder(Some(embed::Embedder::Clap2Small))
        );
        assert!(parse_args(&args("setup --embedder clap3")).is_err());
    }

    #[test]
    fn ai_apps_and_browsers_are_connected_by_name() {
        assert_eq!(
            parse_args(&args("setup --mcp")).unwrap(),
            Command::SetupMcp(None)
        );
        assert_eq!(
            parse_args(&args("setup --mcp claude code")).unwrap(),
            Command::SetupMcp(Some("claude code".into()))
        );
        assert_eq!(
            parse_args(&args("setup --browser firefox")).unwrap(),
            Command::SetupBrowser(connect::Browser::Firefox)
        );
        assert!(parse_args(&args("setup --browser")).is_err());
        assert!(parse_args(&args("setup --browser lynx")).is_err());
        assert_eq!(parse_args(&args("mcp")).unwrap(), Command::Mcp);
        assert_eq!(
            parse_args(&args("browser-host")).unwrap(),
            Command::BrowserHost
        );
        assert_eq!(
            parse_args(&args("chrome-extension://abc/")).unwrap(),
            Command::BrowserHost
        );
    }

    #[test]
    fn the_router_is_tried_on_what_is_written_after_it() {
        assert_eq!(
            parse_args(&args("route go left --app 2048 --commands left,right,")).unwrap(),
            Command::Route(route::RouteState {
                transcript: "go left".into(),
                app: Some("2048".into()),
                commands: vec!["left".into(), "right".into()],
                ..route::RouteState::default()
            })
        );
        assert!(parse_args(&args("route")).is_err());
        assert!(parse_args(&args("route --app")).is_err());
        assert!(parse_args(&args("route left --loud")).is_err());
        assert_eq!(
            parse_args(&args("route --sound a.wav --commands new,close")).unwrap(),
            Command::RouteSound {
                file: "a.wav".into(),
                state: route::RouteState {
                    commands: vec!["new".into(), "close".into()],
                    ..route::RouteState::default()
                }
            }
        );
        assert!(parse_args(&args("route --sound a.wav")).is_err());
        assert!(parse_args(&args("route --sound")).is_err());
    }

    #[test]
    fn looking_for_updates_takes_nothing() {
        assert_eq!(parse_args(&args("update")).unwrap(), Command::Update);
        assert!(parse_args(&args("update --install")).is_err());
    }

    #[test]
    fn the_bar_can_be_drawn_to_files_or_played() {
        assert_eq!(
            parse_args(&args("overlay-preview /tmp/bar")).unwrap(),
            Command::OverlayPreview {
                dir: "/tmp/bar".into()
            }
        );
        assert!(parse_args(&args("overlay-preview")).is_err());
        assert_eq!(
            parse_args(&args("overlay-demo")).unwrap(),
            Command::OverlayDemo
        );
    }

    #[test]
    fn transcribe_needs_a_file() {
        assert_eq!(
            parse_args(&args("transcribe speech.wav")).unwrap(),
            Command::Transcribe {
                file: "speech.wav".into(),
                words: None,
                detector: None,
                smart_turn: false,
                sound: false,
            }
        );
        assert_eq!(
            parse_args(&args("transcribe speech.wav --words up,down")).unwrap(),
            Command::Transcribe {
                file: "speech.wav".into(),
                words: Some("up,down".into()),
                detector: None,
                smart_turn: false,
                sound: false,
            }
        );
        assert_eq!(
            parse_args(&args(
                "transcribe speech.wav --smart-turn --detector neural"
            ))
            .unwrap(),
            Command::Transcribe {
                file: "speech.wav".into(),
                words: None,
                detector: Some(config::Detector::Neural),
                smart_turn: true,
                sound: false,
            }
        );
        assert!(matches!(
            parse_args(&args("transcribe speech.wav --words up,down --sound")).unwrap(),
            Command::Transcribe { sound: true, .. }
        ));
        assert!(parse_args(&args("transcribe speech.wav --sound")).is_err());
        assert!(parse_args(&args("transcribe speech.wav --detector ears")).is_err());
        assert!(parse_args(&args("transcribe speech.wav --words up --smart-turn")).is_err());
        assert!(parse_args(&args("transcribe")).is_err());
    }

    #[test]
    fn unknown_commands_and_options_are_errors() {
        assert!(parse_args(&args("dance")).is_err());
        assert!(parse_args(&args("ask --fast go")).is_err());
        assert!(parse_args(&args("listen maybe")).is_err());
    }

    #[test]
    fn gesit_cloud_has_ended_whatever_is_asked_of_it() {
        for line in [
            "cloud",
            "cloud connect",
            "cloud status",
            "cloud disconnect now",
        ] {
            assert_eq!(parse_args(&args(line)).unwrap(), Command::CloudEnded);
        }
    }

    #[test]
    fn simple_commands_map_to_requests() {
        for (line, reshare) in [("screens", false), ("screens --reshare", true)] {
            assert_eq!(
                parse_args(&args(line)).unwrap(),
                Command::Send {
                    request: Request::Screens { reshare },
                    verbose: false
                }
            );
        }
        assert!(parse_args(&args("screens --all")).is_err());
        assert_eq!(
            parse_args(&args("deny")).unwrap(),
            Command::Send {
                request: Request::Approve { yes: false },
                verbose: false
            }
        );
        assert_eq!(
            parse_args(&args("listen")).unwrap(),
            Command::Send {
                request: Request::Listen {
                    mode: ListenMode::Toggle
                },
                verbose: false
            }
        );
    }

    #[test]
    fn meetings_captions_and_translation_are_one_command_each() {
        let hear = |line: &str| match parse_args(&args(line)) {
            Ok(Command::Send {
                request: Request::Hear { control },
                ..
            }) => Some(control),
            _ => None,
        };
        assert_eq!(hear("meeting on"), Some(Control::Meeting(true)));
        assert_eq!(
            hear("mode coding"),
            Some(Control::Mode(wishes::Mode::Assist))
        );
        assert_eq!(
            hear("mode rapat"),
            Some(Control::Mode(wishes::Mode::Assist))
        );
        assert_eq!(
            parse_args(&args("assist --read /tmp/agenda.md the weekly")).unwrap(),
            Command::Assist {
                about: "the weekly".into(),
                path: std::path::absolute("/tmp/agenda.md")
                    .unwrap()
                    .to_string_lossy()
                    .into_owned(),
            }
        );
        assert!(parse_args(&args("assist --read")).is_err());
        assert!(parse_args(&args("suggest loudly")).is_err());
        assert_eq!(hear("mode"), None);
        assert_eq!(hear("mode party"), None);
        assert_eq!(hear("meeting stop"), Some(Control::Meeting(false)));
        assert_eq!(hear("captions on"), Some(Control::Captions(true)));
        assert_eq!(hear("hear off"), Some(Control::HearComputer(false)));
        assert_eq!(
            hear("translate Bahasa Indonesia"),
            Some(Control::Translate("Bahasa Indonesia".into()))
        );
        assert_eq!(
            hear("translate off"),
            Some(Control::Translate(String::new()))
        );
        assert_eq!(hear("meeting"), None);
        assert_eq!(hear("translate"), None);
    }
}

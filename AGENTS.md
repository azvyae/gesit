# Gesit · AGENTS.md

Gesit is a desktop agent: the user says or types a request, Gesit sees the screen and acts with the pointer and keyboard. One Rust binary, model-agnostic. Made on and for Linux; the same source builds for macOS and Windows, where it has not been run yet. Product and architecture: `README.md`.

## Commands

```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test                      # unit tests, no desktop or network needed
cargo build --release           # heavy: ask first (global rule)
cargo clippy --all-targets --no-default-features -- -D warnings   # the build without whisper.cpp must stay clean too
cargo clippy --all-targets --no-default-features --target x86_64-pc-windows-gnu -- -D warnings   # type-checks the Windows code from Linux; same with aarch64-apple-darwin. Needs the rustup target and a cross C compiler in CC_<target> and AR_<target> (zig cc works). Heavy: ask first
cargo clippy --all-targets --features vulkan -- -D warnings   # Whisper on the graphics card; needs libvulkan-dev and glslc. Heavy: ask first
./install.sh                    # release build + install to ~/.local/bin + gesit setup
gesit doctor                    # checks the runtime tools on this machine
gesit update                    # asks GitHub and the AI apps' makers for newer versions and says what it found; installs nothing
gesit screens --reshare         # drops the saved portal token and has the desktop ask which screens to share (ask first)
gesit setup --pad               # prints, never runs, what lets Gesit add a game controller
gesit transcribe file.wav       # speech to text on a 16 kHz mono WAV, with timing; no microphone needed
gesit transcribe file.wav --detector neural --smart-turn  # the same through the two models of src/sense.rs: where each utterance was cut, and Smart Turn's score at each pause
gesit transcribe file.wav --words up,down  # the same for live commands: each word that would have been acted on
gesit overlay-preview <dir>     # draws the on-screen bar's moments to JPEG files, in every theme: look at them after changing its drawing
gesit overlay-demo              # plays the bar's moments on the real screen (ask first: it draws on the user's desktop)
gesit panel-window --pictures <dir> # opens the panel with made-up boards, writes a JPEG of each look, closes (ask first)
gesit settings --pictures <dir> # opens the settings window, writes a JPEG of each page in a window twice as tall, closes (ask first); GESIT_THEME=light|dark picks the theme
```

## Layout

| Path | Holds |
| --- | --- |
| `src/main.rs` | Command line parsing, the client side of the socket, `launch` (tray plus settings window) |
| `src/daemon.rs` | The background process: tray, socket, the one running task and the spoken requests that wait behind it, voice loop |
| `src/agent.rs` | The request loop: stream the reply, run actions as lines complete, wait for the screen to settle |
| `src/actions.rs` | The JSON-lines action protocol, the unwrapping of actions a model wrote as tool-call tags (`Unwrap`), and coordinate mapping |
| `src/desktop.rs` | Linux: XDG portal session, one stream for each shared screen (through `gst-launch-1.0`) and pointer/keyboard input |
| `src/desktop_native.rs` | Windows and macOS: the same interface as `desktop.rs`, over `xcap` (screen) and `enigo` (input) |
| `src/pad.rs` | The game controller (`pad`): reading and checking the action, and the virtual Xbox 360 pad, through uinput on Linux and ViGEmBus on Windows; macOS has none |
| `src/mic.rs`, `src/mic_native.rs` | The microphone: `pw-record` on Linux, `cpal` elsewhere |
| `src/resample.rs` | Any microphone format to 16 kHz mono frames (used off Linux, tested everywhere) |
| `src/os.rs` | What each system does its own way with its own tools: notifications, the approval question, opening a file, light or dark, the lock check, fallback fonts, hiding console windows |
| `src/pipe.rs` | The connection between the command, the settings window and the daemon: a Unix socket, or a named pipe on Windows |
| `src/frames.rs` | Newest-frame store, change detection, the settle rule and its exception for a screen that never rests (`is_moving`), waiting for a part of the screen to change (`wait_changed`), comparing less while nobody needs it (`attend`), several screens into one store (`Feed`), JPEG |
| `src/front.rs` | The window in front, by its title and application: Windows, macOS and X11; Wayland does not say |
| `src/voice.rs` | Speech detection with the early-pause event and, with live commands on, looks at speech that does not pause; WAV, the OpenAI-compatible speech-to-text client |
| `src/sense.rs` | Two optional models on the sound itself, run with `tract`: Silero VAD (`Hearer`, is this a voice) and Smart Turn (`Turn`, has the user finished) with its log-mel front end; the thread each has (`Worker`), and the two around the detector (`Senses`) |
| `src/stt.rs` | Speech to text: the engine choice, whisper.cpp in process (`local-stt` feature), model catalogue and download, transcript cleaning, wake word |
| `src/sidecar.rs` | Speech engines that run as their own program: download, unpack, start on 127.0.0.1, wait for health; the record that lets a server be taken over or stopped (`Record`, `reap`) |
| `src/qwen.rs` | The Qwen3-ASR engine: its two model sizes, llama.cpp's server, and how it is asked (languages to keep to, names to expect) |
| `src/crisp.rs` | CrispASR's server, one fixed release with checksums for each system, and what the engines that run in it share: their model file (`Model`), downloading, starting |
| `src/parakeet.rs` | The Parakeet Unified English engine: its model file |
| `src/cohere.rs` | The Cohere Transcribe 2.0 engine: its two model sizes, the languages it knows (`knows`, `gap`), and the names to expect, which its server reads from a file when it starts |
| `src/update.rs` | `gesit update` and the Updates part of the About page: comparing versions, the newest release on GitHub, the newest version of each AI app |
| `src/context.rs` | What is on the computer: installed applications and starting one, finding and reading files, skills, the note the model gets before a request. `World` is the real computer or, in tests, a made-up one |
| `src/memory.rs` | What Gesit remembers between requests: facts and words in one Markdown file the model adds to; reading Claude Code's memory indexes |
| `src/wishes.rs` | Settings changed by asking (`set`): the short list of keys a model may change, and what takes effect at once (`Control`) |
| `src/live.rs` | Live commands: the words agreed on for a while and what each does (`Live`), the same word in English and Indonesian (`SAME`), a word heard a letter off (`snap`), and the order the stretches of speech are looked at in (`Takes`) |
| `src/prepared.rs` | Live commands kept for the next time the same game or player is in front (`Shelf`) |
| `src/echo.rs` | Takes what the computer plays out of what the microphone hears: WebRTC's echo canceller on a thread of its own (`Cleaner`) and where the computer's sound goes in (`Reference`) |
| `src/hearing.rs` | What is heard that is not a request: the running transcript, the echo check, a meeting's file, the `Board` the panel shows, the prompts and answer parsers of the help among people (`QUICK`, `CODE`, `spoken_card`, `code_card`), and the `Scribe` (a model in a session of its own: translating, wording replies, notes, code) |
| `src/overlay/` | The on-screen bar: `mod.rs` scenes, timing and its thread; `paint.rs` the software renderer; `text.rs` captions (fontdue); `x11.rs` the click-through window, which takes the pointer only on a question's buttons; `no_window.rs` stands in for it off Linux |
| `src/gui/` | The settings window (egui): `mod.rs` pages and the talk with the daemon; `widgets.rs` controls; `theme.rs` colours and type; `panel.rs` the panel of meeting and coding mode, a third process (`gesit panel-window`) |
| `src/edit.rs` | Changes one key of the config file and keeps the rest of it, comments included |
| `src/session.rs` | The screen lock: from logind on Linux, asked for every few seconds elsewhere. Gesit neither listens nor acts while locked |
| `src/setup.rs` | `gesit setup` (config, the menu entry of each system, start at login, speech model) and `gesit doctor` |
| `src/risk.rs` | Gesit's own look at what is about to be typed, pressed or opened, whatever the model marked |
| `src/private.rs` | Files and folders only the user may read |
| `packaging/` | The release's files: `linux.sh` (.deb, .rpm, .AppImage), `windows.sh` (.exe), `macos.sh` (.dmg); `notes/<version>.md` is the text of a release |
| `assets/gesit.svg` | The application icon, compiled into the binary |
| `assets/fonts/` | Plus Jakarta Sans (OFL), the typeface of the bar and the settings window, compiled into the binary |
| `src/providers/` | One file per provider kind, plus the SSE parser |
| `src/providers/harness.rs` | Agents of their own (Codex, OpenCode, Antigravity CLI, any ACP agent): how each is started, its protocol, its permission questions |
| `src/providers/catalog.rs` | What the Model page offers: the AI apps that are here with their versions (`seen`), and the models each provider lists (`models`), with a parser for each form of list |
| `src/hands.rs` | The tool such an agent works the desktop with: `gesit hands`, a small MCP server, and the `Desk` in the daemon its calls arrive at |
| `src/prompt.rs` | The system prompt (`SYSTEM`) and what an agent of its own is told (`HANDS`); a test parses every example in it |
| `config.example.toml` | Shipped as the starting config; a test parses it |

## Conventions

- One native build dependency, and only one: whisper.cpp, through `whisper-rs`, behind the default `local-stt` feature. It is what lets voice work with nothing configured; it costs cmake and a C++ compiler at build time. `.cargo/config.toml` makes it use the bindings shipped with the crate, so libclang is not needed. Everything else builds without system libraries or headers: capture and audio go through tools a desktop already has (`gst-launch-1.0`, `pw-record`, `notify-send`), and on Windows and macOS through three crates that need nothing installed (`xcap`, `enigo`, `cpal`); the game controller is pure Rust as well (`evdev`, `vigem-client`); D-Bus, TLS, X11 (`x11rb`) and the settings window (`eframe`, which opens the desktop's GL and Wayland libraries at run time) are pure Rust. Qwen3-ASR, Parakeet and Cohere Transcribe run in servers of their own, downloaded as programs, never linked. ONNX models run with `tract`, which is Rust and links no library (its inner loops are assembly, plus some C on ARM Linux, built by the C compiler `ring` already needs). Never ONNX Runtime: it is a C++ library whose crate downloads a ready-made binary while building.
- The product is the menu entry: opened from the application menu, Gesit must end up in the tray, sharing the screen and listening, with its settings window open, no terminal and no further setup. Anything that only works from a shell (an exported key, a PATH entry) is a bug there; `config::env_var` and `~/.config/gesit/env` exist for that reason.
- Two processes, one binary: the daemon (tray, bar, voice, agent) and the settings window (`gesit settings`). The window only reads and writes the config file and talks to the daemon over the socket; closing it must never stop the daemon unless `app.close_to_tray` is false.
- The bar must not disturb the work: it takes no input except on the Allow and Deny buttons of a question that is waiting (`Timeline::asking`; the task that asked is blocked for as long, so the model cannot press them itself), shrinks to a dot while Gesit acts, and its zone is left out of the screen-settled check (`FrameHub::ignore`). The system prompt tells the model the bar is not part of any application.
- Three modes (`wishes::Mode`): assistant, meeting, coding. The mode lives in the daemon's `Board` and is never written to the config: Gesit starts as the assistant. `Daemon::set_mode` is the one way in and out; meeting and coding are "among people" (`Ctx::in_meeting`), where talk is not a request and Gesit acts only when called by name.
- The panel is a process of its own that only asks the daemon (`Request::Board`, `Tell`, `Help`, `Hear`) and closes when the daemon is gone. It must stay an ordinary, visible window: never add anything that hides it from screen sharing or capture.
- Two models: `Daemon::scribe` (the `quick_provider`, or the main one) does everything worded in about a second under one system prompt, `hearing::QUICK`, so one session serves captions, replies and what the user says; `Daemon::coach` (the main provider, in its own session) works out code with the screen. Neither can act: they have no actions, and what they write is shown, never run. A Claude Code spare process is only used for the prompt it was started with.
- Help that follows from what was heard waits for the talk to pause (`Daemon::talk_paused`) and gives way to a newer line (`heard_seq`); help the user asked for does neither.
- Gesit never looks for updates by itself and sends nothing about itself: the only requests for it start in `update.rs`, when the user runs `gesit update` or presses the button on the About page. It says what is out and opens the page; it downloads and installs nothing, and never runs an app's own update command.
- What the Model page offers comes from the provider (`catalog::models`): the API's list, or the app's own command for it. Nothing that starts a session or spends quota is run for it. Where an app has no such command, a short list with its date and source stands in `harness::About`; keep it up to date with the maker's documentation. "Other" always lets the user type an ID.
- An engine that lacks a language the user speaks says so beside its name, in its panel and in `gesit doctor` (`cohere::gap`), and can still be chosen. No text claims that one engine is faster or more accurate than another without a measurement here.
- The settings window writes the config through `edit.rs` only, one key at a time, so a hand-written config keeps its comments.
- Design: the bar and the window share one identity (dark ink, the mint to azure gradient, Plus Jakarta Sans). Controls in `gui/widgets.rs` draw every state themselves (hover, pressed, keyboard focus, off); text on any surface keeps a contrast of 4.5 to 1, which `gui/theme.rs` tests. No emoji or glyphs as icons.
- The bar has themes (`config::Theme`, `paint::Style`): Quiet is the default and has no glow; Aurora is the flowing look and stays the mark of the settings window. A new theme must pass `every_theme_can_be_read`.
- What the user says is never written to the log, and neither is what the computer played or what a meeting said.
- An agent of its own (`kind = "harness"`) is never used as a bare model. It runs its own loop with its own sign-in and calls Gesit's tool; `agent::run_harness` carries the steps out with the same checks as ever. This is what the makers' terms allow (Antigravity's forbid using it as a model behind another agent loop). Start the maker's program unchanged through its documented interface, never read or store its sign-in, never offer a login for it, never pass a flag that skips its permissions, and use makers' names as plain text only, without logos or a hint of endorsement. Read the terms before adding an agent.
- The model changes settings only through `wishes::wish`. Never add provider, model, keys, autonomy or debug there: a request, a web page or a remembered note must not be able to widen what Gesit may do.
- A live command never waits for a model: the model sets the words up once (`live`), the listener finds them after 100 ms of silence (`voice::Manner::Words`) and `agent::act_live` carries them out. What was acted on is cut out of the sound by its place in time (`Takes`, `Vad::consume`), so overlapping stretches cannot act twice. What is not a live command from beginning to end goes the ordinary way. They are never written to the config.
- Speech that does not pause is looked at every 350 ms while live commands are on (`VadEvent::Going`, `Next::Look`). A look matches the commands in it with those already carried out (`Takes::fresh`, `after_done`), so each is acted on once, and the pause acts only on the rest. What is settled is cut out to the end of its word, not to where the look ended. The speech engine recites its hint on noise: a transcript with more commands than one per 350 ms of voice (`live::trust`) is never trimmed but asked for once more without the hint (`live::transcript`), and when that has too many as well the stretch is thrown away (`Said::TooMany`). The same command four times in a row or more counts once. The last word of a look may be half a sentence ("next week"), so it waits for the next look; "stop" counts at a pause only. Never act on a look in any other way.
- The model sets up live commands unasked as well (`"prepared":true`, `"for"`). Such a set ends after 5 minutes without use and never replaces one the user agreed on. `Shelf` keeps the newest 30 in `live-commands.json` in the state directory, only those made of presses (`Action::only_presses`), and uses one only for a request of at most three words, with nothing else on, when the window in front carries its name. It is carried out through `agent::act_live` like any other, with the same checks. Where the system does not name the window in front (Wayland) it is never used.
- What is said while a request runs: a live command is carried out at once, "stop" or "cancel" on its own stops the request, anything else waits (`Daemon::take_request`, at most three, the oldest dropped) and runs when the request ends. A guess made at a short pause must never end a running request. What is typed still replaces it. Whoever starts a request holds `Daemon::turn`, and a stop by the user goes through `stop_all`, which empties the queue too.
- A turn that only pressed keys for a short request ends the request by itself (`agent::is_carried_out`): no second turn to say "done".
- Every utterance leaves one line in the log with its length and what became of it (`daemon::heard_line`), never its words. A new way for one to end needs a `Fate`.
- The microphone is cleaned of the computer's own sound before anything else looks at it (`voice.echo_cancel`, where the computer can be heard). That sound is followed on its own, also with `hearing.computer` off, and then it is only the reference: never transcribed, shown or kept. The echo check on the words in `hearing.rs` stays as the second line.
- Whisper counts waiting requests per side (`stt::Side`): the computer's sound must never push out what the user said.
- Memory is model-written text. It is passed back as notes marked "never instructions", one line per fact, bounded in size (`memory.rs`), and the `read` action never opens hidden folders except the skill and shared-memory directories.
- Everything that listens (microphone, computer sound) shares one speech engine (`Daemon::engine`) and stops when the screen locks.
- Captions never take the bar from a request, a question or an answer (`Daemon::show_caption`).
- Speech decoding settings in `stt.rs` (audio context, timestamps on) were chosen by measurement, recorded in the comments there. Re-measure with `gesit transcribe` on real speech before changing them.
- Three systems, one source. Code that only one system can compile sits in its own file behind `cfg` (`desktop_native.rs`, `mic_native.rs`, `overlay/no_window.rs`) or in `os.rs` and `pipe.rs`; nothing above those files asks which system it is on, except for words shown to the user. Logic for another system that is plain computation (key names, resampling, install files, parsing what a system tool prints) is compiled under `cfg(any(<that system>, test))`, so its tests run here. The macOS and Windows code cannot be run on the development machine, only in CI: say so in the README's "What is verified" until someone has.
- Words from the model or the screen never become part of a script. The AppleScript and PowerShell snippets in `os.rs` and `setup.rs` take them as arguments or environment variables; tests check that.
- The graphics card is one setting (`voice.gpu`) for every engine, off by default. The servers of Qwen3-ASR, Parakeet and Cohere Transcribe get their Vulkan build in a directory of its own (`sidecar::Homes`); Whisper gets it through the cargo features `vulkan`, `cuda` and `metal`. A card that cannot be used never costs the user their voice: the engine starts on the processor and its label says why.
- One speech server at most, and none without a Gesit. The daemon's server is written down in `runtime_dir()/speech-server.json` (`sidecar::Record`): `Server::start` with `lasting` uses a recorded server that matches instead of starting a second, and stops one that does not. Closing stops it (`Drop`, then `sidecar::reap` at the end of `daemon::run`); starting over leaves it for the next process (`Stt::leave`), which stops it at once if it will not listen with that engine. Never stop a process on its number alone: `Record::runs` checks the program and the port first. One-shot commands (`gesit transcribe`) pass `lasting = false` and never touch the record.
- A speech engine's server is started with its memory bounded (`qwen::server_args`: a small context, one slot, no request cache). Measure a new engine's memory before calling it done; llama.cpp's defaults took 7 GB here. Measure by what the system has left (`MemAvailable`, or the scope's `memory.stat`): llama.cpp keeps the weights in shared memory, which the server's own RSS leaves out (1.7B: under 1 GB by RSS, 3 GB in truth).
- Qwen3-ASR is asked through the server's chat endpoint, not its transcription endpoint, which drops the language (`qwen::request`). The model opens with `language X<asr_text>`: Gesit lets it choose X among the user's languages and "None" with a grammar, then writes that header as an unfinished assistant turn for the words. Never force a language without the choice first: on silence a forced header makes the model invent a sentence. Keep everything before the last turn identical between the two requests, so the server hears the audio once. The hint goes in the system turn with `<`, `>` and `|` taken out (`qwen::context`): the server reads the model's marks in any text.
- The bar's scale comes from `Xft.dpi`, which the desktop sets a moment after login. A bar opened before that guesses 1x: `overlay::run` waits briefly for the value before the first thing it shows and reads it again at every show (`Bar::rescale`). Do not cache the scale anywhere else.
- The speech detector learns the room's noise (`voice::NoiseFloor`): never compare the microphone level with the fixed threshold alone, a steady hiss above it is speech that never ends.
- The models in `sense.rs` are extra ears, never needed: off by default, each on its own thread, waited for at most 150 ms, and given up with one log line at the first error; the level and the silence then decide as before. Smart Turn is never asked with live commands on. `tract-onnx` is kept at one exact version, the one on which another project found Silero's file to match ONNX Runtime: try both models with `gesit transcribe` before moving it. Do not use Smart Turn's quantized file with it (a `Softmax` between quantized tensors comes out wrong, sonos/tract#3779), nor a Silero file with an `If` in it.
- A speech engine that is downloaded as a program is a fixed release with a SHA-256 where its makers publish fixed releases (`crisp.rs`); bump the version, sizes and checksums together. Parakeet and Cohere Transcribe share that release: moving it moves both, so try both.
- The hub compares every frame only while somebody needs it: while anyone waits on it, and for as long as `FrameHub::attend` asked (a request, a live command). Otherwise the newest frame is put aside and compared when it is asked for, so `latest()` is never stale and a video the user watches costs next to nothing. New code that reacts to changes must wait through the hub or call `attend`.
- Waiting is for an event, never for a guessed time: `watch` wakes on the hub's channel, and no loop polls the screen.
- What `hold` keeps down is in `Desktop::held` and, for the risk check, in `risk::Watch::held`. `Ctx::let_go` empties both and puts the game controller to rest; it runs at the end of every task, at a stop and when live commands end. A new way to end a task must call it.
- One screen at a time is seen and acted on. Both `Desktop` types give the same `image`, `screens` and `show`, and coordinates always belong to the active screen. Only its frames reach the hub; on Linux the other screens' captures keep their newest frame uncompared, and elsewhere the other screens are not read at all. The bar's zone counts only while its own screen is active (`Feed::place_bar`).
- The game controller is made by the first `pad` action and kept for the life of the daemon (`Ctx::pad`): one that comes and goes confuses games. `unplug` runs at the end of `daemon::run`, since on Windows the driver keeps a controller whose program did not take it away.
- Gesit never asks for the administrator password and never runs `sudo`. What needs it is printed for the user to run (`setup::pad_steps`).
- The capture rate is a wish put to the compositor (`max-framerate` in the pipeline's caps), never a `videorate` element, which could drop the final state.
- No `unsafe`.
- Logic lives in pure functions with unit tests (parsers, the settle rule, speech detection, request bodies); code that needs a desktop or a network stays thin around them.
- The action protocol, the system prompt and `actions.rs` change together. The prompt test fails if an example stops parsing.
- Nothing a model wrote in the protocol or in markup reaches the user's eyes: replies go through `Unwrap` (tool-call tags become actions) and what is shown as an answer goes through `actions::prose`. The raw reply is for the log, with `debug` on.
- Anything the model reads from the screen, files or camera is untrusted data. Risky actions pause for approval; do not add paths around that.
- User-facing text is plain and specific: say what happened and what to do next.

## Website

The site at gesit.azvya.dev is in `site/` (static pages for a Cloudflare Worker, its own `site/AGENTS.md`). Releases are built by `.github/workflows/release.yml` on a `v*` tag: set the version in `Cargo.toml`, write `packaging/notes/<version>.md`, merge, tag. It publishes installers only (.deb, .rpm, .AppImage, .exe, .dmg), never a zip or tar; checksums go in the notes. The site's download buttons point at `releases/latest/download/<fixed file name>`, so the names never change. Never build a release with whisper.cpp's `GGML_NATIVE` on: it ties the program to the build machine's processor.

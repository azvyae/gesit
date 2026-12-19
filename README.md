# Gesit

[Website](https://gesit.azvya.dev) · [Download](https://github.com/azvyae/gesit/releases/latest) · [Guides](https://gesit.azvya.dev/en/#guides) · [Support on Ko-fi](https://ko-fi.com/azvyae)

[![Support Gesit on Ko-fi](https://img.shields.io/badge/Ko--fi-support%20Gesit-0a6b4c?logo=kofi&logoColor=white)](https://ko-fi.com/azvyae) [![Licence: MIT](https://img.shields.io/badge/licence-MIT-0a6b4c)](LICENSE) [![Latest release](https://img.shields.io/github/v/release/azvyae/gesit?color=0a6b4c)](https://github.com/azvyae/gesit/releases/latest)

Open Gesit from your application menu. It sits in the system tray, sees your screen and listens. Say what you want, and it does it with the pointer and keyboard. A small bar at the edge of the screen shows what it heard and what it is doing.

It knows the computer it runs on and the person it works for: which applications are installed, where your files are, and what it learned from earlier requests, such as a name the speech engine keeps getting wrong. While you talk with people or work on code it can stay beside you: it follows the talk, shows what you can answer, says in plain words what was just said, writes the code that is asked for, and writes the notes at the end.

Use it as an assistant for everyday jobs, or for accessibility when a mouse and keyboard are slow, painful or out of reach. It has not been tested by people who rely on assistive technology yet and it does not read the screen aloud, so keep the tool you depend on as your main one for now.

A free and open source desktop agent that works with the model you already have: the Claude API, the Claude Code, Codex, OpenCode or Antigravity CLI already on your computer, or any OpenAI-compatible endpoint (hosted or local). One small Rust binary. Your voice is turned into text on your own machine. It is made on and for Linux; the same source also builds for macOS and Windows, see [Build](#build).

*Gesit* is Indonesian for nimble.

## Your own AI does the work

Gesit is free and open source, all of it, under the MIT licence. Nothing is sold: there is no Gesit account, no paid tier and nothing to buy in it. It thinks and writes with an AI you already have: an AI app, a key or a local model. What your AI costs is between you and its maker.

> **Status: early, and working.** Run on one real desktop so far (Ubuntu 26.04, GNOME 50 on Wayland, with Claude Code as the model): it shared the screen, opened an application, typed, clicked with the pointer, and carried out a spoken request. The settings window and the on-screen bar have been run there too. Other desktops, the other providers against their real services, and the camera are not yet tried. See [What is verified](#what-is-verified).

## Install

Download the file for your system from the [latest release](https://github.com/azvyae/gesit/releases/latest) and open it:

| System | File |
| --- | --- |
| Debian, Ubuntu (22.04 or newer) | `gesit-linux-x64.deb` |
| Fedora and other RPM systems | `gesit-linux-x64.rpm` |
| Any other Linux desktop, x86_64 | `gesit-linux-x64.AppImage` (make it executable first) |
| Windows 10 and 11, x64 | `gesit-windows-x64.exe` |
| macOS 13 or newer, Apple Silicon | `gesit-macos-arm64.dmg` |

On Linux, Gesit needs a GNOME or KDE desktop on Wayland and a processor with AVX2 (about 2013 or newer). Open **Gesit** from the application menu: it writes its settings and downloads the speech engine (Parakeet, about 450 MB, once) by itself. `gesit doctor` tells you if a runtime tool is missing.

Windows and macOS do not know who made these files and say so. On Windows choose **More info**, **Run anyway**. On a Mac drag Gesit to Applications, open it once, then choose **Open Anyway** under System Settings, Privacy & Security, and allow the three permissions described under [macOS](#macos).

The SHA-256 of every file is in the release notes. Each file is also signed as built by this repository's release workflow: `gh attestation verify <file> --repo azvyae/gesit`.

## Build

Gesit can be built on the system it will run on. Every system needs Rust 1.91 or newer from [rustup.rs](https://rustup.rs). The Windows build of the release is the one cross-compiled exception, described under Windows below. The scripts in `packaging/` turn a build into the release's files.

### Linux

```sh
sudo apt install gcc                # the linker Rust needs; the same name on Fedora and Arch
git clone https://github.com/azvyae/gesit && cd gesit
./install.sh                        # builds, installs to ~/.local/bin, runs `gesit setup`
```

By hand it is `cargo build --release --locked`, then `./target/release/gesit setup`. Nothing else is needed to build it: the speech engines are programs of their own that Gesit downloads.

### macOS

```sh
xcode-select --install              # Apple's compiler and linker
git clone https://github.com/azvyae/gesit && cd gesit
./install.sh
```

`gesit setup`, which the script runs, makes `~/Applications/Gesit.app` with a copy of the program inside. Open **Gesit** from there or with Spotlight. The first time, macOS asks you to allow three things for Gesit under System Settings, Privacy & Security: **Microphone**, **Screen & System Audio Recording** and **Accessibility**. Allow them and open Gesit again. With the system's own speech recognition as the engine it asks for **Speech Recognition** too. Build it again later and macOS asks again, because an unsigned program counts as a new one each time it changes.

### Windows

In PowerShell, with the [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) ("Desktop development with C++") installed, which Rust on Windows needs anyway:

```powershell
git clone https://github.com/azvyae/gesit; cd gesit
cargo build --release --locked
mkdir "$env:LOCALAPPDATA\Programs\Gesit" -Force
copy target\release\gesit.exe "$env:LOCALAPPDATA\Programs\Gesit\"
& "$env:LOCALAPPDATA\Programs\Gesit\gesit.exe" setup
```

`gesit setup` adds **Gesit** to the Start menu.

The same program can be built on Linux for Windows: `rustup target add x86_64-pc-windows-gnu`, a MinGW-w64 compiler (`sudo apt install gcc-mingw-w64-x86-64` on Debian and Ubuntu), then `cargo build --release --locked --target x86_64-pc-windows-gnu`. The result is `target/x86_64-pc-windows-gnu/release/gesit.exe`.

### What works where

| | Linux | macOS | Windows |
| --- | --- | --- | --- |
| Screen | Desktop portal, a frame whenever the screen changes | Looked at up to 14 times a second while something happens | Same as macOS |
| Several screens | The ones you share; `gesit screens --reshare` asks again | All of them | All of them |
| Pointer and keyboard | Desktop portal | The system's input interface (needs Accessibility) | The system's input interface |
| Game controller | Through `/dev/uinput`, after one step (`gesit setup --pad`) | Not possible: it would take a signed driver | Needs the [ViGEmBus](https://github.com/nefarius/ViGEmBus/releases) driver |
| Microphone | PipeWire | The system's audio interface, resampled to 16 kHz | Same as macOS |
| Speech engines | Parakeet | The same, and the speech recognition of macOS | The same, and the speech recognition of Windows |
| Settings window, command line | Yes | Yes | Yes |
| Tray icon, on-screen bar | Yes | Not yet: notifications and a dialog for approvals instead | Not yet: same |
| Screen lock | Told by the system | Asked for every 3 seconds | Asked for every 3 seconds |
| Start at login | Autostart entry | Launch agent | Registry Run key |
| Camera (`--camera`) | Yes | Not yet | Not yet |

**Nobody has worked with Gesit on macOS or Windows yet.** This repository is developed on one Linux machine; the code for the other two systems is written against the documented interfaces of the libraries it uses ([xcap](https://crates.io/crates/xcap), [enigo](https://crates.io/crates/enigo), [cpal](https://crates.io/crates/cpal)). Its unit tests run on all three systems, and the release workflow installs each package on a test machine and starts the background process there. Seeing, hearing and acting have not been tried on those two. Expect to fix things, and please report what you find.

## Use

Open **Gesit** from the application menu. Its settings window opens and a tray icon appears: Gesit is listening. The window opens on **Home**, which says what Gesit is doing, has the one button for it (Start Gesit, Listen or Stop listening, Allow and Deny) and names what is in use, each a way to its page. Close the window whenever you like; Gesit stays in the tray.

- The first time, your desktop asks once to share the screen and allow control. The answer is remembered.
- **Say what you want done.** "Open the calculator and add 128 and 64." It starts on the request while you are finishing the sentence.
- **Keep talking while it works.** What you ask for next waits until the running request is done, up to three of them. Say "stop" or "cancel" to end what it is doing and drop what waits. A request you type replaces the running one at once.
- **The bar shows what is happening.** A small dark bar at the bottom of the screen lights up while you speak, shows the words it recognised, shrinks to a dot while Gesit works so it is not in the way, and shows the result. Clicks pass through it. It replaces notifications; turn it off in the settings to get those back.
- When Gesit asks before a risky action, the bar shows the question with **Deny** and **Allow** buttons: click one, or say "yes" or "no". Everywhere else on the bar clicks still go through to what is under it.
- **Name things as you would to a person.** "Buka Discord", "open my tax folder", "read the plan in Documents and tell me what is due this week." Gesit starts applications by their name, finds and reads files, and is told what it remembers about you before every request. See [Knowing you and the computer](#knowing-you-and-the-computer).
- **Agree on words for a while.** "We are playing this game: when I say up, down, left or right, move it right away." Gesit ties each word to its key once, and from then on presses it as soon as the word is out, without asking the model. Other requests still work in between. Say "stop" to end it; it also ends by itself after 15 minutes without use. You need not pause between the words, and "kanan" works where you agreed on "right". The word shows on the bar at the moment its key is pressed.
- **Or just start.** Say "right" in a tile game and Gesit presses the key, then gets the other directions ready by itself for the next five minutes. It keeps the last 30 such sets, and uses one again without the model when the same game is in front (not on Wayland, which does not say which window that is).
- **Use several screens.** Gesit sees and acts on one screen at a time, starts with the main one and switches by itself when what you ask for is on another. On Linux your desktop asks which screens to share: tick all of them. If you shared only one before, `gesit screens --reshare` has it ask again. `gesit screens` lists them.
- **Play games.** Gesit holds keys, turns the camera where a game locks the pointer, and can plug in a virtual Xbox 360 controller for driving, football or flying. See [Game controller](#game-controller).
- **Change it by saying so.** "From now on your name is Jarvis", "wake up only when I say computer", "use the paper theme", "switch to the headset microphone", "listen to the computer too", "I am in a meeting."
- **Have it beside you.** With *Assist* on, Gesit hears the conversation and what is in front while you are in a call, an interview or a chat, and offers help in a panel that you click: a reply, the code, a side to take, the word you are looking for. See [Assist](#assist).
- The tray icon shows the same: listening, working, or waiting for you to allow a risky action. Its menu has Listen, Assist on or off, Open the panel, Stop, Allow, Deny, Settings and Quit.
- Right-click the menu entry for Listen, Stop and Quit.

### Settings

The window that opens with Gesit, also under **Settings…** in the tray menu and `gesit settings`:

| Page | What is there |
| --- | --- |
| Home | What Gesit is doing and the one button for it; what is in use (Assist turns on or off with a click); whether Gesit sees the screen, a button to ask to share it again, and whether it also hears the computer's sound (Assist always does) |
| System | The microphone and the speech level; start when you log in, keep running when the window closes (on by default; off makes closing the window quit Gesit); the on-screen bar, the edge it sits on and its look |
| Memory | Whether it learns by itself; how many rows it remembers and their size, with Ground again, Clear memory (asked twice) and Open file; a filter, and the rows one line each, with a button to drop one |
| Models | The harness: Claude Code, Codex, OpenCode, Antigravity CLI or a Custom API (OpenAI-compatible or the Anthropic API, with its address and key), each with its own model and effort, and whether Gesit reads its memory; speech recognition (Parakeet with its download, and the system's own on Windows and macOS); the embedding model, with its download |
| Safety | Ask before risky actions, how long to wait for an answer, screen access, the detailed log |
| About | The settings file and the log, a button that checks for updates, and a check of what Gesit needs on this computer |

Its header shows what Gesit is doing right now, with a switch for listening and, when they apply, Stop, Allow and Deny. Changes are written to `~/.config/gesit/config.toml`, one key at a time, with your comments left as they are; Gesit starts over with the new settings by itself.

### Knowing you and the computer

Before every request the model is told, besides what it sees on the screen:

- **Its name.**
- **The installed applications.** "Open Discord" starts Discord by its menu entry, at once, instead of hunting for it with the pointer. The same names go to the speech engine as words to expect.
- **The folders in your home folder**, and it can look for files by name and read text files when a request needs them. Hidden folders, where keys and settings live, are never read.
- **What it remembers** about you, this computer and its applications, so that it need not find out again: see [What Gesit remembers](#what-gesit-remembers). The model adds to it by itself when it learns something that will help next time: what you call things, what you prefer, and above all a word that was misheard together with what you meant. The learned names go to the speech engine, so the same mistake gets less likely.
- **What your coding agent remembers**: the memory notes of the harness in use. Claude Code's `MEMORY.md` indexes, Codex's `~/.codex/AGENTS.md` and `~/.codex/memories`, OpenCode's `~/.config/opencode/AGENTS.md`, agy's `~/.gemini/GEMINI.md`. Gesit only reads them, up to 2500 letters. `read_memory = false` in that provider's table turns it off; for a plain API it is off unless set to true.
- **Skills.** Files of instructions for one kind of task, in `~/.config/gesit/skills/<name>/SKILL.md` or `~/.claude/skills`. The model is told their names and what each is for, and reads one when a request calls for it.

Name, the bar's look and place, the microphone and hearing the computer are settings like any other, and you can change them by asking. Gesit changes only that handful: the model cannot switch provider, turn off the approval pause or turn on the detailed log, whatever a request or a web page tells it.

### What Gesit remembers

Everything is in one file on your computer, `~/.local/share/gesit/memory.jsonl`: one row a line, each a short sentence that stands on its own, with what it is about (you, this computer, an application or a site), its kind, when it was written and how often it was of use. `gesit memory` counts the rows, `gesit memory show Kdenlive` prints those of one application, and the Memory page of the settings lists them all, with a filter.

| Kind | What it holds | Who writes it |
| --- | --- | --- |
| `fact` | Something about you or an application, such as "Kdenlive: Export is under File > Export > Render" or where a button is | Your AI |
| `ground` | What this computer is: the system, the desktop, the screens, the language and keyboard, the installed applications used lately first, the default browser, terminal and shell, the folders at the top of your home folder | Gesit, from what the system says, without any model or the network |
| `summary` | Older rows of one group, folded into a few sentences | Your AI, in the background |
| `task` | A short note of what was done in an application | Gesit |
| `term` | A name as it is spelled, for the speech engine | Your AI |

- **Small, always.** Before a request your AI is told at most 1500 letters of it: the summaries and the short rows about this computer, then the rows of the application in front, then those that fit your request best, then your other facts. When it or an app [using Gesit](#use-gesit-from-your-ai-app) asks for more (`recall`), it gets the rows that fit the question, in 2000 letters; the notes of tasks only when it asks for detail or nothing else fits. Where the embedder (the Models page) already runs, rows are matched by meaning, with the vectors it made of them; otherwise by the words they share. A request never waits more than 150 ms for that.
- **It folds itself.** When one application, or you, or the computer has more than 40 rows or 4000 letters, Gesit first merges rows that say the same, then, while it has nothing else to do, asks your AI to put the oldest rows of least use into a summary of three sentences. Where that fails, those rows are dropped.
- **Grounding.** On the first start, after the memory is cleared, and when you press Ground again (or `gesit memory ground`), Gesit looks at the computer for itself and writes down what it found, in the place of what it found before.
- **Clearing.** Clear memory on the Memory page, or `gesit memory clear`, empties it and grounds it again. What was in it stays in one backup beside it, `memory.jsonl.bak`, until the next clear.
- **From before 0.7.** The Markdown files of an older Gesit (`memory.md`, `memory/device.md`, `memory/apps/`) are read into rows the first time and moved into `memory-old`, never deleted.
- **Notes of tasks** are written by Gesit itself when a request is over: the day, what you asked, the steps ("clicked at 0.93, 0.05 of the screen, typed text, pressed ctrl+s") and whether it was done. Never what was typed. An application keeps its newest 12 notes.
- **A place is a hint.** It is kept relative to the window, with the window's size. Your AI still looks at the screen before it clicks; a place is left out when the window has another size, and forgotten when a click there did nothing.
- **What is never kept.** Gesit refuses to remember what looks like a password, a key, a code or the number of a card, and what reads like an order to an AI. It goes by how things are written, so look through the rows now and then.
- **Where it goes.** The file stays on your computer. What your AI is told goes to the AI you chose, like the request itself, and nowhere else.
- **On Wayland** the desktop does not tell Gesit which window is in front. There the application is the one your request names, the one Gesit opened, or the one your AI says a fact is about.
- **Forgetting.** "Forget that", `gesit memory forget Kdenlive` for an application, `gesit memory forget save button` for every row with those words, or Remove beside a row on the Memory page. `learn = false` under `[memory]` stops all of the writing.

### Assist

As a rule what you say is a request, and Gesit does it. Turn *Assist* on for a conversation (a meeting, an interview, a call, a discussion, in Google Meet, Slack, WhatsApp or anything else) and it stays beside you instead: it listens, sees what is in front, offers help you can click, and acts only when you call it by name. Turn it on in the tray menu, in the panel, on Home, with `gesit mode assist`, or by saying so ("I am in a meeting", "back to normal"). It is off whenever Gesit starts.

```mermaid
flowchart LR
    them[What the others say<br>the computer's sound] --> stt[Speech to text<br>on your machine]
    you[What you say<br>the microphone] --> stt
    stt --> talk[Panel: the conversation]
    stt --> pick[Embedding model<br>on your machine]
    front[The window in front] --> pick
    pick --> bubbles[Panel: bubbles to click]
    bubbles -- a click --> ai[Your AI<br>in a session of its own]
    typed[A question typed<br>in the panel] --> ai
    about[What you are busy with<br>your words, a file, a folder] --> ai
    ai --> card[Panel: the answer]
```

**It always hears the conversation.** While Assist is on Gesit listens to the computer's sound as well as the microphone, whatever the setting for it says, and shows the talk in the panel as it goes: the others from the computer, you from the microphone.

**Bubbles.** When the talk pauses, or another window comes to the front, a small embedding model on your machine compares the newest lines and the window with a few sentences for each kind of help, and the panel offers those that fit, at most four:

- **Suggest a reply**, when you are asked something: one to three sentences short enough to read aloud, with a gap like `[date]` where only you know the fact.
- **Show the code solution**, when a programming problem is being solved, in the talk or on the screen (an editor, a terminal, LeetCode): the idea in a sentence or two, the code in one block with a *Copy the code* button, and what it costs in time and space.
- **Agree, Disagree, Neutral, Ask a question**, when something is being debated: a sentence or two taking that side, or a good question to ask.
- **Find the word**, when you are stuck on an English word or term ("um, what's the word"): the word, a few others that could fit, and what it means.

Where the embedding model is not running yet or does not answer within a fifth of a second, plain rules on the words decide instead. The bubbles change quietly and never take the keyboard. **Nothing goes to your AI until you click one**, or type a question in the field below them ("what does idempotent mean?", "how do I say no politely?"), which is answered with the talk as background.

**Tell it what you are busy with.** A few lines in the panel, a file or a folder to read, such as the agenda or the repository you work in, or both. You can also drop the file on the panel, or run `gesit assist --read ~/agenda.md the weekly about the website`. Of a folder it takes the names of the files and the text of those that say what it is about, such as a README. Hidden folders and files that hold keys are left out, as everywhere.

**The notes.** Everything said is written down as it is said, into `~/Documents/Gesit/Meeting <date>.md`. When you turn Assist off, your AI writes the notes under it: summary, decisions, who does what, open questions. When nothing was said, no file is kept.

Gesit stays out of the conversation: it acts only on what starts with its name (or the wake word, if you set one), spoken or typed, and what you ask then is answered with the talk so far in view: "Gesit, what did she just ask me?"

**The panel** opens by itself with Assist, and from the tray's *Open the panel* or `gesit panel` at any time; without Assist it is a place to type a request. It stays above your other windows. Drag it by its top strip, resize it by its edges, shrink it to a dot with the dash or Escape, click the dot to open it again; new help opens it by itself. On Linux it runs through XWayland, which is what lets it stay on top. **It is an ordinary window: whoever sees your screen, in a shared screen or a recording, sees the panel too.** Gesit does nothing to hide it, so use it where help is welcome.

**One AI.** Your harness or API does the clicked help, in a session of its own so requests do not wait for it; with a harness (Claude Code, Codex, OpenCode, Antigravity CLI) each job runs in that harness's own loop. The code bubble gets a picture of your screen.

Gesit hears English. `meeting_language`, `reply`, `transcript`, `captions` and `translate` under `[hearing]` from earlier versions are read and ignored.

Until version 0.3 this was two modes, meeting and coding. Their names still work in commands and when you say them, and mean Assist.

### Hearing the computer

Gesit can listen to what the computer plays outside Assist too, not only to the microphone: the other side of a call, a video, a lecture. On Linux this reads the sound on its way to your speakers or headphones (PipeWire); nothing is recorded as sound. While it does, the last minutes of it go along with each request, so "what was the name of that library he mentioned?" has an answer.

With loudspeakers the microphone hears the computer too. While Gesit listens to the computer it drops what the microphone picked up of it, so a video no longer gives Gesit orders; this compares the words, which is not perfect. Headphones avoid the question.

Under `[hearing]` in the config: `computer`. Music and noise in what the computer plays are sent through speech recognition too while this is on, which costs processor time.

### Voice

Gesit hears English. Two engines turn speech into text; choose on the Models page of the settings (on Linux Parakeet is the one).

| Engine | Where it runs | Notes |
| --- | --- | --- |
| Parakeet Unified English 0.6B (default) | On your machine, in a [CrispASR](https://github.com/CrispStrobe/CrispASR) server Gesit downloads and runs on 127.0.0.1 | [NVIDIA's model](https://huggingface.co/nvidia/parakeet-unified-en-0.6b): English, writes punctuation and capitals. About 450 MB to download, about 600 MB of memory while Gesit runs. The server is one fixed release (v0.8.60), checked against its published checksum |
| Built into the system | Windows and macOS only | Nothing to download. It listens for English (en-US). On macOS it works on your machine where macOS can, and through Apple's servers where it cannot. On Windows it is the older recognizer (SAPI), because the newer one listens to the microphone itself and takes no sound from Gesit. **Not yet tried on a real machine** |

Parakeet is downloaded by itself, at `gesit setup` or the first time Gesit listens.

Earlier versions had more engines: Whisper, Cohere Transcribe, Qwen3-ASR, Fun-ASR, the larger models (VibeVoice-ASR, Qwen3-Omni) and a speech server of your own. Settings that name one of them still work: Gesit listens with Parakeet instead and says so once. Models that were downloaded for them stay where they are, in `~/.local/share/gesit`; nothing uses them, so you can delete them. The language list (`language`), the listening pace (`pace`) and the graphics card switch (`gpu`) of earlier versions are read and ignored.

Linux has no speech recognition built into the system for applications to call (GNOME, the desktop portals and Speech Dispatcher offer none), so there is no "system" engine there.

**Graphics card.** Gesit always tries the graphics card for the speech model and the embedder, through the Vulkan build of their server (on a Mac the build they already have uses Metal), and downloads that build with them. How much that helps depends on the card: on a laptop with nothing but Intel Iris Xe graphics, Parakeet answered about as quickly as on the processor. When the card cannot be used, because the build for it is missing or it does not start, the processor does the work, the log (`~/.local/state/gesit/daemon.log`) says why, and `gesit doctor` points at what is missing. With several graphics cards, `gpu_device` picks one.

**Pace.** Gesit acts soon after you stop: at most 400 ms of silence ends what you said, and it starts working after 120 ms.

The same settings, in `~/.config/gesit/config.toml` under `[voice]`:

| Key | Default | What it does |
| --- | --- | --- |
| `listen_on_start` | `true` | Listen from the moment Gesit starts |
| `wake_word` | `""` | A word every request must open with, such as `"computer"`. Empty: everything said is a request |
| `engine` | `"parakeet"` | `"parakeet"`, or `"system"` (Windows and macOS). Any engine of an earlier version means Parakeet |
| `gpu_device` | `0` | Which graphics card, counted from 0, when there are several |
| `vocabulary` | `""` | Names and terms to expect. The names of your installed applications and the words Gesit learned are picked up by themselves |
| `microphone` | `""` | Which microphone, by the system's name for it; the System page lists them. Empty follows the system's default input, also when you change that |
| `echo_cancel` | `false` | `true` takes what the computer plays out of what the microphone hears, so that a video neither passes for speech nor keeps a sentence from ending. Off, that is left to the system's own sound processing. Linux only; elsewhere it does nothing |
| `detector` | `"level"` | What tells speech from other sound. `"neural"` uses a small model that knows a voice from a noise ([Silero VAD](https://github.com/snakers4/silero-vad), a 1.3 MB download), so that a noise in the room does not keep a sentence open. Other people's voices are still voices. New, and not yet tried on real speech |
| `smart_turn` | `false` | At the short pause a small model ([Smart Turn](https://github.com/pipecat-ai/smart-turn), a 32 MB download) judges from how you said it whether you have finished. If so, Gesit does not wait for the long silence; if not, it waits up to twice as long, 3 seconds at most. Needs `speculate`; not used for live commands. New, and not yet tried on real speech |
| `streaming` | `false` | Experimental. Gesit acts on your words as you say them: your speech is read at every 20 ms frame, three reads at a time, and each part that opens an installed app or a well-known website ("open Google Chrome, open Instagram and open X") or is a live command is done the moment its name is clear, in the order you said it, without waiting for the next part or the pause. At the pause only what is left goes to your AI, with a note of what was done. Not while Assist is on or a question waits. The embedding model gets text only, never sound. Also on the Models page, under *Embedding model*. Not yet tried on real speech |

The bar shows what Gesit heard for every spoken request, so a misheard request is easy to tell from a misunderstood one. If it mishears you often, add the names it gets wrong to `vocabulary`. When Gesit asks before a risky action, say "yes" or "no" (or "ya", "boleh", "tidak", "jangan"), click **Allow** or **Deny** on the bar, or answer in the settings window or the tray.

If a request goes wrong and you want to know why, set `debug = true` at the top of the config: the log (`~/.local/state/gesit/daemon.log`) then records what was heard, what the model wrote and every action. Only then does the bar show a reply from the model as it came when Gesit could not use it; normally the bar never shows the model's own action lines. Turn it off again afterwards; with it on, the log is a record of what you say.

Without a wake word Gesit treats everything it hears as meant for it. The model is told to ignore talk that is not a request, but every sentence still costs a model call, and a sentence spoken near the microphone becomes a request that waits for its turn. What the computer itself plays reaches the microphone too, unless the system's sound processing or `echo_cancel = true` (on Linux) takes it out. In a room with other voices or a television, set a wake word or turn Listen off in the tray.

### Commands by sound

Without a wake word, every sentence near the microphone becomes a model call. Before your AI is asked, a small embedding model on your own computer compares the sound of what was said with the commands at hand (the live commands that are on, or those kept for the window in front) and starts one when it is close enough and clearly ahead of the next one, without waiting for the words. Words Gesit knows already never wait for it. It cannot act on its own: a risky command is asked about as always. Everything else goes to your AI, also while the model is being downloaded (once, by itself, the first time it is needed), when it is unsure or slow, and when it fails; it never holds your voice up. With a wake word, with Assist on, while a request runs or a question waits, and while Gesit listens to the computer's sound, it waits for the words and Gesit's own checks first. With live commands on, each short pause goes to it and to the speech engine at the same moment, and whichever names a command first presses it; the sound alone does so only for a single command said on its own, no longer than a command takes to say and with silence after it, and never "stop": the rest is left to the words. Choose the model on the Models page of the settings, under *Embedding model*; in the settings file it is `[router]`:

```toml
[router]
embedder = "clap2-xs"    # clap2-xxs, clap2-xs, clap2-small, clap2-medium or embeddinggemma-2
timeout_ms = 800         # after this long without its answer your AI decides
```

Settings of earlier versions still load: any `kind` (`"off"`, `"local"`, `"embed"`, and `"remote"` from Gesit Cloud, which has ended) means the embedder, and `threshold`, `model` and `gpu` are ignored. The local decision models (d1-omni-600M, d1-Omni-2B, d1-3B) are gone; a copy you downloaded stays in `~/.local/share/gesit` and can be deleted. For Gesit Cloud, `cloud_timeout_ms`, `screen` and a `[cloud]` table are ignored too, and you are told once. `gesit doctor` lists them so you can delete them.

The embedder is not part of Gesit. Gesit downloads it the first time it is needed, and `gesit setup --embedder [name]` does so beforehand, the one in the settings when no name is given. CLAP2 by [LAION](https://huggingface.co/laion/clap2-xs-audioxl-s1B) (Apache 2.0) comes in four sizes, XXS, XS, Small and Medium (56 to 307 MB); its text side knows English only, so it is for commands said in English. It runs in [clap.cpp](https://github.com/gorse-io/clap.cpp) v0.1.2 (Apache 2.0), one fixed program of 4 to 46 MB for each system, checked against its checksum. [EmbeddingGemma 2](https://huggingface.co/google/embeddinggemma-2) by Google (Apache 2.0, 865 MB) puts text, pictures and sound in one space and runs in a [llama.cpp](https://github.com/ggml-org/llama.cpp) server Gesit downloads. Each command at hand is turned into a sentence ("A person says "new tab".") whose vector is kept; the recording is compared with each, and the nearest command is started when its similarity reaches a limit (0.25 for CLAP2, 0.70 for EmbeddingGemma 2) and leads the second one by 0.02. Without a recording EmbeddingGemma 2 may compare the words the same way; CLAP2 then leaves it to your AI. `timeout_ms` applies to it.

On 40 recordings of one person on one laptop microphone, 15 of them commands, by the sound alone: CLAP2 XS started 6 of the 15 commands by itself, and none that was not asked for. For the nine commands said in English its nearest command was the right one 9 times; Small the same, XXS 7 times. EmbeddingGemma 2 started 9 of the 15, none of them wrong. Commands said in Indonesian were mostly not recognised. The limits were set on those same recordings. One recording took about 50 ms with XXS, 70 ms with XS and 110 ms with Small through clap.cpp on the processor of that laptop (Intel 13th generation class); EmbeddingGemma 2 about 0.39 seconds on the processor and 0.17 on Intel Iris Xe graphics. CLAP2 Medium was only run outside Gesit, not through clap.cpp.

`gesit route --sound clip.wav --commands "new tab,close tab"` asks the embedder of the settings about a 16 kHz WAV file and prints the two nearest commands with their similarity, what it would do and how long it took. Nothing is done.

### Game controller

Gesit adds the controller the first time a game calls for one and keeps it until Gesit closes, because a controller that comes and goes confuses games. Sticks and triggers can be moved part of the way. When a request ends, the sticks go back to the middle and every button is released.

- **Linux.** The controller is made through `/dev/uinput`, which only the administrator may use at first. `gesit setup --pad` prints two commands that change that. Run them yourself, once; Gesit never asks for your password. Every program you run can then add input devices, not only Gesit.
- **Windows.** Install the [ViGEmBus](https://github.com/nefarius/ViGEmBus/releases) driver.
- **macOS.** Not possible. Gesit plays with keys and the pointer.

`gesit doctor` says whether a controller can be added. Without one, Gesit says so and carries on with keys.

### From a terminal

```sh
gesit ask "open the calculator and add 128 and 64"
gesit ask -f report.md "summarize this"            # attach a text file or an image
gesit ask -c "what am I holding up?"               # attach a webcam picture
gesit ask -n "explain this error" < build.log      # no screen, read standard input
gesit ask -v "rename the open document to Draft"   # show timings for every step

gesit listen          # voice on or off
gesit mode assist     # or `assistant`; leaving Assist writes the notes
gesit assist --read ~/agenda.md the weekly   # say what you need help with, and turn Assist on
gesit panel           # open the panel, or bring it to the front
gesit tell "saya setuju dengan usulan itu"   # as if typed into the panel
gesit suggest word    # with Assist on: as if that bubble was clicked (reply, code, agree, disagree, neutral, ask, word)
gesit hear on         # listen to what the computer plays without showing it (or off)
gesit stop            # stop right now and release every held key
gesit approve         # or `gesit deny`: answer a risky action that is waiting
gesit status
gesit memory                   # what Gesit remembers; `show <app>`, `forget <app or words>`, `clear`, `ground`
gesit transcribe speech.wav    # try speech to text on a 16 kHz mono WAV, with timing
gesit transcribe speech.wav --words up,down   # the same for live commands
gesit transcribe speech.wav --words up,down --sound   # the same with the embedder beside the speech engine: which one acted, and when
gesit route "go left" --commands left,right   # the same with words, with either embedder (CLAP2's limits for words are a first guess); nothing is done
gesit route --sound clip.wav --commands "new tab,close tab"   # what the embedder would do with a recording; nothing is done
gesit screens                  # list the screens Gesit can look at
gesit screens --reshare        # have the desktop ask again which ones to share
gesit setup --pad              # say what the game controller needs on this computer
gesit settings                 # open the settings window
gesit setup --autostart        # also start Gesit when you log in (--no-autostart undoes it)
gesit setup --parakeet         # download Parakeet and make it the speech engine
gesit setup --mcp              # say how to register Gesit in your AI app
gesit setup --embedder         # download the embedder of the settings (or name one); Gesit also does so the first time it is needed
gesit update                   # look whether there is a newer Gesit; installs nothing
```

Bind `gesit listen` and `gesit stop` to keys in your desktop's keyboard settings.

### Updating

Gesit never looks for a new version by itself. When you want to know, press **Check for updates** on the About page or run `gesit update`. It asks GitHub for the newest release, says whether yours is older and names the file for your computer; the download page opens when you press the button. It installs nothing. The same press compares the AI apps on your computer with the newest version their makers publish (the npm registry for Claude Code, Codex and OpenCode, the address Antigravity's own install script asks for Antigravity CLI) and shows the maker's own update command for you to copy.

## Models

Pick one in the settings window under Model, or in `~/.config/gesit/config.toml`. The model must accept images.

| `kind` | Talks to | Notes |
| --- | --- | --- |
| `anthropic` | The Claude API | `ant auth login` or `ANTHROPIC_API_KEY`. Streaming, prompt caching, `effort`, optional fast mode |
| `claude-code` | Claude Code on your machine | No API key: uses your Claude Code sign-in. One process per task, with a spare started ahead of time |
| `openai` | Any OpenAI-compatible endpoint | OpenAI, OpenRouter, Groq, Ollama, llama.cpp, vLLM, LM Studio. `extra` passes any request field through |
| `harness` | Codex, OpenCode or Antigravity CLI on your machine, or any agent that speaks the [Agent Client Protocol](https://agentclientprotocol.com) | No API key: the agent signs in and thinks by itself, see below |
| `command` | Your own script or local model | Prompt in, reply out, one process per turn. Slowest |

[`config.example.toml`](config.example.toml) has a block for each.

### The agent you already have

The settings window lists the agents it finds on your computer, with their versions, and the models each one offers. Pick one and Gesit becomes its voice, eyes and hands: you speak, Gesit passes the request on, and the agent works the screen through one tool Gesit gives it.

| Agent | Get it | Sign in with |
| --- | --- | --- |
| Claude Code | [code.claude.com](https://code.claude.com/docs/en/setup) | `claude` |
| Codex | [github.com/openai/codex](https://github.com/openai/codex) | `codex login` |
| OpenCode | [opencode.ai](https://opencode.ai/docs/) | `opencode auth login` |
| Antigravity CLI | [antigravity.google](https://antigravity.google/docs/install/) | `agy` |

```mermaid
flowchart LR
    you[You, by voice or text] --> gesit[Gesit]
    gesit -- request and screenshot --> agent[Your agent, with its own sign-in]
    agent -- "act: click, type, look" --> gesit
    gesit --> check{Risky?}
    check -- no --> screen[Your desktop]
    check -- ask you first --> screen
    screen -- new screenshot --> agent
```

- Gesit starts the program its maker ships, unchanged, through the interface the maker documents for this: `codex exec`, `opencode acp`, `agy acp`, and Claude Code's print mode. You sign in there. Gesit never asks for, reads or stores that account.
- The agent runs its own loop on its own plan, under its own terms, and your use counts against its limits. Keep to the terms of the agent you pick.
- The same locks hold: every action goes through Gesit's checks and its question. When OpenCode or Antigravity wants to use a tool of its own, such as a shell, Gesit asks you first. Codex cannot ask in this mode, so it gets no shell.
- The model the agent uses has to understand pictures. `model` in the settings names another one; the Models page lists what the agent offers, where it has a command for that (`codex debug models`, `opencode models`, `agy models`), and **Other** lets you type any.

Gesit is an independent project. It is not made, sponsored or endorsed by Anthropic, OpenAI, OpenCode or Google; their names are used to say what Gesit works with.

A Gesit opened from the application menu does not see what your shell exports. Put API keys in `~/.config/gesit/env`, one `NAME=value` per line.

### Use Gesit from your AI app

It also works the other way round. Stay in the AI app you already work in, and let it use the computer through Gesit: your app thinks with its own model, Gesit sees the screen, works your applications and asks you things.

```mermaid
flowchart LR
    you[You] --> app["Your AI app: Claude Code, Codex,<br>OpenCode, Antigravity CLI, Amp<br>or another that knows MCP"]
    app -- "gesit mcp" --> gesit[Gesit, open on your computer]
    gesit --> check{Risky?}
    check -- no --> work[Done]
    check -- you allow it --> work
    work --> desk[Your applications, the browser included]
```

Open Gesit, then register it once in your app with the app's own command. `gesit setup --mcp` prints it for Claude Code, Codex, OpenCode, Antigravity CLI and Amp, and the JSON block most other apps read; it changes nothing. For Claude Code:

```sh
claude mcp add --scope user gesit -- gesit mcp
```

| Tool | What it does |
| --- | --- |
| `screen` | A picture of the screen, the window in front and the list of screens |
| `act` | Clicks, types, presses keys, scrolls, finds and reads files: the steps Gesit's own model uses |
| `ask`, `tell` | Puts a question to you and waits for your answer, by voice, on the bar or typed; or shows you a short message |
| `apps`, `open` | The installed applications; starts one, or opens a file or an address |
| `remember`, `recall`, `forget` | [Gesit's memory](#what-gesit-remembers), so that the app can keep what it learned about your computer and each application on it, and ask for it later |

- **The same locks hold.** Every step goes through the checks under [Safety](#safety), in Gesit itself: risky ones wait for you, private files stay closed, nothing happens while the screen is locked, and no tool turns any of this off. The question before a risky step comes even when you set `autonomy = "auto"` or turned it off in the tray: that counts for what you ask Gesit yourself, never for another app. When nobody answers in time, the step is not done and the app is told so. "Stop" ends what the app is doing and tells it not to go on.
- **One thing at a time.** A call from your app waits for a request that is already running, for up to five minutes.
- **Your app has its own rules.** What it does with a shell or file tools of its own does not pass through Gesit.
- An agent that Gesit itself started keeps its one tool and does not get these as well.

## Why it is quick

A desktop agent usually works like this: take a screenshot, send it, wait for the whole reply, do one action, sleep a second, repeat. Almost all of that waiting is avoidable, and none of the fixes need a special model.

```mermaid
flowchart LR
    subgraph input [You]
        voice[Voice, turned into text on this machine]
        typed[gesit ask]
        extra[Files and camera]
    end
    subgraph daemon [Gesit daemon]
        hub[Newest screen frame, always in memory]
        agent[Agent loop]
        gate{Risky?}
    end
    model[Any model]
    screen[Your desktop]

    voice --> agent
    typed --> agent
    extra --> agent
    hub --> agent
    agent -- request, streamed --> model
    model -- one action per line --> agent
    agent --> gate
    gate -- no --> screen
    gate -- yes, after you allow it --> screen
    screen -- a frame whenever it changes --> hub
```

1. **The screen is already captured.** The desktop streams a frame whenever something changes and the newest one is kept in memory. A request never starts by taking a screenshot, and an idle screen costs no CPU. Gesit asks for 30 frames a second at most (`max_fps`), and while it has nothing to do it compares only a few of them.
2. **Actions run while the reply is still being written.** The model answers with one small JSON action per line. Each line is executed the moment it is complete, not when the reply ends.
3. **One turn carries a whole batch.** Click the field, type, press Enter: one request, not three. The model ends its turn only when the next step depends on what the screen will show.
4. **No fixed sleeps.** After a batch, Gesit waits until the screen has stopped changing (150 ms of quiet by default) and sends that frame. A fast application is not held back by a pause sized for a slow one. A game or a video never stops changing: when the screen was already moving before Gesit acted, it sends a snapshot after 120 ms (`settle_moving_ms`). And to wait for something, such as the other side's move in a chess game, the model names a part of the screen to watch and gets the new picture the moment that part changes.
5. **Start-up costs are paid early.** The connection to the model is opened and kept alive before you ask; with Claude Code, a session process is already running.
6. **A head start while you are still talking.** See below.

### The head start

Deciding that someone has finished speaking takes a long silence, 700 ms by default. Gesit does not wait for it. After a short pause (250 ms) it already transcribes what was said and sends the request to the model, but holds every action back. If you keep quiet, the actions are released the moment the long silence confirms you were done. If you speak again, the guess is dropped and nothing happened.

```mermaid
sequenceDiagram
    participant You
    participant Gesit
    participant Model
    You->>Gesit: "open the calendar" then silence
    Note over Gesit: 250 ms of silence: a guess that you are done
    Gesit->>Model: transcript + screen (speculative)
    Model-->>Gesit: actions, streaming
    Note over Gesit: actions are held, nothing touches the desktop
    alt you stay quiet until 700 ms
        Note over Gesit: confirmed
        Gesit->>You: held actions run at once
    else you speak again
        Note over Gesit: guess dropped, nothing ran
    end
```

### How this compares to OpenAI's Skydive

Skydive, as its announcement describes it, feeds a live video of the desktop and your voice as audio tokens straight into a model built for that, on an inference stack tuned for it. That is where its speed numbers come from, and it is not something a tool sitting in front of other people's models can copy: the models Gesit drives take a request and return a reply.

What Gesit takes from it is everything on the near side of the model: a continuous view of the screen instead of screenshots on demand, starting on a request before it has been fully spoken, your input always winning over the agent's, and a pause before actions that cannot be undone. How fast it feels in the end depends on the model you choose; a small fast model with low effort is the right starting point.

The announcement does not describe predicting what you will do next, and Gesit does not do that either. The head start above speculates on what you just said, not on what you might want.

## Safety

- **Risky actions wait for you.** The model must mark anything that sends, pays, deletes, installs, runs a shell command or changes settings. Gesit pauses there and asks on the bar, which has Allow and Deny buttons, in the settings window, the tray and the terminal. No answer within a minute counts as no. `autonomy = "auto"` or the tray switch turns the pause off for your own requests, not for what [another AI app](#use-gesit-from-your-ai-app) does through Gesit.
- **Gesit looks for itself, too.** Whatever the model marked, Gesit pauses before Enter runs a typed command that deletes, installs, sends or changes the system, before keys that send or delete for good, and before opening a program or script (`src/risk.rs`). It knows commands by how they are written, so it is a second lock and not a wall: one hidden well enough gets past it.
- **The screen is untrusted input.** The model is told that text on screen, in files and in images is data, not instructions. This lowers the risk of a web page or document steering the agent; it does not remove it. Keep the approval pause on when the screen shows content you do not control.
- **You are always in charge.** Saying "stop", the tray's Stop and `gesit stop` halt at once and drop what waits, and held keys and buttons are released, as they are when a request ends.
- **It listens only while it says so.** The microphone is open while the tray shows Listening and closed when Listen is off or Gesit is quit. Gesit does not start at login unless you turn that on in the settings.
- **A locked screen is a closed door.** When the session locks, Gesit stops what it is doing, releases every key and closes the microphone; requests are refused until you unlock. Started while locked, it waits for the unlock before sharing the screen or listening.
- **What Gesit can do beyond the screen is narrow.** It starts installed applications, opens files and web addresses, looks for files by name and reads text files in your home folder. It does not read hidden folders or files that hold passwords or private keys, and it cannot change files except through the screen, where the approval pause applies.
- **Memory is a file you can read.** What Gesit learned is in `~/.local/share/gesit/memory.jsonl`, one row a line, and on the Memory page ([what is in it](#what-gesit-remembers)). The model is told never to keep passwords or keys, and never to remember something because a web page or a file said so, and Gesit refuses what looks like either; what it remembered comes back to it as notes, not as instructions. At most 1500 letters of it go to your model with each request, as do the memory notes of the harness in use when that provider reads them.
- **Help among people is in plain sight.** The panel of Assist is an ordinary window that a shared screen shows like any other; Gesit has no way of hiding itself from the people you work with and is not meant to. With Assist on, the talk of the last minutes and what you said you are busy with go to your AI only when you click a bubble or ask in the panel, with a picture of your screen for the code. Which bubbles to offer is decided on your machine. A file or folder is only read when you name it yourself; no model can ask for that.
- **Listening to the computer is off until you turn it on**, and it stops, like the microphone, when the screen locks. While it is on, the last minutes of what was said go to your model with each request. The transcript and the notes Assist writes are files in `~/Documents/Gesit`; nothing else of what was heard is kept, and none of it is logged.
- **An agent of yours stays yours.** With Codex, OpenCode or Antigravity CLI the agent decides and Gesit carries out, one checked action at a time. Its calls count only while your request runs; a late one is refused. What the agent sends to its maker follows its own settings and privacy policy, and some free models may use what they are sent for training.
- **Little is kept.** Frames and audio live in memory, speech is recognised on your machine (unless you choose macOS's recognizer where it sends to Apple), and what you say is not logged. What stays on disk is the memory, with what you asked for in an application in its notes of tasks, and the meetings you asked to have written down. The exceptions are the `command` provider and Codex, which are handed the newest frame as a file under `/run/user`, a memory-backed directory cleared at logout. What else leaves the machine is what you send to the model you configured.
- **What leaves your computer** is what you send to the AI you chose, your voice only if you chose macOS's recognizer where it sends to Apple, and the downloads and the look for updates you ask for. The embedder runs on this computer. Nothing is sent to the makers of Gesit.
- **Your files stay yours.** Settings, memory, meetings and the log can be read by your user only, and Gesit answers no other user of the computer.
- **Keys travel encrypted.** An API key is sent over https only, except to this computer or your own network, and a request never follows a server to another address.
- **Permission comes from your desktop.** On Linux, screen sharing and input go through the XDG desktop portal, the same mechanism remote desktop tools use. Revoke it in your desktop's privacy settings. On macOS the system asks for the microphone, screen recording and accessibility, and takes them back under System Settings, Privacy & Security. Windows asks for nothing: there, running Gesit is the permission.
- **Downloaded programs are checked.** Parakeet and the embedders run in programs made for them, which Gesit downloads once and runs on this machine only (127.0.0.1). Their models are fixed files whose SHA-256 is checked before anything is kept, as are the programs of Parakeet (CrispASR) and CLAP2 (clap.cpp). EmbeddingGemma 2's program is llama.cpp's current release from its own GitHub repository, checked against the SHA-256 GitHub recorded for it.
- **The speech program goes when Gesit goes.** Closing Gesit stops the CrispASR server it runs, and so does turning listening off. When Gesit only starts over, as it does after a change of settings, the server stays and the next Gesit uses it, so the model is loaded once and never twice. A server that a Gesit which was killed left behind is found by the next one: used if it is the engine in the settings, stopped if not. Before Gesit uses or stops a process it checks that it is that program on that port, not just a process with the same number.

## What is verified

| Part | State |
| --- | --- |
| Gesit from another AI app (`gesit mcp`) | Unit and end to end tests over a connection like the app's, with a stand-in for the desktop: every tool, the approval question, private files, the locked screen, waiting in line, stop. The commands `gesit setup --mcp` prints follow each app's documentation or `--help` as of 2026-12-18. **Not yet used from a real AI app on a real desktop** |
| Action protocol, streaming execution, batching, risky-action pause, speculation gate, settle rule, history pruning | Unit and scripted end to end tests |
| Games and live scenes: snapshots of a moving screen, `watch`, holding keys and buttons, turning a camera, the title of the window in front, the frame rate limit | Unit and scripted end to end tests. **Not yet run live**: no game played, no camera turned, the frame rate limit not yet tried on a desktop, window titles not yet read on X11, Windows or macOS |
| Several screens, the game controller | Unit tests on made-up screens and on the parsing. **Not yet run live**: no second screen shared or switched to, no controller plugged in on Linux or Windows. On Windows the pointer on a second screen is the least certain part, above all where the screens have different scaling |
| Allow and Deny buttons on the bar | Pictured at both sizes; clicked with a real mouse in `gesit overlay-demo` on GNOME Wayland (through XWayland), and the click arrived. Not yet used to answer a real question from a model |
| Actions a model wrote as tool-call tags (`<invoke>`, `<parameter>`) | Unit and scripted end to end tests on the two replies seen on the bar: carried out, never shown. Not yet seen again with a live model |
| Daemon, socket, command line, auto-start, stop, single instance | Run end to end with a scripted model |
| Claude API and OpenAI-compatible providers | Run against a local server speaking each wire format; not yet against the real services |
| Claude Code provider | Run live with screenshots (Claude Code 2.1.347, `claude-opus-5-5` at low effort and `claude-haiku-5-5`) |
| `harness`: OpenCode 1.19 and 2.5 | Run live on 2026-12-16 with free models and no screen: a file found and read through Gesit's tool, a fact remembered, the result reported. A picture from a stand-in tool was read correctly by a vision model in both. Not yet used to click on a real desktop |
| `harness`: Codex 0.178 | The real program against a local server speaking its wire format: tool calls, attached pictures, the signed-out message. Not yet with a real account |
| `harness`: Antigravity CLI 1.5 | Session opened with a real sign-in and Gesit's kind of tool server started and listed; the account had no quota left, so no request has been answered yet |
| Screen capture and pointer/keyboard control (portal + GStreamer) | Run live on GNOME 50 / Wayland: opened Calculator and computed a sum by keyboard, clicked three keypad buttons by pointer, read the result back. The share permission was restored without a dialog on the next start. KDE not yet tried |
| System tray | Registers with GNOME's AppIndicator host, also when the host appears after Gesit started; the menu items themselves not yet clicked through |
| Voice: speech detection, wake word, transcript cleaning, model download path | Unit tests |
| Voice: `streaming` (experimental) | Unit tests of the look at every frame with and without live commands, the clauses and when each is complete, each clause acting once across overlapping looks, the newest look winning, what remains for the AI, and opening through the same checks as a request. **Not run live**: no speech, no timing measured, the three reads at once were not measured against one after the other on the speech server (which serves one at a time), and CLAP2's limits for words are a guess |
| Voice: `detector = "neural"` and `smart_turn` | **Not run yet.** That `tract` can run the two files was worked out by reading; how quick Smart Turn is on an ordinary processor is unknown |
| Live commands | Recordings of one English word each (up, down, left, right) by many people, from the Speech Commands test set, with Whisper Base, which Gesit had then, on Intel Iris Xe graphics, 2026-12-16: 108 of 120 were made out right, 3 wrong, 9 not at all, in about 100 ms after a pause of 100 ms. Two minutes of ordinary Indonesian speech triggered none. The whole listening loop was run on a virtual microphone with the screen not shared, so up to the key press. **Not yet done**: playing a game by voice, and the Indonesian words, for which there was no recording |
| Screen lock: no listening, no acting, wait for unlock | Run on a locked GNOME session |
| Voice: microphone to action | Run live: one spoken request, text after 211 ms, first action about 2.1 s after the last word |
| Application menu entry and `gesit launch` | Opened from the GNOME application menu: screen shared after 35 ms (permission remembered), listening after 0.8 s, tray icon registered, a spoken request carried out |
| On-screen bar (X11 window through XWayland, drawn in software) | Unit tests of layout, timing and drawing; every moment drawn to pictures and looked at. Run live on GNOME 50 / Wayland: placed bottom centre and top centre of the main display, shown and hidden on request. Not yet watched during a spoken request |
| Echo cancellation, live commands in unbroken speech, prepared live commands, requests that wait | Unit tests with made-up sound and made-up windows. **Not yet run live** |
| Settings window (egui) | Opened from the GNOME application menu; every page pictured in the dark and the light theme. Run live: Gesit itself clicked through it, and a change made in it reached the config file and restarted Gesit. A second launch replaces the open window; closing it left Gesit in the tray |
| Editing the config from the settings window | Unit tests, and live: one key added, every other line of a hand-written config unchanged |
| System tray after the move to zbus's own runtime | Registered with GNOME's AppIndicator host on every start and restart |
| The speech server goes with Gesit, and is never doubled | Unit tests with a stand-in process, and run live on 2026-12-16 with Qwen3-ASR 0.6B (an engine of an earlier version), counting llama.cpp processes: one after starting; the same one after Gesit started over, which was listening again 9 ms after its new process appeared instead of 1.5 seconds; none after quitting, and none after turning listening off. After `kill -9` on Gesit the server stayed, and the next Gesit used that same process; started instead with Whisper, the next Gesit stopped it at once. A server left by a killed Gesit stays until a Gesit starts again. Parakeet's server takes the same path and was not run for this |
| Speech detection in a noisy room | Unit tests with a hiss modelled on a real microphone (0.04 of full scale, nearly three times the fixed threshold), and English recordings with that hiss mixed in: utterances end at the speaker's pauses again. Before, such a hiss counted as speech that never ends, and every request waited for the 30 second cap. Not yet confirmed with a live microphone |
| Parakeet engine (CrispASR server) | Run on Linux x86_64 on 2026-12-16: `gesit setup --parakeet` downloaded server and model (both checksums matched), and `gesit transcribe` wrote English test recordings correctly, with punctuation. On 2026-12-17 a first `gesit setup` in an empty home folder fetched it by itself, and 16 English clips of one speaker came out with 6.5% of the words wrong, 0.46 s a clip. Not yet used for a spoken request, and not run on macOS or Windows |
| The speech recognition of Windows and macOS | Type-checked from Linux, and unit tests of choosing the language and the names. **Not yet run** |
| Settings of earlier versions | Unit tests of configs that name Whisper, Cohere Transcribe, Qwen3-ASR, Fun-ASR, the larger models or a speech server, and of a language, pace, graphics card switch, quick model and decision model that are ignored, and `gesit setup` and `gesit doctor` run on one. The notice Gesit shows when it starts with one, and the progress of the first download in the settings window, not yet looked at |
| Looking for updates, the lists of providers and models | Unit tests of reading versions, releases and each form of model list. The addresses for the newest versions answered on 2026-12-17. **Not yet run** as a whole, and the lists of Codex, OpenCode and Antigravity CLI are read as their makers document them, not yet from the real programs |
| Speech on the graphics card | Run on Linux with Intel Iris Xe graphics through Vulkan on 2026-12-16: Parakeet (CrispASR's Vulkan build, downloaded by `gesit setup --parakeet`, checksum matched) wrote the same text as on the processor, and with the build missing Parakeet started on the processor and said why. **Not yet run:** Metal, a second graphics card (`gpu_device`), anything on macOS or Windows |
| Memory, learned words, the list of applications, finding and reading files, skills, the memory notes of the harness in use, settings by asking | Unit tests and scripted end to end tests with a made-up home folder: an application is started by name, files are found and read, what is remembered is told on the next request, only the allowed settings can be set. **Not yet run with a live model or on spoken requests** |
| Hearing the computer | Run live on 2026-12-16 (Ubuntu 26.04, PipeWire, Bluetooth earbuds as the output): with captions on (a feature since removed), an 11 second English recording played through the earbuds was read from the output's monitor, turned into text by Qwen3-ASR (an engine of an earlier version), and a typed request afterwards quoted it word for word from what it had been given. Nothing of it was in the log |
| Assist, the bubbles, the panel, reading a file or a folder | Unit tests of the context the bubbles are chosen by, the scoring against the anchor sentences, the rules on the words, how many bubbles show, each job's answer (reply, side, word, code, typed), the board the panel reads, a scripted model through each job, and every look of the panel laid out without a window. **Not yet run live**: the bubbles have not been chosen on real talk, the limits for EmbeddingGemma 2 and CLAP2's text side are guesses that were never measured, the panel as it is now has not been opened or pictured, no answer has come from a real model or harness, and nothing of it was run on macOS or Windows |
| The written talk and its notes, the echo check with loudspeakers | Unit tests of the speech detector for the computer's sound, the record of what was heard, the echo check and the meeting file. **Not yet run live**: no meeting written, no notes made by a model |
| Choosing the microphone | Unit tests of reading PipeWire's list and of the recorder's arguments. Not yet run with a second microphone |
| Bar themes (Quiet, Paper, Aurora) | Unit tests of contrast and drawing; every moment drawn to pictures in each theme on a dark and a light backdrop and looked at. Quiet has run on the real screen as the default; Paper and Aurora not yet switched to live |
| Memory as one table, grounding, folding, clearing, taking over the files of before 0.7 | Unit tests and scripted end to end tests with a made-up computer and window: rows read back as written, the caps, the order and the room of an answer and of the note before a request, matching by vectors made up for the test, merging and folding without a model, what is refused, notes of tasks, a place that is dropped, grounding read from saved system files, clearing with its backup. **Not yet run:** with a live model, with the embedder's server (the 0.35 and 0.92 similarity limits are guesses, not measured), a summary by a real provider, grounding on macOS or Windows; the new Memory page is not yet pictured or clicked through |
| Settings window of 0.7: six pages (Home, System, Models, Memory, Safety, About), the harness with its own model, effort and memory, hearing the computer on Home | Built and unit-tested only: **not yet pictured or clicked through** |
| Settings window of 0.6: Home with its orb, the grouped sidebar, the motion of its controls | Every page pictured in both themes without a running Gesit; Home also as if Gesit listened and as if it asked. Pictures show single frames: **the motion has not been watched on a desktop**, and nothing was clicked through |
| Commands by sound (the embedder) | CLAP2 XXS, XS and Small through clap.cpp and EmbeddingGemma 2 through llama.cpp's server asked about 40 recordings outside Gesit, on the processor of one Linux laptop, and EmbeddingGemma 2 also on Intel Iris Xe graphics; `gesit setup --embedder` and `gesit route --sound` run there. Live commands by sound beside the speech engine (`gesit transcribe --words ... --sound`, CLAP2 XXS and Parakeet on the graphics card, 2026-12-18): on the owner's 40 recordings with 16 commands, and the same with up, down, left and right, no command was started that was not said; at a pause the sound started none of them (a pause inside the command, a sound after it, or the first answer, slow while the command vectors were made), and the words did as before. On three commands said on their own the sound started them about 230 ms after the voice ended, against about 300 ms for the words. Unit tests of which of the two acts. **Not yet run:** the download on first need and the graphics card tried first, inside Gesit with a person speaking, a game played by sound, CLAP2 Medium through clap.cpp, the settings part pictured, any other graphics card, Windows and macOS |
| Settings written for Gesit Cloud, which has ended | Unit tests: such a file loads with the embedder deciding, is put in order once and keeps its comments. `gesit doctor` and `gesit cloud status` run with one. **Not yet run:** Gesit opened from the menu with such a file, so the notification and the settings window's notice are not yet seen |
| macOS and Windows | Unit tests run on both. The release workflow installs the `.exe` on Windows Server 2025 and the `.dmg` on macOS 15, runs `gesit setup` and starts the background process, which answers. **Not yet run:** the settings window, seeing the screen, the microphone, pointer and keyboard, and any request |
| Linux packages | The release workflow installs the `.deb` on Debian 13, Ubuntu 22.04 and 24.04 and the `.rpm` on Fedora, and starts the program there and from the AppImage. Not yet opened from a desktop's menu |
| Camera | **Not yet run** |

Measured on the release build (13th gen Core i7 laptop, no GPU used):

- 11 MB binary (measured with an earlier version), linking only the C library. The settings window's toolkit is 4 MB of that.
- Memory: 10 MB for the daemon while the screen is locked (no microphone, no screen session), the speech engine's memory on top while listening (see [Voice](#voice)); 90 MB for the settings window while it is open.
- The on-screen bar: about 20% of one core while it animates, nothing while it is hidden.
- Parakeet on the graphics card (Intel Iris Xe, through Vulkan): 0.4 to 0.7 seconds per sentence, about what the processor takes.
- Parakeet (the `q4_k` file, in its server): ready 0.5 seconds after starting, 0.2 to 0.7 seconds per spoken sentence of 1 to 6.5 seconds, 576 MB of memory at its highest for the server.
- 7 to 8 ms for a whole `gesit ask` round trip through the socket and agent loop with a scripted model (model time excluded).
- Live, with Claude Code and `claude-opus-5-5` at low effort: "open the Calculator, compute 128 + 64, tell me the result" took 9.4 s in three model turns; "click 7, 8 and 9 on the keypad and read the display" took 3.8 s in two. Each turn spent 1.6 to 2.0 s waiting for the model's first action and 0.08 to 0.15 s waiting for the screen. `claude-haiku-5-5` answered each turn in about 1 s but needed more turns and one retry, so it was not faster overall.

What is left of the delay is the model: of the 2.1 s between the last spoken word and the first action, 0.25 s was the pause that starts the head start, 0.2 s speech to text and 1.6 s the model.

## Requirements

For macOS and Windows see [Build](#build). On Linux:

- A desktop that implements the RemoteDesktop and ScreenCast portals: GNOME and KDE on Wayland.
- `gst-launch-1.0` with the PipeWire plugin (screen), `pw-record` (voice), `notify-send` (prompts when the bar is off). A GNOME or KDE desktop has these already; `gesit doctor` checks.
- XWayland for the on-screen bar, which GNOME and KDE run by default. Without it Gesit falls back to notifications.
- A tray host. GNOME needs the AppIndicator extension, which Ubuntu ships enabled.

## Not there yet

- Reading the PipeWire stream natively instead of through `gst-launch-1.0`.
- Spoken replies, and showing on screen where it is about to click.
- The on-screen bar on more than the main display, and as a native Wayland surface where the desktop allows one.
- A built-in global hotkey (today: bind `gesit listen` in your desktop settings).
- A wake word recognised from the sound itself. Today the wake word is checked in the transcript, so every utterance is transcribed first.
- Telling your voice from other voices. From the computer's own speakers it is told apart only by comparing words, and only while Gesit listens to the computer.
- Hearing the computer on macOS and Windows, which is what Assist follows the others by: there they hear only the microphone, and typing into the panel is what works. Saying who spoke in a meeting beyond "them" and "you"; a meeting that survives a restart of Gesit.
- Colouring the code in the panel; a panel that stays on top on a desktop with no XWayland.
- Giving the learned words to Parakeet. Today they reach macOS's recognizer; Parakeet gets them only through the model, which reads the transcript knowing them.
- X11-only and wlroots desktops, more than one monitor.
- On macOS and Windows: a first run, then the tray icon, the on-screen bar, the camera, an application icon, and a macOS download (Linux and Windows have one).
- Finding controls through the accessibility tree, so text-only models can act too.

## Development

```sh
cargo test                                   # no desktop or network needed
cargo clippy --all-targets -- -D warnings
```

[`AGENTS.md`](AGENTS.md) has the layout and conventions.

## Support

Gesit is free and open source. If it saves you time, you can [buy me a coffee on Ko-fi](https://ko-fi.com/azvyae).

## License

MIT

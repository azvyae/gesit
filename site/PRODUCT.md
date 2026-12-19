# Product

<!-- impeccable:product-schema 1 -->

The owner delegated the interview: everything below comes from the brief and from the README of Gesit (read again on 2026-12-19 for version 0.7.0). Lines marked (assumed) were inferred, not confirmed.

## Platform

web

## Stack

Static HTML, CSS and JavaScript (GSAP) written by a small Bun script into `./build`, served by a Cloudflare Worker with static assets. The demo videos come from an R2 bucket through the same Worker.

## Users

- People who already work in an AI app (Claude Code, Codex, OpenCode, Antigravity CLI, Amp or another that knows MCP) and want it to use the computer too.
- People with a Windows, Mac or Linux computer who want to ask it for things out loud. The site is Indonesian first, English second; Gesit itself hears English only (typed requests can be in any language the user's AI understands). The owner does not want the site to speak to a Linux niche.
- People for whom a mouse and keyboard are slow, painful or out of reach, and people who lose the thread in a meeting.
- People who searched for something specific (a Jarvis for PC, voice control for Windows, an alternative to another product) and land on a guide.

## Product Purpose

Gesit is an open-source app that gives an AI hands, eyes and ears on a computer: it sees the screen, moves the pointer and keyboard, works in the person's own browser through the screen like any other app, listens and asks. The thinking is done by the AI the person already has. _Gesit_ is Indonesian for nimble.

The site succeeds when a visitor can say what Gesit does, what it needs, how far along it is and how to reach its maker, after one page.

The home page shows five things, each as a pain and its way out: small chores take a dozen clicks (say it once), an AI with your mouse is scary (it asks first), assistants upload your voice and tie you to a subscription (speech to text on your machine, any model), an AI in a browser of its own has none of your sign-ins (it works in yours, through the screen, nothing to install in the browser), and a call moves on while your mind is elsewhere (Assist offers bubbles to click: a reply, the code, a side to take, a question, the word).

After them come two smaller ones side by side (short commands at once, rough words into a tidy text), what it remembers, the AI apps it works with, and what it costs: nothing.

## Positioning

**The hands, eyes and ears of the AI app you already use.** The app thinks with its own model, and Gesit does the looking, clicking, typing, listening and asking. Gesit also works alone, by voice or typed, with the same AI behind it.

Two uses, said side by side: an assistant for everyday jobs, and accessibility for people for whom a mouse and keyboard are slow, painful or out of reach. Accessibility is a goal, not a tested claim: nobody who relies on assistive technology has tried Gesit and it does not read the screen aloud, so every text that offers it says so and tells people to keep their current tool as the main one. Assist is a help and no treatment for anything.

Gesit is never promoted for games: no wording, picture, animation or guide (owner, 2026-12-17). What the program can do there is in its README.

## Operating Context

A desktop with a microphone, a tray icon, a small bar at the edge of the screen that shows what was heard, and a question with Deny and Allow before anything risky. Gesit has to be open for an AI app to use it. The tray icon and the bar are on Linux only so far.

## Capabilities and Constraints

- The source is public at github.com/azvyae/gesit (MIT). A release has Linux x86_64 packages (.deb, .rpm, .AppImage), a Windows x64 installer (.exe) and a macOS disk image (.dmg, Apple Silicon). No zip or tar files are offered. The Windows and macOS packages are unsigned, and have only been installed and started on test machines by the release workflow.
- The download buttons point at `releases/latest/download/<fixed file name>`, so a new release needs the same file names.
- Early: made and run on one real desktop (Ubuntu 26.04, GNOME 50, Wayland). KDE has not been run, and nobody has worked with it on macOS or Windows.
- **From an AI app**: `gesit mcp` gives any app that knows MCP the screen, pointer, keyboard, applications, questions and memory. `gesit setup --mcp` shows the line to add per app. The same locks hold as for a spoken request; what the app does with its own tools does not pass through Gesit. Tested with a stand-in, not yet used from a real app on a real desktop.
- **Browser**: since 0.7.0 there is no browser companion, extension or Connect page. Gesit works the person's own browser through the screen, pointer and keyboard like any other app, so their sign-ins are there. Risky steps (send, pay, delete) ask first.
- **Settings** (0.7.0): six pages, Home, System, Models, Memory, Safety, About. The person chooses three things: the harness (Claude Code, Codex, OpenCode, Antigravity CLI or a custom API, each with its own model, effort and whether its memory is read), the speech engine and the embedding model (CLAP2 or EmbeddingGemma 2). Home can ask for the screen share again and has "Also hear the computer's sound". Built and unit-tested only, not yet clicked through.
- **Assist**: the conversation helper for calls, interviews and discussions in any app, off until turned on. It always hears the computer's sound (Linux only; elsewhere the microphone and typing into the panel) and offers bubbles (Suggest a reply, Show the code solution, Agree, Disagree, Neutral, Ask a question, Find the word) that go to the person's AI only on a click, or a question typed in the panel. It writes notes as text files. It hears English. Its panel can be resized and faded, stays on top and is an ordinary window that a shared screen shows; never suggest hiding it. Not yet run live.
- **Speech to text** runs on the machine and hears English only: Parakeet on every system, and the system's own recognizer on Windows and macOS (not yet run; on macOS it may work through Apple). Qwen3-ASR, Fun-ASR, the larger models, the speech server, captions, translation and the language choice are gone (0.7.0), and so are Whisper and Cohere Transcribe. The recording leaves the computer only through that recognizer of macOS.
- The text of a request, a picture of the screen, what Gesit remembers, the memory notes of the harness in use (when it reads them), the installed applications, the folder names in the home folder and any text file it reads go to the model the person chose. With Assist, the recent talk goes only on a click. Say all of it.
- **Memory** is one file on the computer, `memory.jsonl`: short rows about the person, the computer and each application, folded into summaries by itself. The Memory page lists the rows with a button to drop one, Clear memory and Ground again (learns this computer: system, apps used lately, browser, terminal, folders). Gesit refuses what looks like a password, a key or a card number, by how it is written. Not yet run with a live model.
- MIT licence. Gesit is free and open source, all of it: no price, no paid version, no waitlist, no account and no form. Nothing in it is sold.
- **Gesit Cloud**, a paid service for quick decisions, has ended (2026-12-18) and is never named on the site. Settings written for it still load in the app.
- **Streaming mode** (`voice.streaming`, 0.7.0) is experimental: it acts on spoken commands as they are said, clause by clause ("open Google Chrome, open Instagram and open X" opens each the moment its name is clear). Not yet tried with real speech. Mention it modestly, if at all.
- **Decision by sound** (the embedder, from 0.5.0) is experimental: a small model on the computer compares the sound of what was said with the commands at hand and starts one without waiting for the words. It was tried on recordings, not yet with a person speaking. Mention it modestly, as experimental, if at all.
- Short words run at once only after the person agreed on them (live commands). Rewording rough speech is done by the AI model, and sending asks first.
- No numbers on speed, processor or memory on the site.

## Brand Commitments

- The name is written Gesit, the maker is Azvya Erstevan, contact hi@azvya.dev.
- The site must not look like azvya.dev, Dot Dev Studio or Saitobench, nor like Harbor or Tutoricode.
- Copy is written by agy (the Antigravity agent), never by the coding agent. AI makers are named in plain text where their apps are explained, in the legal pages, in the joke bar and in guides whose search names one or that say how to connect one. Their logos appear only in the joke bar under the hero, which has no text but its heading; the terms say nobody sponsors Gesit. Never a hint of endorsement.

## Evidence on Hand

- One real picture of the on-screen bar: `src/assets/img/bar.webp`.
- `assets/gesit.svg` in the Gesit repository, the app icon.
- Measured once, on one laptop (README, "What is verified"). The site does not use these as claims. The two pauses that define the head start, 120 ms and 400 ms (the quicker end of speech, always on since 0.7.0), are in the program and may be shown as such.
- There are no testimonials, users or stars. None may be invented.

## Product Principles

1. Say what has run and what has not.
2. Show the mechanism instead of praising it.
3. What leaves the machine is said next to what stays on it.
4. The home page is enough to decide; a guide answers one question.

## Accessibility & Inclusion

WCAG 2.2 AA. Complete without JavaScript. Nothing moves under `prefers-reduced-motion`.

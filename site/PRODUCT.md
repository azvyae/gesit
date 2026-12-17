# Product

<!-- impeccable:product-schema 1 -->

The owner delegated the interview: everything below comes from the brief and from the README of Gesit (read again on 2026-12-17 for version 0.4.0). Lines marked (assumed) were inferred, not confirmed.

## Platform

web

## Stack

Static HTML, CSS and JavaScript (GSAP) written by a small Bun script into `./build`, served by a Cloudflare Worker with static assets. The demo videos come from an R2 bucket through the same Worker.

## Users

- People who already work in an AI app (Claude Code, Codex, OpenCode, Antigravity CLI, T3 Code, Amp or another that knows MCP) and want it to use the computer too.
- People with a Windows, Mac or Linux computer who want to ask it for things out loud. Indonesian first, English second. The owner does not want the site to speak to a Linux niche.
- People for whom a mouse and keyboard are slow, painful or out of reach, and people who lose the thread in a meeting.
- People who searched for something specific (a Jarvis for PC, voice control for Windows, an alternative to another product) and land on a guide.

## Product Purpose

Gesit is an open-source app that gives an AI hands, eyes and ears on a computer: it sees the screen, moves the pointer and keyboard, works in the person's own browser, listens and asks. The thinking is done by the AI the person already has. _Gesit_ is Indonesian for nimble.

The site succeeds when a visitor can say what Gesit does, what it needs, how far along it is and how to reach its maker, after one page.

The home page shows five things, each as a pain and its way out: small chores take a dozen clicks (say it once), an AI with your mouse is scary (it asks first), assistants upload your voice and tie you to a subscription (speech to text on your machine, any model), an AI in a browser of its own has none of your sign-ins (it works in yours, in the tabs you give it), and a meeting moves on while your mind is elsewhere (Assist says it again in plain words).

After them come two smaller ones side by side (short commands at once, rough words into a tidy text), what it remembers, the AI apps it works with, and what it costs: nothing for the app, and Gesit Cloud as an extra.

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
- **From an AI app**: `gesit mcp` gives any app that knows MCP the screen, pointer, keyboard, applications, questions, memory and browser. `gesit setup --mcp` shows the line to add per app. The same locks hold as for a spoken request; what the app does with its own tools does not pass through Gesit. Tested with a stand-in, not yet used from a real app on a real desktop.
- **Browser companion**: an extension for the person's own browser, only in the tabs of the group named "Agent". Loaded by hand, not in the stores. It asks before a button that sends, buys, pays or deletes, and refuses password, code and payment fields (a field that hides what it is can slip past). Run in an empty test Chrome on Linux, not yet in a browser somebody works in or in Firefox.
- **Assist**: one mode for meetings and for work, off until turned on. It shows what could be answered, what was just said in plain words, and code; it writes notes as text files. It hears the others on Linux only. Its panel is an ordinary window that a shared screen shows; never suggest hiding it. Not yet used in a real meeting.
- **Speech to text** runs on the machine: Parakeet (default, English only), Qwen3-ASR in two sizes and Fun-ASR (both know Indonesian). The recognizer built into Windows and macOS can be chosen and has not been run; on macOS it may work through Apple. Whisper and Cohere Transcribe are gone. The recording leaves the computer only with Gesit Cloud's quick decisions on, with a speech server the person chose, or through that recognizer of macOS.
- The text of a request, a picture of the screen, what Gesit remembers, the installed applications, the folder names in the home folder, any text file it reads and the text of a page in a shared tab go to the model the person chose. Say all of it.
- **Memory** is plain text files on the computer: facts about the person, about the computer and about each application. They can be read, changed and deleted. Gesit refuses what looks like a password, a key or a card number, by how it is written.
- MIT licence. The app has no price, waitlist, account or form, and everything that is free stays free.
- **Gesit Cloud** (gesit-cloud.azvya.dev) is an optional paid service for **quick decisions only**. It hears a recording of what was said, with a little context and a picture of the screen if the person allows that, and answers with one of four things: a command, something to write, something to think about, or not meant for Gesit. Writing and thinking are always done by the person's own AI, which also takes over when Gesit Cloud is slow or out of credits. The recording is not kept.
- **It is not on sale yet** (2026-12-17). Every place that shows a price says so, and the button leads to its website. Prices: Rp 49.000 and Rp 99.000 in Indonesian, $5 and $10 in English, each with about how many decisions it holds, in the words of its price page (`packs` in `src/site.ts`). One payment, no subscription, no renewal, credits do not expire. A purchase can be cancelled within 14 days and the price of unused credits comes back without a fee; a wrong charge or a purchase that did not work is refunded in full at any time. Minimum age 18. Not offered in the European Economic Area, the United Kingdom and Switzerland. Its own documents are the source; when they change, change this and the copy. It is not open source; never call it that. Not yet used with a real account, so never say how much sooner a command is done.
- "No account" is true of the app only. Every text that says it must say which of the two it means.
- A companion for the phone is planned. It is named once on the site, as coming later.
- Short words run at once only after the person agreed on them (live commands). Rewording rough speech is done by the AI model, and sending asks first.
- No numbers on speed, processor or memory on the site.

## Brand Commitments

- The name is written Gesit, the maker is Azvya Erstevan, contact hi@azvya.dev.
- The site must not look like azvya.dev, Dot Dev Studio or Saitobench, nor like Harbor or Tutoricode.
- Copy is written by agy (the Antigravity agent), never by the coding agent. AI makers are named in plain text where their apps are explained, in the legal pages, in the joke bar and in guides whose search names one or that say how to connect one. Their logos appear only in the joke bar under the hero, which has no text but its heading; the terms say nobody sponsors Gesit. Never a hint of endorsement.

## Evidence on Hand

- One real picture of the on-screen bar: `src/assets/img/bar.webp`.
- `assets/gesit.svg` in the Gesit repository, the app icon.
- Measured once, on one laptop (README, "What is verified"). The site does not use these as claims. The two pauses that define the head start, 250 ms and 700 ms, are defaults in the program and may be shown as such.
- There are no testimonials, users or stars. None may be invented.

## Product Principles

1. Say what has run and what has not.
2. Show the mechanism instead of praising it.
3. What leaves the machine is said next to what stays on it.
4. The home page is enough to decide; a guide answers one question.

## Accessibility & Inclusion

WCAG 2.2 AA. Complete without JavaScript. Nothing moves under `prefers-reduced-motion`.

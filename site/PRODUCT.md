# Product

<!-- impeccable:product-schema 1 -->

The owner delegated the interview: everything below comes from the brief and from the Gesit repository's README (read on 2026-12-16, Gesit Cloud added on 2026-12-17). Lines marked (assumed) were inferred, not confirmed.

## Platform

web

## Stack

Static HTML, CSS and JavaScript (GSAP) written by a small Bun script into `./build`, served by a Cloudflare Worker with static assets. The demo videos come from an R2 bucket through the same Worker.

## Users

- People with a Windows, Mac or Linux computer who want to ask it for things out loud. Indonesian first, English second. The owner does not want the site to speak to a Linux niche.
- People who searched for something specific (a Jarvis for PC, voice control for Windows, an alternative to another product) and land on a guide.
- People who heard the name from Azvya and want to know what it is, whether it works yet and what it needs. (assumed)

## Product Purpose

Gesit is an open-source desktop agent. It listens, turns the voice into text on the same machine, sees the screen and moves the pointer and keyboard, with an AI model the user chooses. _Gesit_ is Indonesian for nimble.

The site succeeds when a visitor can say what Gesit does, what it needs, how far along it is and how to reach its maker, after one page.

The home page sells four things, each as a pain and its way out: small chores take a dozen clicks (say it once), an AI with your mouse is scary (it asks first), assistants upload your voice and tie you to a subscription (speech to text on your machine, any model), an assistant that waits between steps is no company in a game (it sees the opponent's move and answers).

After them come two smaller ones side by side (short commands at once, rough words into a tidy text) and, after the AI apps, what it costs: the free app with your own AI next to Gesit Cloud.

## Positioning

Two uses, said side by side: an assistant for everyday jobs, and accessibility for people for whom a mouse and keyboard are slow, painful or out of reach. Both work with whichever AI the person chooses. Accessibility is a goal, not a tested claim: nobody who relies on assistive technology has tried Gesit and it does not read the screen aloud, so every text that offers it says so and tells people to keep their current tool as the main one.

Gesit starts on a request while the person is still finishing the sentence and holds every action until they have really stopped talking. It works with the model the person already has, hosted or local.

## Operating Context

A Linux desktop, a microphone, a tray icon, a small bar at the edge of the screen that shows what was heard, and a question with Deny and Allow before anything risky.

## Capabilities and Constraints

- The source is public at github.com/azvyae/gesit (MIT). Release v0.3.0 has Linux x86_64 packages (.deb, .rpm, .AppImage, Whisper built in), a Windows x64 installer (.exe, cross-built from Linux, no Whisper) and a macOS disk image (.dmg, Apple Silicon, Whisper built in). No zip or tar files are offered. The Windows and macOS packages are unsigned, and have only been installed and started on test machines by the release workflow.
- The download buttons point at `releases/latest/download/<fixed file name>`, so a new release needs the same file names.
- Early: run on one real desktop (Ubuntu 26.04, GNOME 50, Wayland). KDE has not been run, and nobody has worked with it on macOS or Windows. Meeting and coding modes have not been run live, so the page does not sell them.
- Speech to text runs on the machine with the default engine. The text of a request, a picture of the screen, Gesit's memory, the installed applications, the folder names in the home folder and any text file it reads go to the model the user chose. Say all of it.
- New in 0.2.0, covered by tests but not yet tried in a real game: Gesit waits for the screen to come to rest instead of for a fixed time, and takes a snapshot right away on a screen that never rests. It can watch one part of the screen and act when something there changes; the model decides what the change calls for. It can hold keys, press one for a set time and turn the camera with relative mouse movement. It uses the front application's own fastest means, such as chat commands in Minecraft where the world allows them.
- The speed of a game depends on the model: each look is one question to it, about a second or two with a quick one. Turn-based and slow-paced games fit, split-second games do not. A virtual game controller works on Linux (after `gesit setup --pad`) and Windows (with the ViGEmBus driver), not on a Mac. With several screens it works on one at a time and switches.
- Many online games and chess sites forbid automated play or help. Every page about games says to use it where it is allowed.
- A still screen sends no pictures. While nobody asks anything and a video plays, Gesit does not compare pictures. There is a limit on pictures per second. On Windows and macOS Gesit looks at the screen itself while something happens, where Linux hands over each change. No numbers on speed, processor or memory on the site.
- MIT licence. The app has no price, waitlist, account or form, and everything that is free stays free.
- **Gesit Cloud** (gesit-cloud.azvya.dev) is the optional paid side for people who do not want to set up an AI: sign in, buy credits once, use a hosted AI. One payment, no subscription, no renewal, no stored card, credits do not expire. A purchase can be cancelled within 14 days and the price of unused credits comes back without a fee; a wrong charge or a purchase that did not work is refunded in full at any time. Minimum age 18. Not offered in the European Economic Area, the United Kingdom and Switzerland (the free app works everywhere). The text of a request, the context the task needs and a screenshot when the task must see the screen go to its server, which does not store them. Its terms and refund policy on gesit-cloud.azvya.dev are the source; when they change, change this and the copy. Rp 49.000, Rp 99.000 and Rp 249.000 in Indonesian, $10 and $25 in English (`packs` in `src/site.ts`). It needs an account and is not open source; never call it that. Never say how many requests a pack gives, never write "per month", and never say which models it uses or what they cost. Not yet used from inside the app with a real account.
- "No account" is true of the app only. Every text that says it must say which of the two it means.
- Short words run at once only after the person agreed on them (live commands). Rewording rough speech is done by the AI model, and sending asks first.

## Brand Commitments

- The name is written Gesit, the maker is Azvya Erstevan, contact hi@azvya.dev.
- The site must not look like azvya.dev, Dot Dev Studio or Saitobench, nor like Harbor or Tutoricode.
- Copy is written by agy (the Antigravity agent), never by the coding agent. AI makers are named in plain text where their apps are explained, in the legal pages, in the joke bar and in guides whose search names one. Their logos appear only in the joke bar under the hero, which has no text but its heading; the terms say nobody sponsors Gesit. Never a hint of endorsement.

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

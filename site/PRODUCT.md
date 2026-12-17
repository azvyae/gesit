# Product

<!-- impeccable:product-schema 1 -->

The owner delegated the interview: everything below comes from the brief and from the Gesit repository's README (read on 2026-12-16). Lines marked (assumed) were inferred, not confirmed.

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

The home page sells three things, each as a pain and its way out: small chores take a dozen clicks (say it once), an AI with your mouse is scary (it asks first), assistants upload your voice and tie you to a subscription (speech to text on your machine, any model).

## Positioning

Two uses, said side by side: an assistant for everyday jobs, and accessibility for people for whom a mouse and keyboard are slow, painful or out of reach. Both work with whichever AI the person chooses. Accessibility is a goal, not a tested claim: nobody who relies on assistive technology has tried Gesit and it does not read the screen aloud, so every text that offers it says so and tells people to keep their current tool as the main one.

Gesit starts on a request while the person is still finishing the sentence and holds every action until they have really stopped talking. It works with the model the person already has, hosted or local.

## Operating Context

A Linux desktop, a microphone, a tray icon, a small bar at the edge of the screen that shows what was heard, and a question with Deny and Allow before anything risky.

## Capabilities and Constraints

- The source is public at github.com/azvyae/gesit (MIT). Release v0.1.2 has Linux x86_64 packages (.deb, .rpm, .AppImage, Whisper built in), a Windows x64 installer (.exe, cross-built from Linux, no Whisper) and a macOS disk image (.dmg, Apple Silicon, Whisper built in). No zip or tar files are offered. The Windows and macOS packages are unsigned, and have only been installed and started on test machines by the release workflow.
- The download buttons point at `releases/latest/download/<fixed file name>`, so a new release needs the same file names.
- Early: run on one real desktop (Ubuntu 26.04, GNOME 50, Wayland). KDE has not been run, and nobody has worked with it on macOS or Windows. Meeting and coding modes have not been run live, so the page does not sell them.
- Speech to text runs on the machine with the default engine. The text of a request, a picture of the screen, Gesit's memory, the installed applications, the folder names in the home folder and any text file it reads go to the model the user chose. Say all of it.
- MIT licence. No price, no waitlist, no account, no form.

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

# Product

<!-- impeccable:product-schema 1 -->

The owner delegated the interview: everything below comes from the brief and from the Gesit repository's README (read on 2026-12-16). Lines marked (assumed) were inferred, not confirmed.

## Platform

web

## Stack

Static HTML, CSS and a little JavaScript written by a small Bun script into `./build`, served by a Cloudflare Worker with static assets only (given by the brief).

## Users

- People who run Linux on their desktop (GNOME or KDE on Wayland), or Windows, and are comfortable trying an early download or building from source, and want to ask their computer for things out loud. Indonesian first, English second.
- People who heard the name from Azvya and want to know what it is, whether it works yet and what it needs. (assumed)

## Product Purpose

Gesit is an open-source desktop agent. It listens, turns the voice into text on the same machine, sees the screen and moves the pointer and keyboard, with an AI model the user chooses. _Gesit_ is Indonesian for nimble.

The site succeeds when a visitor can say what Gesit does, what it needs, how far along it is and how to reach its maker, after one page.

## Positioning

Gesit starts on a request while the person is still finishing the sentence and holds every action until they have really stopped talking. It works with the model the person already has, hosted or local.

## Operating Context

A Linux desktop, a microphone, a tray icon, a small bar at the edge of the screen that shows what was heard, and a question with Deny and Allow before anything risky.

## Capabilities and Constraints

- The source is public at github.com/azvyae/gesit (MIT). Release v0.1.1 has Linux x86_64 packages (.deb, .rpm, .AppImage, Whisper built in), a Windows x64 installer (.exe, cross-built from Linux, no Whisper) and a macOS disk image (.dmg, Apple Silicon, Whisper built in). No zip or tar files are offered. The Windows and macOS packages are unsigned, and have only been installed and started on test machines by the release workflow.
- The download buttons point at `releases/latest/download/<fixed file name>`, so a new release needs the same file names.
- Early: run on one real desktop (Ubuntu 26.04, GNOME 50, Wayland). KDE has not been run, and nobody has worked with it on macOS or Windows. Meeting and coding modes have not been run live, so the page does not sell them.
- Speech to text runs on the machine with the default engine. The text of a request, a picture of the screen, Gesit's memory, the installed applications, the folder names in the home folder and any text file it reads go to the model the user chose. Say all of it.
- MIT licence. No price, no waitlist, no account, no form.

## Brand Commitments

- The name is written Gesit, the maker is Azvya Erstevan, contact hi@azvya.dev.
- The site must not look like azvya.dev, Dot Dev Studio or Saitobench, nor like Harbor or Tutoricode.
- Copy is written by agy (the Antigravity agent), never by the coding agent. No model or vendor names on the page.

## Evidence on Hand

- One real picture of the on-screen bar: `src/assets/img/bar.webp`.
- `assets/gesit.svg` in the Gesit repository, the app icon.
- Measured once, on one laptop (README, "What is verified"). The site does not use these as claims. The two pauses that define the head start, 250 ms and 700 ms, are defaults in the program and may be shown as such.
- There are no testimonials, users, stars or comparisons. None may be invented.

## Product Principles

1. Say what has run and what has not.
2. Show the mechanism instead of praising it.
3. What leaves the machine is said next to what stays on it.
4. One page is enough.

## Accessibility & Inclusion

WCAG 2.2 AA. Complete without JavaScript. Nothing moves under `prefers-reduced-motion`.

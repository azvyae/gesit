# Product

<!-- impeccable:product-schema 1 -->

What the site may say about Gesit 1.0. The first version people can download is 1.0.1; no page names a version, the release notes do. The program's source is private, so these facts come from the owner and the people who build it (30 December 2026), from the program's own window and `gesit --help`, and from the licence service. What is not here is not said on the site.

## Platform

web

## Stack

Static HTML, CSS and JavaScript (GSAP) written by a small Bun script into `./build`, served by a Cloudflare Worker with static assets. The installers come from an R2 bucket through the same Worker.

## Users

- People with a Linux, Windows or Mac computer who want to say what they want done and have it done on the screen. The site is Indonesian first, English second. The owner does not want the site to speak to a Linux niche.
- People who already work in an AI app (Claude Code, Codex, OpenCode, Antigravity CLI, Amp or another that knows MCP) and want it to use the computer too.
- People for whom a mouse and keyboard are slow, painful or out of reach, and people who lose the thread in a meeting.
- People who searched for something specific (a Jarvis for PC, voice control for Windows, an alternative to another product) and land on a guide.

## Product Purpose

Gesit is a voice agent for the desktop: the user says or types what they want, Gesit sees the screen and works the computer with pointer and keyboard, through the AI the user already has. _Gesit_ is Indonesian for nimble.

The site succeeds when a visitor can say after one page what Gesit does, what it needs, what it costs, what it cannot do yet, and where to buy it.

## Price

- One payment, no subscription, five computers. **Rp49.000** through Mayar or **$4.99** through Ko-fi. The amounts differ on purpose, because Ko-fi has no easy way to pay from Indonesia. Do not convert one into the other.
- Mayar takes QRIS, bank transfer, e-wallets and mini markets, no card, and asks for name, email and mobile number. Ko-fi takes a card or PayPal.
- A coupon gives the same licence as a payment, for good. It is redeemed on `/coupon` or `/kupon` with an email, which a mailed six-digit code proves before anything is taken; the person then signs in to Gesit with that email. One coupon counts for each email, for good. A coupon has a limit. An email that already has Gesit does not use one up. The licence service keeps the email and which coupon it was; after a deletion a scrambled form of the email stays, with the coupon and the time. The code works for ten minutes and five tries, on the network it was asked from, and the mail is in English.
- The installers are free to download. Signing in inside Gesit with the email it was bought with unlocks it: a six-digit code comes by mail and works for ten minutes. Without it Gesit does not work.
- Purchases are final, no refunds, except where the law gives that right (owner, 30 December 2026).
- Never say how fast a payment is seen. Safe words: if no code arrives, wait a few minutes and ask for a new one.
- Nothing asks for a donation.

## Capabilities and Constraints

- **Closed source since 0.8.** The source of 0.7 and earlier stays public under MIT, as history. The new source never enters this repository.
- **Made on and for Linux**, x86_64 (.deb, .rpm, .AppImage). Installers for Windows x64 (.exe) and macOS 13 on Apple Silicon (.dmg) are built and tried less. Never say that they are verified. They carry no paid certificate, so both systems warn on the first opening.
- **Windows and Mac have no tray icon, no on-screen bar and no pointer of Gesit's own.** Gesit shows notifications and its window there.
- **What it was tested with**: Linux, through Claude Code, with Claude Haiku 5.5 at low effort and Claude Fable 5.2 at low effort with fast mode, December 2026. Other models can do better or worse. Not an endorsement by anybody.
- **Consent comes first.** On the first start, before signing in, Gesit shows five lines about what it does and what leaves the computer. Each has its own switch and none is on beforehand; nothing works before all are on. "Not now" is fine, and it can be taken back on the Safety page.
- **Speech** becomes text on the user's own computer. It hears 73 languages (owner, 30 December 2026); the number is in `speech_languages` of the copy, nowhere else. People tick the ones they speak on the Models page, and Gesit works out each time which of them it is. Most languages are a download of about 35 MB, fetched once from Hugging Face. Similar languages, such as Indonesian and Malay, are mixed up now and then, a sentence that mixes two is heard as one of them, and most languages were not tried by a native speaker: say so where limits are listed. Never name the recognizer or the project it comes from (owner). On Windows and Mac the system's own recognizer can be chosen; the Mac's sends a language it cannot do on the device to Apple.
- **Streaming**: opening an app or a website, and words the user agreed on, happen while the user is still speaking, in English and Indonesian only. Everything else, and everything in another language, goes to the AI. Some AI apps begin before the user has finished; until then they may only look at the screen and read files.
- **The AI** is the user's own: Claude Code, Codex, OpenCode, Antigravity CLI, or an API of their own, which includes a model on their own computer (Ollama, LM Studio, llama.cpp, vLLM or any OpenAI-compatible address, no key needed for a local one). It must read images. Gesit comes with no AI subscription.
- **From an AI app**: `gesit mcp` is the server, `gesit setup --mcp` shows the line per app and changes nothing.
- **Asking**: before it deletes, sends, buys or changes what is hard to undo. Allow or Deny, by click or by saying yes or no. A minute without an answer means no. It stops while the screen is locked and never types passwords.
- **Stop** ends what it is doing. A new spoken request waits its turn; a typed one replaces the running one.
- **Assist**: the conversation helper, off until turned on. It offers bubbles that go to the AI only on a click, and writes notes at the end. Hearing the others through the computer's sound works on Linux only. Its panel is an ordinary window that a shared screen shows; never suggest hiding it.
- **Memory** is one file on the computer, with a page that lists, removes and clears its rows. Gesit refuses what looks like a password, a key or a card number.
- It does not read the screen aloud and does not speak its answers.
- No numbers on speed, accuracy, processor or memory on the site.

## What leaves the computer

- To the user's AI: the text of a request, a picture of the screen, what Gesit remembers that fits, the memory notes of the AI app when Gesit reads them, installed applications, folder names in the home folder, text files a request needs. With Assist, the recent talk on a click.
- To the licence service (`api.gesit.azvya.dev`, on Cloudflare): the email, the payment's number and time, the code, a number and a short name of each computer such as "Linux laptop" (the number is a one-way hash of the computer's own ID; the ID never leaves the computer, the number does), and scrambled forms of the email and network address against guessing. It is **more than** an email, a code and a number, so never write "nothing else". Resend mails the code. For an address with no known purchase it asks Mayar whether that address paid, also when it bought nothing. After signing in, the licence is checked on the computer and nothing calls home.
- For updates, only when asked: this site for Gesit, the npm registry and Google for the AI apps.

## Positioning

**Say what you want done.** Your own AI thinks, Gesit does it on your screen, and it asks before anything risky.

Two uses, said side by side: an assistant for everyday jobs, and accessibility. Accessibility is a goal, not a tested claim: nobody who relies on assistive technology has tried Gesit, so every text that offers it says so and tells people to keep their current tool as the main one. Assist is a help and no treatment for anything.

Gesit is never promoted for games (owner, 2026-12-17); the demo film shows 2048 because the owner asked for it, and only the film's description says so. Gesit Cloud has ended and is never named.

## Brand Commitments

- The name is written Gesit, the maker is Azvya Erstevan, contact hi@azvya.dev.
- The look is the program's own Material look, the same family as PingPolls One and in Gesit's own green (owner, 30 December 2026). It must not take PingPolls' orange.
- Copy is written by agy (the Antigravity agent). AI makers are named in plain text where their apps are explained, in the note on what Gesit was tested with, in the legal pages, in the joke bar and in guides whose search names one. Never a hint of endorsement.

## Evidence on Hand

- Real pictures of the program in both looks, from Linux: its window, the bar while it hears and while it asks, Assist, Memory and the sign-in (`src/img/`).
- A film in each language, a real recording on Linux with parts sped up, a voice made with ElevenLabs and Claude Haiku as the AI (owner, 30 December 2026).
- There are no testimonials, users or stars. None may be invented.

## Product Principles

1. Say what it cannot do before somebody pays.
2. Show the mechanism instead of praising it.
3. What leaves the machine is said next to what stays on it.
4. The home page is enough to decide; a guide answers one question.

## Accessibility & Inclusion

WCAG 2.2 AA in both looks. Complete without JavaScript, both prices included. Nothing moves under `prefers-reduced-motion`.

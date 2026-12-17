# gesit-web · AGENTS.md

The public website of Gesit at gesit.azvya.dev: a home page per language, guide pages that exist in one language each, privacy, data processing and terms pages in both, and a demo video per language. No accounts, cookies, analytics or database; Gesit Cloud, the optional paid service for quick decisions, has a website and repository of its own. What is true about Gesit is in `PRODUCT.md`, the look in `DESIGN.md`. The program itself is the rest of this repository, one folder up.

## Commands

`bun install`, `bun run build`, `bun run lint`, `bun run format`, `bun test`, `bun run preview` (:4181), `bun run deploy`. Bun is the only runtime and package manager, except that Wrangler runs under Node (the scripts do this).

**Every push or merge to `main` goes live by itself**: Cloudflare Workers Builds (Worker `gesit-web`, root `/site`) runs `bun run build`, then `npx wrangler deploy`. Check it with the `Workers Builds: gesit-web` check on the commit. Other branches don't build. `bun run deploy` from a laptop is only for when Builds is down, and only from an up-to-date `main`: the next push replaces whatever it put live. Films are uploaded to R2 separately.

## Layout

| Path                                | Holds                                                                                                                                                                                      |
| ----------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `src/copy/{id,en}.json`             | Every word outside the guides, one slot per key, the same keys in both. Backticks mark a command                                                                                           |
| `src/guides/{id,en}.ts`             | The guide pages as data (`types.ts`). One page answers one search and exists in one language, so it has no alternate                                                                       |
| `src/site.ts`                       | Address, email, languages, the video file names, Gesit Cloud's addresses and packs, the guides the home page points to, and `moved`: old addresses and where they lead                     |
| `src/shell.ts`                      | What pages share: head, menu, footer, structured data                                                                                                                                      |
| `src/page.ts`, `src/guide.ts`       | The home and 404 pages; the guide page                                                                                                                                                     |
| `src/demos.ts`, `src/js/demos.js`   | The ten drawn animations: markup of the last frame, and the GSAP timelines that play it                                                                                                    |
| `src/apps.ts`                       | The AI apps Gesit can work through, how to connect one, and the joke bar                                                                                                                   |
| `src/legal.ts`, `src/legal-page.ts` | Privacy policy, data processing and terms as data, and their page                                                                                                                          |
| `src/icons.ts`                      | The logos of the systems, GitHub and Ko-fi as paths                                                                                                                                        |
| `src/islands/`, `src/lib/ui/`       | The one Svelte island: the download button at the top (shadcn-svelte's Collapsible). `scripts/svelte.ts` writes it into the page at build time and `src/js/downloads.js` brings it to life |
| `src/js/feedback.js`                | The feedback window: PingPolls' form (`feedbackForm` in `src/site.ts`), loaded only when its button is pressed                                                                             |
| `src/js/court.js`                   | The court's hops and its two buttons                                                                                                                                                       |
| `src/js/joke.js`                    | Moves the logos in the joke bar when they don't fit                                                                                                                                        |
| `src/worker.ts`                     | Serves `/media/*.mp4` from the R2 bucket `gesit-web`, with ranges. Everything else is a static file                                                                                        |
| `src/fonts/`, `src/img/`            | Files that get a content hash in their name. A new one is added to `hashed` in `scripts/build.ts`, before the stylesheet                                                                   |
| `src/public/`                       | Files with a fixed address: icons and share images                                                                                                                                         |
| `scripts/build.ts`                  | Writes `./build`: pages, script bundle, captions, sitemaps, `robots.txt`, `_headers`, `_redirects`                                                                                         |
| `scripts/og.ts`                     | Draws a share image for every page into `src/public/`. Run it when a heading or a page changes (needs Chrome and ffmpeg)                                                                   |
| `video/`                            | The Remotion films, their own package. `src/script.ts` has the words and timing, also used for captions                                                                                    |

## Video

`cd video && bun install && bun run render` writes `out/{id,en}.mp4` and `out/x.mp4`, a 4:3 film for X that is not on the site (local, under a memory limit, needs Chrome; a few minutes). `bun run render id 30,200` draws single frames, `bun run render levels` writes each film's voice and music as two WAV files, to measure them. Then upload under a **new** file name, because browsers keep the old one for a year, and change the name in `src/site.ts`:

`node node_modules/wrangler/bin/wrangler.js r2 object put gesit-web/gesit-demo-id-6.mp4 --file video/out/id.mp4 --content-type video/mp4 --remote`

The voice comes from AI Studio's speech generation: one speech block with one speaker for the whole text (a second block silently gets a second speaker, and the film is a monologue), cut by the times in `script.ts`. Its WAV files state a wrong byte rate, so cut with `atrim`, not `-ss`. The narrator must sound upbeat and quick: voice "Fola", and in the Style box "Super upbeat, bubbly young woman in a hit social media ad. Fast, snappy pace, big smile in the voice, playful and punchy, no pauses between sentences." **Never change her speed or pitch** (no `rubberband`, no `atempo`): earlier films were sped up by 8% and she sounded distorted. `./voice.sh en <recording.wav>` in `video/` turns a recording into `public/voice-en.mp3`: a light compressor, one fixed gain to about -16.5 LUFS, and a limiter for the rare peak above -2.5 dB. In English the name is typed as "Guessit", or she says it with a soft G. The music is "Accralate" by Kevin MacLeod (incompetech.com), CC BY 4.0: the credit in the film and in `vid_note` is required. `public/music.mp3` is the song from 4:07.84 on, 48 seconds. The web films never tell people to download or name the address, because they play on that page. The posters in `src/img/` are frames of the film.

The narrator (`src/host.tsx`) is drawn with three.js from numbers alone. `src/director.ts` says what she does in each scene, `src/voice.ts` turns the sounds in `src/sounds.json` into mouth shapes. After a new recording, update the times (`script.ts`, `quick.tsx`) and the spelled lines in `align.py` and run it, or her mouth no longer fits the words. `cues` in `script.ts` are the seconds of the words that something in the picture waits for.

Levels: the music sits about 20 dB under the voice while she speaks (never less than 14 dB over any second) and comes up by about 4 dB only in pauses longer than a third of a second (`src/mix.ts`, with the numbers where it is called). `render.mjs` then brings the whole film to about -15.5 LUFS with one fixed gain, true peak under -1 dB. Do not put `loudnorm` back: in one pass it follows the loudness and pumps.

In the X film (`src/quick.tsx`) every cut and every spoken line starts on a beat of "Mountain Time" by haxhigeaszy (129.16 a minute; the drums come in on beat 16, and the big cuts sit on bars of four), and its last card says "Visit this link for information". The song comes from the YouTube Audio Library: no credit needed, but the file may not be handed out on its own, so `video/public/music-x.mp3` is in `.gitignore` and must never be committed. To render on another machine, download it there and save its first 45 seconds, 3 dB softer, under that name (`ffmpeg -t 45 -i song.mp3 -af volume=-3dB -b:a 192k video/public/music-x.mp3`). The films keep to blue and amber, so they stand out from the green page.

## Rules

- **Copy is written by agy** (the Antigravity agent) from the facts, not by the coding agent. The prompt gives the platform, the facts, the slots and "pakai bahasa yang biasa gw pakai ke lu", nothing about tone or length. Edit its text only for truth and for these rules: no em or en dashes, no colon reveals, no "bukan X, tapi Y", no stacks of short disconnected lines, never open with a persona, no invented facts. Name an AI maker only in the `apps_`, `faq_` and legal texts and the joke bar, in plain text, or in a guide whose search names it or that says how to connect it; say what is true about it and give the source. A company's logo appears only in the joke bar, which is a heading and eight logos with no text under it; the terms say nobody sponsors Gesit. Nothing may read as an endorsement. When agy has no quota the same rules bind whoever writes.
- **Facts come from Gesit's README.** When Gesit changes (a desktop tried, the source published), update `PRODUCT.md` and the copy together. The download file names in `src/page.ts` must match the ones `../packaging/*.sh` writes (a test compares them).
- The systems are Windows, Mac and Linux. Never write the name of a desktop environment or display system on the site (a test checks); detailed requirements live in the README.
- What is asked of a visitor is a coffee on Ko-fi (`kofi` in `src/site.ts`) and, only in the pricing section, a look at Gesit Cloud. Prices and the number of decisions there must match its own price page, and as long as it is not on sale every place with a price says so. The code on GitHub is always one click away.
- What the privacy and data pages say must stay true of the program and of this site. Change them in the same commit as the behaviour, with `legalDate`.
- "Free", "open source" and "no account" are said of the app, never of Gesit Cloud. Gesit Cloud makes quick decisions and nothing else: never write that it thinks, writes or does a request. Any number in a drawing is labelled an example. Credits are "kredit tersisa" and "beli kredit", "credits left" and "buy credits"; never saldo, balance, wallet, dompet, top up, isi saldo, deposit or token.
- No waitlist, testimonials or benchmarks. Comparisons only in guides, with sources and with what the other one does better.
- Nothing promotes games: no wording, animation, picture or guide (a test checks). "Macro" is fine.
- A guide that goes away gets a line in `moved`, so its address keeps working.
- One guide per intent. Searches that want the same answer share a page; do not copy a page to catch another wording.
- Every animation is labelled as an illustration, can be paused, and its markup is the last frame.
- The Content-Security-Policy allows same-origin files, plus PingPolls' script and frame for the feedback form: no inline script, style or style attribute, nothing from a CDN. JSON-LD is data and is allowed.
- Fonts are subset to basic Latin and a few signs. A new character needs a new subset (`fonttools subset`, the list is in `DESIGN.md`).
- Nothing moves under `prefers-reduced-motion`, and everything reads without JavaScript.
- Biome: 4 spaces, double quotes. No suppression comments.
- Tests check behaviour, never looks.
- Instruction files are `AGENTS.md` only; never create a `CLAUDE.md`.
- Commit and push only when asked. A push to `main` is a deploy.

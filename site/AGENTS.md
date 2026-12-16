# gesit-web · AGENTS.md

The public website of Gesit at gesit.azvya.dev: a home page per language, guide pages that exist in one language each, and a demo video per language. No accounts, forms, cookies, analytics or database. What is true about Gesit is in `PRODUCT.md`, the look in `DESIGN.md`. The program itself lives in its own repository.

## Commands

`bun install`, `bun run build`, `bun run lint`, `bun run format`, `bun test`, `bun run preview` (:4181), `bun run deploy`. Bun is the only runtime and package manager, except that Wrangler runs under Node (the scripts do this).

## Layout

| Path                              | Holds                                                                                                                    |
| --------------------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| `src/copy/{id,en}.json`           | Every word outside the guides, one slot per key, the same keys in both. Backticks mark a command                         |
| `src/guides/{id,en}.ts`           | The guide pages as data (`types.ts`). One page answers one search and exists in one language, so it has no alternate     |
| `src/site.ts`                     | Address, email, languages, the video file names                                                                          |
| `src/shell.ts`                    | What pages share: head, menu, footer, structured data                                                                    |
| `src/page.ts`, `src/guide.ts`     | The home and 404 pages; the guide page                                                                                   |
| `src/demos.ts`, `src/js/demos.js` | The four drawn animations: markup of the last frame, and the GSAP timelines that play it                                 |
| `src/js/court.js`                 | The court's hops and its two buttons                                                                                     |
| `src/worker.ts`                   | Serves `/media/*.mp4` from the R2 bucket `gesit-web`, with ranges. Everything else is a static file                      |
| `src/fonts/`, `src/img/`          | Files that get a content hash in their name. A new one is added to `hashed` in `scripts/build.ts`, before the stylesheet |
| `src/public/`                     | Files with a fixed address: icons and share images                                                                       |
| `scripts/build.ts`                | Writes `./build`: pages, script bundle, captions, sitemaps, `robots.txt`, `_headers`                                     |
| `scripts/og.ts`                   | Draws the share images as pages to screenshot; run it again when `hero_h1` changes                                       |
| `video/`                          | The Remotion film, its own package. `src/script.ts` has the words and timing, also used for captions                     |

## Video

`cd video && bun install && bun run render` writes `out/{id,en}.mp4` (local, under a memory limit, needs Chrome; a few minutes). `bun run render id 30,200` draws single frames. Then upload under a **new** file name, because browsers keep the old one for a year, and change the name in `src/site.ts`:

`node node_modules/wrangler/bin/wrangler.js r2 object put gesit-web/gesit-demo-id-3.mp4 --file video/out/id.mp4 --content-type video/mp4 --remote`

The voice comes from AI Studio's speech generation: one speech block with one speaker for the whole text (a second block silently gets a second speaker, and the film is a monologue), cut by the times in `script.ts`. Its WAV files state a wrong byte rate, so cut with `atrim`, not `-ss`. The music is "Wallpaper" by Kevin MacLeod (incompetech.com), CC BY 4.0: the credit in the film and in `vid_note` is required. The posters in `src/img/` are frames of the film.

## Rules

- **Copy is written by agy** (the Antigravity agent) from the facts, not by the coding agent. The prompt gives the platform, the facts, the slots and "pakai bahasa yang biasa gw pakai ke lu", nothing about tone or length. Edit its text only for truth and for these rules: no em or en dashes, no colon reveals, no "bukan X, tapi Y", no stacks of short disconnected lines, never open with a persona, no invented facts. Never name an AI model or vendor, except in a guide whose search names one; say what is true about it and give the source. When agy has no quota the same rules bind whoever writes.
- **Facts come from Gesit's README.** When Gesit changes (a desktop tried, the source published), update `PRODUCT.md` and the copy together. The GitHub address and the install commands appear only in the `dl_` slots, and the download file names in `src/page.ts` must match the ones `../packaging/*.sh` writes (a test compares them).
- The systems are Windows, Mac and Linux. Never write the name of a desktop environment or display system on the site (a test checks); detailed requirements live in the README.
- No waitlist, testimonials or benchmarks. Comparisons only in guides, with sources and with what the other one does better.
- One guide per intent. Searches that want the same answer share a page; do not copy a page to catch another wording.
- Every animation is labelled as an illustration, can be paused, and its markup is the last frame.
- The Content-Security-Policy allows same-origin files only: no inline script, style or style attribute, nothing from a CDN. JSON-LD is data and is allowed.
- Fonts are subset to basic Latin and a few signs. A new character needs a new subset (`fonttools subset`, the list is in `DESIGN.md`).
- Nothing moves under `prefers-reduced-motion`, and everything reads without JavaScript.
- Biome: 4 spaces, double quotes. No suppression comments.
- Tests check behaviour, never looks.
- Instruction files are `AGENTS.md` only; never create a `CLAUDE.md`.
- Commit, push and deploy only when asked.

# gesit-web · AGENTS.md

The public website of Gesit at gesit.azvya.dev: one page per language, static files, no accounts, forms, cookies, analytics or database. What is true about Gesit is in `PRODUCT.md`, the look in `DESIGN.md`. The program itself lives in its own repository.

## Commands

`bun install`, `bun run build`, `bun run lint`, `bun run format`, `bun test`, `bun run preview` (:4181), `bun run deploy`. Bun is the only runtime and package manager, except that Wrangler runs under Node (the scripts do this).

## Layout

| Path                     | Holds                                                                                                                    |
| ------------------------ | ------------------------------------------------------------------------------------------------------------------------ |
| `src/copy/{id,en}.json`  | Every word on the page, one slot per key, the same keys in both. Backticks mark a command                                |
| `src/site.ts`            | Address, email, languages                                                                                                |
| `src/page.ts`            | The home page and the 404 page as template strings                                                                       |
| `src/styles/site.css`    | The whole look                                                                                                           |
| `src/js/court.js`        | The court's hops and its two buttons. The page is complete without it                                                    |
| `src/fonts/`, `src/img/` | Files that get a content hash in their name. A new one is added to `hashed` in `scripts/build.ts`, before the stylesheet |
| `src/public/`            | Files with a fixed address: icons and share images                                                                       |
| `scripts/build.ts`       | Writes `./build`: pages, sitemaps, `robots.txt`, `_headers`                                                              |
| `scripts/og.ts`          | Draws the share images as pages to screenshot; run it again when `hero_h1` changes                                       |

## Rules

- **Copy is written by agy** (the Antigravity agent) from the facts, not by the coding agent. The prompt gives the platform, the facts, the slots and "pakai bahasa yang biasa gw pakai ke lu", nothing about tone or length. Edit its text only for truth and for these rules: no em or en dashes, no colon reveals, no "bukan X, tapi Y", no stacks of short disconnected lines, never open with a persona, never name an AI model or vendor, no invented facts.
- **Facts come from Gesit's README.** When Gesit changes (a desktop tried, the source published), update `PRODUCT.md` and the copy together. The GitHub address and the install commands appear only in the `dl_` slots, and the download file names (`gesit-windows-x64.zip`, `gesit-linux-x64.tar.gz`) must match the names the release workflow publishes.
- No pricing, waitlist, testimonials, benchmarks or comparisons.
- The Content-Security-Policy allows same-origin files only: no inline script, style or style attribute, nothing from a CDN.
- Fonts are subset to basic Latin and a few signs. A new character needs a new subset (`fonttools subset`, the list is in `DESIGN.md`).
- Nothing moves under `prefers-reduced-motion`, and everything reads without JavaScript.
- Biome: 4 spaces, double quotes. No suppression comments.
- Tests check behaviour, never looks.
- Instruction files are `AGENTS.md` only; never create a `CLAUDE.md`.
- Commit, push and deploy only when asked.

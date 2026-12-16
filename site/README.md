# Gesit website

The website of Gesit, an open-source desktop agent for Linux that listens, sees the screen and moves the pointer and keyboard. Served at <https://gesit.azvya.dev> (Indonesian) and <https://gesit.azvya.dev/en/> (English) by a Cloudflare Worker with static assets only.

```sh
bun install
bun run build      # writes ./build in a few milliseconds
bun run lint       # biome check; bun run format fixes
bun test
bun run preview    # build, then wrangler dev on :4181 (needs Node)
bun run deploy     # build, then wrangler deploy (needs Node)
```

Text is in `src/copy/`, the page in `src/page.ts`, the look in `src/styles/site.css`. Read [AGENTS.md](AGENTS.md) before changing anything, [PRODUCT.md](PRODUCT.md) for what is true about Gesit and [DESIGN.md](DESIGN.md) for how it looks.

The fonts are Anybody and Atkinson Hyperlegible Next, both under the SIL Open Font License; the licences are next to them in `src/fonts/`.

# gesit-web

The website of Gesit, a voice agent for the desktop that sees the screen and works the pointer and keyboard. Served at <https://gesit.azvya.dev> (Indonesian) and <https://gesit.azvya.dev/en/> (English).

Gesit itself is sold and closed source since version 0.8. The rest of this repository is the source of 0.7 and earlier, under the MIT license.

```sh
bun install
bun run preview   # builds, then serves on http://localhost:4181
bun test
bun run lint
```

A static site built by `scripts/build.ts` and served by a Cloudflare Worker, which also hands out the installers. How it is put together is in [AGENTS.md](AGENTS.md), what is true about Gesit in [PRODUCT.md](PRODUCT.md), and the look in [DESIGN.md](DESIGN.md).

The font is Google Sans, under the SIL Open Font License; the licence is next to it in `src/fonts/`.

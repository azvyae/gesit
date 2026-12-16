/**
 * Draws every page's share image and the touch icon into src/public: `bun scripts/og.ts`.
 * It needs Google Chrome and ffmpeg on this machine, so it is run by hand when a heading changes.
 */
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { $ } from "bun";
import { guides } from "../src/guides";
import { legal, legalKeys } from "../src/legal";
import { pointer } from "../src/shell";
import { copy, type Locale, locales, ogImage } from "../src/site";

const src = join(import.meta.dir, "../src");
const url = (path: string) => Bun.pathToFileURL(join(src, path)).href;
const work = await mkdtemp(join(tmpdir(), "gesit-og-"));

// A palette keeps the pictures small without a visible change.
const palette =
    "split[a][b];[a]palettegen=max_colors=64[p];[b][p]paletteuse=dither=none";

const square = (n: number, x: number, y: number, kind = "") =>
    `<b class="${kind}" style="left:${x}px;top:${y}px">${n}</b>`;

const card = (locale: Locale, heading: string) => `<!doctype html>
<html lang="${locale}"><meta charset="utf-8"><style>
@font-face{font-family:Anybody;font-weight:500 900;font-stretch:100% 150%;src:url("${url("fonts/anybody.woff2")}")}
*{box-sizing:border-box;margin:0}
body{background:url("${url("img/grain.webp")}") #0a6b4c;color:#f3fff9;font-family:Anybody;height:630px;overflow:hidden;position:relative;width:1200px}
h1{font-size:${heading.length > 48 ? 54 : 64}px;font-stretch:112%;font-weight:850;left:60px;letter-spacing:-.025em;line-height:1.04;position:absolute;right:60px;text-wrap:balance;top:56px}
p{font-size:42px;font-stretch:118%;font-weight:850;left:60px;position:absolute;bottom:52px}
b{border:6px solid #f3fff9;border-radius:5px;font-size:64px;font-stretch:130%;font-weight:900;height:160px;line-height:1;padding:20px;position:absolute;width:190px}
.held{background:#ffb938;color:#06261b}
.end{border-radius:5px 157px 157px 5px;height:314px;padding-top:120px}
svg{fill:#f3fff9;height:123px;left:692px;position:absolute;stroke:#06261b;stroke-linejoin:round;stroke-width:4;top:322px;width:84px}
</style><h1>${heading}</h1><p>Gesit</p>
${square(1, 214, 343)}${square(2, 398, 266)}${square(3, 398, 420)}${square(4, 582, 343, "held")}${square(5, 766, 266)}${square(6, 766, 420)}${square(7, 950, 266, "end")}
${pointer}`;

const shoot = async (html: string, to: string, size: string) => {
    const page = join(work, "page.html");
    const shot = join(work, "shot.png");
    await Bun.write(page, html);
    await $`google-chrome --headless --hide-scrollbars --force-device-scale-factor=1 --user-data-dir=${join(work, "chrome")} --window-size=${size} --virtual-time-budget=2000 --screenshot=${shot} ${Bun.pathToFileURL(page).href}`.quiet();
    await mkdir(dirname(to), { recursive: true });
    await $`ffmpeg -v error -y -i ${shot} -vf ${palette} ${to}`;
};

for (const locale of locales) {
    const cards: [string | undefined, string][] = [
        [undefined, copy[locale].hero_h1],
        ...guides[locale].map(({ h1, slug }): [string, string] => [slug, h1]),
        ...legalKeys.map((key): [string, string] => {
            const { h1, slug } = legal[locale][key];
            return [slug, h1];
        }),
    ];
    for (const [slug, heading] of cards) {
        const to = join(src, "public", ogImage(locale, slug));
        await shoot(card(locale, heading), to, "1200,630");
        console.log(to);
    }
}
const icon = await Bun.file(join(src, "public/favicon.svg")).text();
await shoot(
    `<!doctype html><style>*{margin:0}svg{display:block;height:180px;width:180px}</style>${icon.replace('rx="18"', "")}`,
    join(src, "public/apple-touch-icon.png"),
    "180,180",
);
await rm(work, { force: true, recursive: true });

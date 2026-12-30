/**
 * Draws every page's share image and the touch icon into src/public: `bun scripts/og.ts`, or `bun scripts/og.ts buy beli`
 * for some of them. It needs Google Chrome and ffmpeg on this machine, so it is run by hand when a heading changes.
 */
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { $ } from "bun";
import { guides } from "../src/guides";
import { legal, legalKeys } from "../src/legal";
import { flower } from "../src/shapes";
import {
    buyPath,
    copy,
    couponPath,
    currencyOf,
    type Locale,
    locales,
    ogImage,
} from "../src/site";

const src = join(import.meta.dir, "../src");
const url = (path: string) => Bun.pathToFileURL(join(src, path)).href;
const work = await mkdtemp(join(tmpdir(), "gesit-og-"));

// A palette keeps the pictures small without a visible change.
const palette =
    "split[a][b];[a]palettegen=max_colors=96[p];[b][p]paletteuse=dither=none";

/** The heading over the program itself: its window on the home page, the bar that listens on the others. */
const card = (locale: Locale, heading: string, picture: string) =>
    `<!doctype html>
<html lang="${locale}"><meta charset="utf-8"><style>
@font-face{font-family:"Google Sans";font-weight:400 700;src:url("${url("fonts/google-sans.woff2")}")}
*{box-sizing:border-box;margin:0}
body{background:#35c78a;color:#111020;font-family:"Google Sans";height:630px;overflow:hidden;position:relative;width:1200px}
.flower{fill:#52d39d;height:980px;left:560px;position:absolute;top:-250px;width:980px}
h1{font-size:${heading.length > 52 ? 68 : heading.length > 34 ? 78 : 96}px;font-weight:700;left:64px;letter-spacing:-.045em;line-height:.98;position:absolute;right:64px;text-wrap:balance;top:62px}
p{bottom:56px;font-size:40px;font-weight:700;left:64px;letter-spacing:-.03em;position:absolute}
.app{border-radius:28px;bottom:-96px;box-shadow:0 30px 70px -20px #00381f66;left:300px;position:absolute;width:836px}
.bar{border-radius:60px;bottom:48px;box-shadow:0 14px 34px -14px #00381f66;position:absolute;right:60px;width:640px}
</style>${flower("behind")}<h1>${heading}</h1><p>Gesit</p>
<img class="${picture}" src="${url(`img/${picture === "app" ? "app" : "bar-hears"}-light.webp`)}">`;

const shoot = async (html: string, to: string, size: string) => {
    const page = join(work, "page.html");
    const shot = join(work, "shot.png");
    await Bun.write(page, html);
    await $`google-chrome --headless --hide-scrollbars --allow-file-access-from-files --force-device-scale-factor=1 --user-data-dir=${join(work, "chrome")} --window-size=${size} --virtual-time-budget=2000 --screenshot=${shot} ${Bun.pathToFileURL(page).href}`.quiet();
    await mkdir(dirname(to), { recursive: true });
    await $`ffmpeg -v error -y -i ${shot} -vf ${palette} ${to}`;
};

const only = process.argv.slice(2);
for (const locale of locales) {
    const cards: [string | undefined, string][] = [
        [undefined, copy[locale].hero_h1],
        [buyPath[locale][currencyOf[locale]].slice(1), copy[locale].buy_h1],
        [couponPath[locale].slice(1), copy[locale].coupon_h1],
        ...guides[locale].map(({ h1, slug }): [string, string] => [slug, h1]),
        ...legalKeys.map((key): [string, string] => {
            const { h1, slug } = legal[locale][key];
            return [slug, h1];
        }),
    ];
    for (const [slug, heading] of cards) {
        if (only.length && !only.includes(slug ?? "home")) continue;
        const to = join(src, "public", ogImage(locale, slug));
        await shoot(
            card(locale, heading, slug ? "bar" : "app"),
            to,
            "1200,630",
        );
        console.log(to);
    }
}
if (!only.length) {
    const icon = await Bun.file(join(src, "public/favicon.svg")).text();
    await shoot(
        `<!doctype html><style>*{margin:0}svg{display:block;height:180px;width:180px}</style>${icon.replace('rx="18"', "")}`,
        join(src, "public/apple-touch-icon.png"),
        "180,180",
    );
}
await rm(work, { force: true, recursive: true });

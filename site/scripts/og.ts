/**
 * Draws the share images as pages: `bun scripts/og.ts <folder>` writes og-id.html, og-en.html and icon.html there.
 * Open each at 1200 x 630 (icon: 180 x 180) in a browser and save the picture over src/public/og.png,
 * src/public/en/og.png and src/public/apple-touch-icon.png.
 */
import { join } from "node:path";
import { copy, locales } from "../src/site";

const out = process.argv[2];
if (!out) throw new Error("Say which folder to write to.");
const src = join(import.meta.dir, "../src");
const url = (path: string) => Bun.pathToFileURL(join(src, path)).href;
const icon = await Bun.file(join(src, "public/favicon.svg")).text();

const line = "6px solid #f3fff9";
const square = (n: number, x: number, y: number, fill = "", round = "5px") =>
    `<b style="left:${x}px;top:${y}px;${n === 7 ? "height:314px;width:190px;" : ""}border-radius:${round};${fill}">${n}</b>`;

for (const locale of locales) {
    await Bun.write(
        join(out, `og-${locale}.html`),
        `<!doctype html><html lang="${locale}"><meta charset="utf-8"><style>
@font-face{font-family:Anybody;font-weight:500 900;font-stretch:100% 150%;src:url("${url("fonts/anybody.woff2")}")}
*{box-sizing:border-box;margin:0}
body{background:url("${url("img/grain.webp")}") #0a6b4c;color:#f3fff9;font-family:Anybody;height:630px;overflow:hidden;position:relative;width:1200px}
h1{font-size:58px;font-stretch:112%;font-weight:850;left:60px;letter-spacing:-.025em;line-height:1.04;position:absolute;right:60px;text-wrap:balance;top:56px}
p{font-size:42px;font-stretch:118%;font-weight:850;left:60px;position:absolute;bottom:52px}
b{border:${line};font-size:64px;font-stretch:130%;font-weight:900;height:160px;line-height:1;padding:20px;position:absolute;width:190px}
svg{left:692px;position:absolute;top:322px;width:84px}
</style><h1>${copy[locale].hero_h1}</h1><p>Gesit</p>
${square(1, 214, 343)}${square(2, 398, 266)}${square(3, 398, 420)}${square(4, 582, 343, "background:#ffb938;color:#06261b;")}${square(5, 766, 266)}${square(6, 766, 420)}${square(7, 950, 266, "padding-top:120px;", "5px 157px 157px 5px")}
<svg viewBox="0 0 48 70"><path d="M4 4v56l14.4-13.6L28.8 69l10.4-4.8L28.8 42.4H49z" fill="#f3fff9" stroke="#06261b" stroke-width="4" stroke-linejoin="round" transform="scale(.94)"/></svg>`,
    );
}
await Bun.write(
    join(out, "icon.html"),
    `<!doctype html><style>*{margin:0}svg{display:block;height:180px;width:180px}</style>${icon.replace('rx="18"', "")}`,
);

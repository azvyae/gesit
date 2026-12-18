/** Writes the whole site into ./build: `bun run build`. */
import { cp, mkdir, rm, writeFile } from "node:fs/promises";
import { basename, dirname, extname, join } from "node:path";
import { renderGuide } from "../src/guide";
import { guides } from "../src/guides";
import { legalKeys, legalPath } from "../src/legal";
import { renderLegal } from "../src/legal-page";
import { type HeroDownloads, renderHome, renderNotFound } from "../src/page";
import type { Assets } from "../src/shell";
import {
    guidePath,
    home,
    type Locale,
    locales,
    moved,
    origin,
    productHuntBadge,
} from "../src/site";
import { scenes } from "../video/src/script";
import { svelte, writer } from "./svelte";

const root = join(import.meta.dir, "..");
const src = join(root, "src");

/** Sources that get a content hash in their name, in the order they refer to each other. */
const hashed = [
    "fonts/anybody.woff2",
    "fonts/atkinson-next.woff2",
    "img/bar.webp",
    "img/grain.webp",
    "img/poster-en.webp",
    "img/poster-id.webp",
    "img/wear.webp",
    "styles/site.css",
    "js/main.js",
];

const sitemap = (locale: Locale) => `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">
<url>
<loc>${origin}${home[locale]}</loc>
${locales.map((l) => `<xhtml:link rel="alternate" hreflang="${l}" href="${origin}${home[l]}"/>`).join("\n")}
<xhtml:link rel="alternate" hreflang="x-default" href="${origin}${home.id}"/>
</url>
${legalKeys.map((key) => `<url>\n<loc>${origin}${legalPath(locale, key)}</loc>\n${locales.map((l) => `<xhtml:link rel="alternate" hreflang="${l}" href="${origin}${legalPath(l, key)}"/>`).join("\n")}\n</url>`).join("\n")}
${guides[locale].map(({ slug }) => `<url>\n<loc>${origin}${guidePath(locale, slug)}</loc>\n</url>`).join("\n")}
</urlset>
`;

/** Captions come from the film's own script, split where a sentence or clause ends. */
const captions = (locale: Locale) => {
    const stamp = (at: number) =>
        new Date(Math.round(at * 1000)).toISOString().slice(11, 23);
    const cues = scenes(locale).flatMap(({ from, text, to, voice }) => {
        const parts = text.match(/.{1,45}[,.](?=\s|$)|.{1,95}(?=\s|$)/g) ?? [];
        let at = voice;
        return parts.map((part) => {
            const start = at;
            at += ((to - from) * part.length) / parts.join("").length;
            return `${stamp(start)} --> ${stamp(at)}\n${part.trim()}`;
        });
    });
    return `WEBVTT\n\n${cues.join("\n\n")}\n`;
};

const robots = `User-agent: *
Content-Signal: search=yes, ai-input=yes, ai-train=yes
Allow: /

Sitemap: ${origin}/sitemap.xml
Sitemap: ${origin}/en/sitemap.xml
`;

/** Cloudflare answers these before it looks for a file. */
const redirects = `${Object.entries(moved)
    .map(([from, to]) => `${from} ${to} 301`)
    .join("\n")}\n`;

const headers = `/*
  Strict-Transport-Security: max-age=31536000; includeSubDomains
  X-Content-Type-Options: nosniff
  X-Frame-Options: DENY
  Content-Security-Policy: default-src 'none'; script-src 'self' https://pingpolls.com; frame-src https://pingpolls.com; style-src 'self'; font-src 'self'; img-src 'self'; media-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'
  Referrer-Policy: strict-origin-when-cross-origin
  Permissions-Policy: camera=(), geolocation=(), microphone=(self "https://pingpolls.com"), payment=()

/assets/*
  Cache-Control: public, max-age=31536000, immutable
`;

export const build = async (out = join(root, "build")) => {
    await rm(out, { force: true, recursive: true });
    await mkdir(join(out, "assets"), { recursive: true });

    const assets: Assets = {};
    for (const path of hashed) {
        const file = Bun.file(join(src, path));
        let content: string | Uint8Array = await file.bytes();
        if (path.endsWith(".css")) {
            content = (await file.text()).replace(
                /url\("\.\.\/([^"]+)"\)/g,
                (_, ref: string) => {
                    if (!assets[ref]) throw new Error(`${path}: ${ref}`);
                    return `url("${assets[ref]}")`;
                },
            );
        }
        if (path.endsWith(".js")) {
            const bundle = await Bun.build({
                conditions: ["svelte", "browser"],
                define: { "process.env.NODE_ENV": '"production"' },
                entrypoints: [join(src, path)],
                minify: true,
                plugins: [svelte("client")],
                target: "browser",
            });
            content = (await bundle.outputs[0]?.text()) ?? "";
        }
        const hash = new Bun.CryptoHasher("sha256")
            .update(content)
            .digest("hex")
            .slice(0, 8);
        const extension = extname(path);
        const name = `${basename(path, extension)}.${hash}${extension}`;
        assets[path] = `/assets/${name}`;
        await Bun.write(join(out, "assets", name), content);
    }

    // Files with a fixed address: icons and the share images.
    await cp(join(src, "public"), out, { recursive: true });
    // The Product Hunt badge shows the votes. It is served from here, so a
    // visitor's browser asks Product Hunt nothing; each build takes a new copy
    // and keeps the one in `src/public` when Product Hunt does not answer.
    try {
        const answer = await fetch(productHuntBadge, {
            signal: AbortSignal.timeout(5000),
        });
        const badge = await answer.text();
        if (
            answer.ok &&
            badge.startsWith("<svg") &&
            !/<script|href=/i.test(badge)
        )
            await writeFile(join(out, "producthunt.svg"), badge);
    } catch {
        // the copy that was just laid out stays
    }

    const writeDownloads = await writer<HeroDownloads>("Downloads");
    const pages: Record<string, string> = {
        _headers: headers,
        _redirects: redirects,
        "robots.txt": robots,
    };
    for (const locale of locales) {
        const folder = home[locale].slice(1);
        pages[`${folder}index.html`] = renderHome(
            locale,
            assets,
            writeDownloads,
        );
        pages[`${folder}404.html`] = renderNotFound(locale, assets);
        pages[`captions-${locale}.vtt`] = captions(locale);
        for (const key of legalKeys)
            pages[`${legalPath(locale, key).slice(1)}.html`] = renderLegal(
                locale,
                key,
                assets,
            );
        for (const guide of guides[locale]) {
            pages[`${guidePath(locale, guide.slug).slice(1)}.html`] =
                renderGuide(locale, guide, assets);
        }
        pages[`${folder}sitemap.xml`] = sitemap(locale);
    }
    for (const [path, content] of Object.entries(pages)) {
        await mkdir(dirname(join(out, path)), { recursive: true });
        await Bun.write(join(out, path), content);
    }
};

if (import.meta.main) {
    const start = performance.now();
    await build();
    console.log(`Built in ${Math.round(performance.now() - start)} ms`);
}

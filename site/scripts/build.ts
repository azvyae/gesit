/** Writes the whole site into ./build: `bun run build`. */
import { cp, mkdir, rm, writeFile } from "node:fs/promises";
import { basename, dirname, extname, join } from "node:path";
import { currencies, renderBuy } from "../src/buy";
import { renderClosed } from "../src/closed";
import { renderCoupon } from "../src/coupon";
import { renderGuide } from "../src/guide";
import { guides } from "../src/guides";
import { legalKeys, legalPath } from "../src/legal";
import { renderLegal } from "../src/legal-page";
import { type HeroDownloads, renderHome, renderNotFound } from "../src/page";
import type { Assets } from "../src/shell";
import {
    buyPath,
    couponPath,
    currencyOf,
    guidePath,
    home,
    isBadge,
    type Locale,
    locales,
    moved,
    origin,
    productHuntBadge,
    selling,
    service,
} from "../src/site";
import { svelte, writer } from "./svelte";

const root = join(import.meta.dir, "..");
const src = join(root, "src");

/** Sources that get a content hash in their name, in the order they refer to each other. */
const hashed = [
    "fonts/google-sans.woff2",
    ...["app", "assist", "bar-asks", "bar-hears", "memory", "signin"].flatMap(
        (name) => [`img/${name}-dark.webp`, `img/${name}-light.webp`],
    ),
    ...locales.flatMap((locale) => [
        `film/film-${locale}.vtt`,
        `img/film-${locale}.webp`,
    ]),
    "styles/site.css",
    "js/theme.js",
    "js/main.js",
];

const sitemap = (locale: Locale) => `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">
<url>
<loc>${origin}${home[locale]}</loc>
${locales.map((l) => `<xhtml:link rel="alternate" hreflang="${l}" href="${origin}${home[l]}"/>`).join("\n")}
<xhtml:link rel="alternate" hreflang="x-default" href="${origin}${home.id}"/>
</url>
${
    selling
        ? `<url>
<loc>${origin}${buyPath[locale][currencyOf[locale]]}</loc>
${locales.map((l) => `<xhtml:link rel="alternate" hreflang="${l}" href="${origin}${buyPath[l][currencyOf[l]]}"/>`).join("\n")}
</url>
`
        : ""
}${legalKeys.map((key) => `<url>\n<loc>${origin}${legalPath(locale, key)}</loc>\n${locales.map((l) => `<xhtml:link rel="alternate" hreflang="${l}" href="${origin}${legalPath(l, key)}"/>`).join("\n")}\n</url>`).join("\n")}
${guides[locale].map(({ slug }) => `<url>\n<loc>${origin}${guidePath(locale, slug)}</loc>\n</url>`).join("\n")}
</urlset>
`;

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
  Content-Security-Policy: default-src 'none'; script-src 'self' https://pingpolls.com; connect-src ${service}; frame-src https://pingpolls.com; style-src 'self'; font-src 'self'; img-src 'self'; media-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'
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
        if (answer.ok && isBadge(badge))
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
        const tongue: Locale = locale === "id" ? "en" : "id";
        pages[`${folder}index.html`] = renderHome(
            locale,
            assets,
            writeDownloads,
        );
        pages[`${folder}404.html`] = renderNotFound(locale, assets);
        pages[`${couponPath[locale].slice(1)}.html`] = selling
            ? renderCoupon(locale, assets)
            : renderClosed(locale, couponPath[tongue], assets);
        for (const currency of currencies)
            pages[`${buyPath[locale][currency].slice(1)}.html`] = selling
                ? renderBuy(locale, currency, assets)
                : renderClosed(locale, buyPath[tongue][currency], assets);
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

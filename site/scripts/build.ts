/** Writes the whole site into ./build: `bun run build`. */
import { cp, mkdir, rm } from "node:fs/promises";
import { basename, dirname, extname, join } from "node:path";
import { type Assets, renderHome, renderNotFound } from "../src/page";
import { home, type Locale, locales, origin } from "../src/site";

const root = join(import.meta.dir, "..");
const src = join(root, "src");

/** Sources that get a content hash in their name, in the order they refer to each other. */
const hashed = [
    "fonts/anybody.woff2",
    "fonts/atkinson-next.woff2",
    "img/bar.webp",
    "img/grain.webp",
    "img/wear.webp",
    "styles/site.css",
    "js/court.js",
];

const sitemap = (locale: Locale) => `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">
<url>
<loc>${origin}${home[locale]}</loc>
${locales.map((l) => `<xhtml:link rel="alternate" hreflang="${l}" href="${origin}${home[l]}"/>`).join("\n")}
<xhtml:link rel="alternate" hreflang="x-default" href="${origin}${home.id}"/>
</url>
</urlset>
`;

const robots = `User-agent: *
Content-Signal: search=yes, ai-input=yes, ai-train=yes
Allow: /

Sitemap: ${origin}/sitemap.xml
Sitemap: ${origin}/en/sitemap.xml
`;

const headers = `/*
  Strict-Transport-Security: max-age=31536000; includeSubDomains
  X-Content-Type-Options: nosniff
  X-Frame-Options: DENY
  Content-Security-Policy: default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'
  Referrer-Policy: strict-origin-when-cross-origin
  Permissions-Policy: camera=(), geolocation=(), microphone=(), payment=()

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

    const pages: Record<string, string> = {
        _headers: headers,
        "robots.txt": robots,
    };
    for (const locale of locales) {
        const folder = home[locale].slice(1);
        pages[`${folder}index.html`] = renderHome(locale, assets);
        pages[`${folder}404.html`] = renderNotFound(locale, assets);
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

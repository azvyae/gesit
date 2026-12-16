import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import { mkdtemp, readdir, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { build } from "../scripts/build";
import { copy, home, type Locale, locales, origin } from "../src/site";

let out: string;
const read = (path: string) => Bun.file(join(out, path)).text();
const page = (locale: Locale) => read(`${home[locale]}index.html`);

/** The file an address on this site is served from. */
const fileOf = (address: string) => {
    const path = address.split("#")[0] ?? "";
    return path.endsWith("/") ? `${path}index.html` : path;
};

beforeAll(async () => {
    out = await mkdtemp(join(tmpdir(), "gesit-web-"));
    await build(out);
});
afterAll(() => rm(out, { force: true, recursive: true }));

describe.each([...locales])("page in %s", (locale) => {
    test("says its language, title, description and address", async () => {
        const html = await page(locale);
        expect(html).toContain(`<html lang="${locale}">`);
        expect(html).toContain(`<title>${copy[locale].meta_title}</title>`);
        expect(html).toMatch(/<meta name="description" content="[^"]{50,}">/);
        expect(html).toContain(
            `<link rel="canonical" href="${origin}${home[locale]}">`,
        );
        expect(html).not.toContain("undefined");
    });

    test("points to both languages, Indonesian as the default", async () => {
        const html = await page(locale);
        const pairs = [
            ...html.matchAll(
                /<link rel="alternate" hreflang="([^"]+)" href="([^"]+)">/g,
            ),
        ].map((m) => [m[1], m[2]]);
        expect(pairs).toEqual([
            ["id", `${origin}/`],
            ["en", `${origin}/en/`],
            ["x-default", `${origin}/`],
        ]);
    });

    test("has a 1200 x 630 share image that exists", async () => {
        const html = await page(locale);
        const image = html.match(/property="og:image" content="([^"]+)"/)?.[1];
        const bytes = await Bun.file(
            join(out, (image ?? "").replace(origin, "")),
        ).arrayBuffer();
        const view = new DataView(bytes);
        expect([view.getUint32(16), view.getUint32(20)]).toEqual([1200, 630]);
        expect(html).toContain('name="twitter:card"');
    });

    test("every link and file it names is in the build", async () => {
        for (const path of ["index.html", "404.html"]) {
            const html = await read(`${home[locale]}${path}`);
            const refs = [...html.matchAll(/(?:href|src)="([^"]+)"/g)].map(
                (m) => (m[1] ?? "").replace(origin, ""),
            );
            for (const ref of refs) {
                if (/^(https:|mailto:)/.test(ref)) continue;
                if (ref.startsWith("#")) {
                    expect(html).toContain(`id="${ref.slice(1)}"`);
                    continue;
                }
                const found = await Bun.file(join(out, fileOf(ref))).exists();
                expect([ref, found]).toEqual([ref, true]);
            }
        }
    });

    test("runs under the policy: nothing inline, nothing from elsewhere", async () => {
        const html = await page(locale);
        expect(html).not.toMatch(/<style|\sstyle="|\son\w+="/);
        expect(html).not.toMatch(/<script(?![^>]*\ssrc="\/)/);
        expect(html).not.toMatch(
            /<(?:link rel="stylesheet"|img|script)[^>]*https?:/,
        );
    });

    test("offers exactly the files a release has", async () => {
        const html = await page(locale);
        const workflow = await Promise.all(
            ["linux.sh", "windows.sh", "macos.sh"].map((name) =>
                Bun.file(join(import.meta.dir, "../../packaging", name)).text(),
            ),
        );
        const made = new Set(
            workflow
                .join("\n")
                .match(/gesit-\w+-\w+\.(?:deb|rpm|AppImage|exe|dmg)/g),
        );
        const offered = [
            ...html.matchAll(/releases\/latest\/download\/([^"]+)"/g),
        ].map((m) => m[1] ?? "");
        expect(offered.toSorted()).toEqual([...made].toSorted());
        expect(offered).toHaveLength(5);
    });

    test("the 404 page stays out of search", async () => {
        expect(await read(`${home[locale]}404.html`)).toContain(
            'content="noindex"',
        );
    });
});

test("styles only use files in the build", async () => {
    const css = (await readdir(join(out, "assets"))).find((name) =>
        name.endsWith(".css"),
    );
    const refs = [
        ...(await read(`assets/${css}`)).matchAll(/url\("([^"]+)"\)/g),
    ].map((m) => m[1] ?? "");
    expect(refs.length).toBeGreaterThan(0);
    for (const ref of refs) {
        expect([ref, await Bun.file(join(out, ref)).exists()]).toEqual([
            ref,
            true,
        ]);
    }
});

test("each sitemap lists its own language with both alternates", async () => {
    for (const locale of locales) {
        const xml = await read(`${home[locale]}sitemap.xml`);
        const listed = [...xml.matchAll(/<loc>([^<]+)<\/loc>/g)].map(
            (m) => m[1],
        );
        expect(listed).toEqual([`${origin}${home[locale]}`]);
        for (const lang of ["id", "en", "x-default"]) {
            expect(xml).toContain(`hreflang="${lang}"`);
        }
    }
});

test("robots.txt allows search, AI answers and AI training", async () => {
    const robots = await read("robots.txt");
    expect(robots).toContain("Allow: /");
    expect(robots).not.toContain("Disallow");
    expect(robots).toContain(
        "Content-Signal: search=yes, ai-input=yes, ai-train=yes",
    );
    expect(robots).toContain(`Sitemap: ${origin}/sitemap.xml`);
    expect(robots).toContain(`Sitemap: ${origin}/en/sitemap.xml`);
});

test("security headers go with every file", async () => {
    const all = (await read("_headers")).split("\n\n")[0] ?? "";
    expect(all).toStartWith("/*\n");
    expect(all).toContain("max-age=31536000; includeSubDomains");
    expect(all).toContain("X-Content-Type-Options: nosniff");
    expect(all).toContain("X-Frame-Options: DENY");
    expect(all).toContain("script-src 'self'");
    expect(all).not.toContain("unsafe");
});

describe("copy", () => {
    test("both languages fill the same slots", () => {
        expect(Object.keys(copy.en)).toEqual(Object.keys(copy.id));
    });

    test("has no dashes and no colon reveals, and names the repository only in the download slots", () => {
        for (const locale of locales) {
            for (const [slot, text] of Object.entries(copy[locale])) {
                expect(text.trim(), slot).not.toBe("");
                expect(text, slot).not.toMatch(/[–—]/);
                expect(text, slot).not.toMatch(/:\s/);
                if (!slot.startsWith("dl_"))
                    expect(text, slot).not.toMatch(/github|git clone/i);
            }
        }
    });
});

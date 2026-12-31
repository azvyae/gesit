import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import { mkdtemp, readdir, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { build } from "../scripts/build";
import { guides } from "../src/guides";
import { platformOf } from "../src/islands/platform";
import { legal, legalKeys, legalPath } from "../src/legal";
import {
    buyPath,
    type Currency,
    copy,
    couponPath,
    currencyOf,
    films,
    further,
    guidePath,
    home,
    isBadge,
    type Locale,
    locales,
    moved,
    origin,
    payments,
    selling,
    service,
} from "../src/site";
import worker from "../src/worker";

let out: string;
const read = (path: string) => Bun.file(join(out, path)).text();
const page = (locale: Locale) => read(`${home[locale]}index.html`);

/** The file an address on this site is served from. */
const fileOf = (address: string) => {
    const path = address.split("#")[0] ?? "";
    if (path.endsWith("/")) return `${path}index.html`;
    return /\.\w+$/.test(path) ? path : `${path}.html`;
};

/** Every page search may list, as [address, language]. */
const listed = locales.flatMap((locale) => [
    [home[locale], locale] as const,
    ...(selling
        ? [[buyPath[locale][currencyOf[locale]], locale] as const]
        : []),
    ...legalKeys.map((key) => [legalPath(locale, key), locale] as const),
    ...guides[locale].map(
        ({ slug }) => [guidePath(locale, slug), locale] as const,
    ),
]);

/** Those, and the page for coupons, which search does not list. */
const pages = [
    ...listed,
    ...(selling
        ? locales.map((locale) => [couponPath[locale], locale] as const)
        : []),
];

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

    test("the sections lead to their guides", async () => {
        const html = await page(locale);
        for (const [section, slug] of [
            ["for", further[locale].handsFree],
            ["feature-4", further[locale].browser],
            ["feature-5", further[locale].assist],
            ["apps", further[locale].app],
        ])
            expect(
                html.match(
                    new RegExp(`id="${section}">.+?</section>`, "s"),
                )?.[0],
                section,
            ).toContain(`href="${guidePath(locale, slug ?? "")}"`);
    });

    test.if(selling)(
        "says its price and leads to where it is bought",
        async () => {
            const html = await page(locale);
            const block =
                html.match(/<section class="pricing.+?<\/section>/s)?.[0] ?? "";
            const { price } = payments[currencyOf[locale]];
            expect(block).toContain(price);
            const buttons = [
                ...block.matchAll(/<a class="button[^"]*" href="([^"]+)"/g),
            ].map((m) => m[1]);
            expect(buttons.toSorted()).toEqual(
                Object.values(buyPath[locale]).toSorted(),
            );
            // Beside the download as well.
            const hero = html.match(/<section class="hero.+?<\/section>/s)?.[0];
            expect(hero).toContain(
                `href="${buyPath[locale][currencyOf[locale]]}"`,
            );
            expect(html).not.toContain("{price}");
            expect(html).not.toMatch(/per month|a month|per bulan|sebulan/i);
        },
    );

    test("the program finds its download section", async () => {
        // Gesit itself opens /en/#download.
        expect(await page(locale)).toContain('id="download"');
    });

    test("every moving picture is there once, labelled and with a pause", async () => {
        const html = await page(locale);
        const figures = [
            ...html.matchAll(
                /<figure class="demo" data-demo="(\w+)" data-play="[^"]+" data-pause="[^"]+">.+?<figcaption><span>([^<]+)\.<\/span> /gs,
            ),
        ];
        expect(figures.map((m) => m[1]).toSorted()).toEqual([
            "ask",
            "browser",
            "chore",
            "fast",
            "local",
            "order",
            "say",
            "write",
        ]);
        for (const [, kind, label] of figures)
            expect(label, kind).toBe(copy[locale].demo_note);
    });

    test("offers the five installers, and the worker serves each", async () => {
        const html = await page(locale);
        const offered = new Set(
            [...html.matchAll(/(\/download\/gesit[^"&]+)["&]/g)].map(
                (m) => m[1] ?? "",
            ),
        );
        expect(offered.size).toBe(5);
        const asked: string[] = [];
        const MEDIA = {
            get: async () => null,
            head: async (key: string) => {
                asked.push(`/${key}`);
                return null;
            },
        };
        for (const path of offered)
            await worker.fetch(new Request(origin + path, { method: "HEAD" }), {
                MEDIA,
            });
        expect(asked.toSorted()).toEqual([...offered].toSorted());
    });

    test("the other downloads are in the page before anyone asks", async () => {
        const html = await page(locale);
        const hidden = html.match(
            /hidden="until-found"[^>]*>(.+?)<\/section>/s,
        )?.[1];
        for (const kind of ["exe", "dmg", "deb", "rpm", "AppImage"])
            expect(hidden).toContain(`.${kind}"`);
    });

    test("the 404 page stays out of search", async () => {
        expect(await read(`${home[locale]}404.html`)).toContain(
            'content="noindex"',
        );
    });
});

describe
    .if(selling)
    .each(
        locales.flatMap((locale) =>
            (["idr", "usd"] as const).map(
                (currency) =>
                    [buyPath[locale][currency], locale, currency] as const,
            ),
        ),
    )("%s", (address, locale, currency) => {
    const other: Currency = currency === "idr" ? "usd" : "idr";
    /** The part of the page about one way to pay. */
    const part = (html: string, name: Currency) =>
        html.match(
            new RegExp(
                `<div class="offer" data-offer="${name}".+?</div>\\n</div>`,
                "s",
            ),
        )?.[0] ?? "";

    test("shows one price, and the other one is a link away", async () => {
        const html = await read(fileOf(address));
        const [mine, theirs] = [part(html, currency), part(html, other)];
        expect(mine.split(">")[0]).not.toContain("hidden");
        expect(theirs.split(">")[0]).toContain("hidden");
        expect(mine).toContain(payments[currency].price);
        expect(mine).toContain(`data-switch href="${buyPath[locale][other]}"`);
    });

    test("leads to the shop of its own currency", async () => {
        const html = await read(fileOf(address));
        for (const name of [currency, other]) {
            const { address: shop } = payments[name];
            expect(shop).toStartWith("https://");
            expect(part(html, name)).toContain(`href="${shop}"`);
        }
    });

    test("is one page for search, with both prices in its data", async () => {
        const html = await read(fileOf(address));
        const first = buyPath[locale][currencyOf[locale]];
        expect(html).toContain(
            `<link rel="canonical" href="${origin}${first}">`,
        );
        const data = JSON.parse(
            html.match(/ld\+json">(.+?)<\/script>/)?.[1] ?? "",
        );
        const prices = data["@graph"][0].offers.map(
            (offer: { price: string; priceCurrency: string }) =>
                `${offer.priceCurrency} ${offer.price}`,
        );
        expect(prices).toEqual(["IDR 49000", "USD 4.99"]);
    });

    test("the other language opens with the same money", async () => {
        const html = await read(fileOf(address));
        const tongue = locale === "id" ? "en" : "id";
        expect(html).toContain(
            `class="round lang" href="${buyPath[tongue][currency]}"`,
        );
    });

    test("says before each button that a purchase is final", async () => {
        const html = await read(fileOf(address));
        for (const name of [currency, other]) {
            const offer = part(html, name);
            const said = offer.indexOf(copy[locale].buy_final);
            expect(said).toBeGreaterThan(0);
            expect(said).toBeLessThan(offer.indexOf(payments[name].address));
        }
    });

    test("does not promise how fast a payment arrives", async () => {
        expect(await read(fileOf(address))).not.toMatch(
            /instant|immediately|within minutes|seketika|langsung aktif/i,
        );
    });
});

describe.each(pages)("%s", (address, locale) => {
    test("has its own title, description, heading and address", async () => {
        const html = await read(fileOf(address));
        expect(html).toContain(`<html lang="${locale}">`);
        expect(html).toContain(
            `<link rel="canonical" href="${origin}${address}">`,
        );
        expect(html.match(/<h1>/g)).toHaveLength(1);
        expect(html).toMatch(
            /<meta name="description" content="[^"]{70,160}">/,
        );
        expect(html).not.toMatch(/undefined|\[object/);
    });

    test("has a 1200 x 630 share image of its own", async () => {
        const html = await read(fileOf(address));
        const image = html.match(/property="og:image" content="([^"]+)"/)?.[1];
        expect(html).toContain(`name="twitter:image" content="${image}"`);
        expect(html).toContain('content="summary_large_image"');
        const bytes = await Bun.file(
            join(out, (image ?? "").replace(origin, "")),
        ).arrayBuffer();
        const view = new DataView(bytes);
        expect([view.getUint32(16), view.getUint32(20)]).toEqual([1200, 630]);
        for (const other of pages.filter(([path]) => path !== address))
            expect(await read(fileOf(other[0]))).not.toContain(`"${image}"`);
    });

    test("every link and file it names is in the build", async () => {
        const html = await read(fileOf(address));
        const refs = new Set(
            [...html.matchAll(/(?:href|src|poster)="([^"]+)"/g)].map((m) =>
                (m[1] ?? "").replace(origin, ""),
            ),
        );
        for (const ref of refs) {
            // Installers and films come from the bucket.
            if (/^(https:|mailto:|\/download\/|\/media\/)/.test(ref)) continue;
            const [path, id] = ref.split("#");
            const target = path ? await read(fileOf(path)) : html;
            expect(target.length, ref).toBeGreaterThan(0);
            if (id) expect(target, ref).toContain(`id="${id}"`);
        }
    });

    test("runs under the policy: nothing inline, nothing from elsewhere", async () => {
        const html = await read(fileOf(address));
        expect(html).not.toMatch(/<style|\sstyle="|\son\w+="/);
        expect(html).not.toMatch(
            /<script(?![^>]*\s(?:src="\/|type="application\/ld\+json"))/,
        );
        expect(html).not.toMatch(
            /<(?:link rel="stylesheet"|img|script|source|video)[^>]*https?:/,
        );
    });

    test("its structured data can be read and matches the questions shown", async () => {
        const html = await read(fileOf(address));
        if (legalKeys.some((key) => legalPath(locale, key) === address)) return;
        if (address === couponPath[locale]) return;
        const data = JSON.parse(
            html.match(/ld\+json">(.+?)<\/script>/)?.[1] ?? "",
        );
        const faq = data["@graph"].find(
            (item: { "@type": string }) => item["@type"] === "FAQPage",
        );
        if (!faq) return expect(html).not.toContain("<details>");
        expect(faq.mainEntity).toHaveLength(
            html.match(/<details>/g)?.length ?? 0,
        );
    });

    test("says nothing about display systems", async () => {
        expect(await read(fileOf(address))).not.toMatch(
            /wayland|gnome|\bkde\b/i,
        );
    });
});

test("the badge with the votes is taken as Product Hunt sends it", async () => {
    // Product Hunt puts an XML line before the drawing: a build that asked
    // for "<svg" first kept the copy without a number.
    const kept = await Bun.file(
        join(import.meta.dir, "../src/public/producthunt.svg"),
    ).text();
    expect(isBadge(kept)).toBe(true);
    expect(kept).toMatch(/>\d+<\/tspan>/);
    expect(isBadge('<svg width="250"></svg>')).toBe(true);
    expect(isBadge("<html><body>Too many requests</body></html>")).toBe(false);
    expect(isBadge("<svg><script>alert(1)</script></svg>")).toBe(false);
    expect(isBadge('<svg><a href="https://example.com">x</a></svg>')).toBe(
        false,
    );
});

test("no two pages share a title or a description", async () => {
    const heads = await Promise.all(
        pages.map(async ([address]) => {
            const html = await read(fileOf(address));
            return [
                html.match(/<title>(.+?)<\/title>/)?.[1],
                html.match(/name="description" content="([^"]+)"/)?.[1],
            ];
        }),
    );
    for (const n of [0, 1])
        expect(new Set(heads.map((head) => head[n])).size).toBe(pages.length);
});

test("every guide is linked from its language's home page", async () => {
    for (const [address, locale] of listed)
        expect(await page(locale)).toContain(`href="${address}"`);
});

test("the languages Gesit hears are said in one place", async () => {
    // Everybody else says {languages}, which is filled in before a page is written.
    for (const locale of locales) {
        const languages = copy[locale].speech_languages;
        const html = await page(locale);
        expect(html.split(languages).length - 1).toBeGreaterThan(3);
        const source = await Promise.all(
            [`copy/${locale}.json`, `guides/${locale}.ts`].map((path) =>
                Bun.file(join(import.meta.dir, "../src", path)).text(),
            ),
        );
        expect(source.join("\n").split(languages)).toHaveLength(2);
    }
    for (const [address] of pages)
        expect(await read(fileOf(address)), address).not.toMatch(
            /\{(?:languages|price|other)\}/,
        );
});

test("addresses that are gone lead to a page that is there", async () => {
    const lines = (await read("_redirects")).trim().split("\n");
    expect(lines).toHaveLength(Object.keys(moved).length);
    for (const line of lines) {
        const [from = "", to = "", status] = line.split(" ");
        expect(status).toBe("301");
        expect(await Bun.file(join(out, fileOf(from))).exists()).toBe(false);
        expect(await Bun.file(join(out, fileOf(to))).exists()).toBe(true);
    }
});

test("no page names the paid service that has ended", async () => {
    for (const [address] of pages)
        expect(await read(fileOf(address))).not.toMatch(
            /gesit[ -]cloud|\bcredits?\b|\bkredit\b/i,
        );
});

test("no page offers Gesit for games or names an engine it lost", async () => {
    for (const [address] of pages)
        expect(await read(fileOf(address))).not.toMatch(
            /\bgames?\b|\bchess\b|\bcatur\b|whisper|cohere/i,
        );
});

test("no page says Gesit is free, open or in need of a donation", async () => {
    for (const [address] of pages)
        expect(await read(fileOf(address)), address).not.toMatch(
            /gesit (?:is|itself is) (?:a )?(?:free|open.source)|gesit (?:itu )?gratis|buy me a coffee|traktir|ko-fi\.com\/azvyae|parakeet|releases\/latest/i,
        );
});

test("the look a visitor chose is set before the page is drawn", async () => {
    for (const [address] of pages) {
        const html = await read(fileOf(address));
        const script = html.indexOf('<script src="/assets/theme.');
        expect(script).toBeGreaterThan(0);
        expect(script).toBeLessThan(html.indexOf('rel="stylesheet"'));
        expect(html).toContain("data-look-button");
    }
});

test("every picture of the program is there by day and by night", async () => {
    for (const [address] of pages) {
        const html = await read(fileOf(address));
        const names = (look: string) =>
            [
                ...html.matchAll(
                    new RegExp(
                        `class="in-${look}" src="/assets/([a-z-]+)-${look}\\.`,
                        "g",
                    ),
                ),
            ].map((m) => m[1]);
        expect(names("light")).toEqual(names("dark"));
    }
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

test("each sitemap lists every page of its own language", async () => {
    for (const locale of locales) {
        const xml = await read(`${home[locale]}sitemap.xml`);
        const found = [...xml.matchAll(/<loc>([^<]+)<\/loc>/g)].map(
            (m) => m[1],
        );
        expect(found).toEqual(
            listed
                .filter(([, tongue]) => tongue === locale)
                .map(([address]) => `${origin}${address}`),
        );
        for (const lang of ["id", "en", "x-default"])
            expect(xml).toContain(`hreflang="${lang}"`);
    }
});

const withFilm = locales.flatMap((locale) =>
    [home[locale], ...(selling ? Object.values(buyPath[locale]) : [])].map(
        (address) => [address, locale] as const,
    ),
);
test.each(withFilm)(
    "the film on %s waits for a press",
    async (address, locale) => {
        const html = await read(fileOf(address));
        const part =
            html.match(/<section class="film.+?<\/section>/s)?.[0] ?? "";
        const player = part.match(/<video[^>]*>/)?.[0] ?? "";
        expect(player).toContain(" controls ");
        expect(player).toContain('preload="none"');
        // These would be fetched with the page.
        expect(player).not.toMatch(/poster|autoplay/);
        expect(part).not.toMatch(/<track[^>]*\sdefault/);
        expect(part).toMatch(/<img[^>]*loading="lazy"/);
        expect(part).toContain(`src="/media/${films[locale].file}"`);
        expect(part).toContain(`>${copy[locale].vid_note}</p>`);

        const track = part.match(/<track[^>]*src="([^"]+)"[^>]*>/);
        expect(track?.[0]).toContain(`srclang="${locale}"`);
        const lines = await read(track?.[1] ?? "");
        expect(lines).toStartWith("WEBVTT");
        const ends = [...lines.matchAll(/--> 00:(\d\d):(\d\d\.\d{3})/g)].map(
            ([, minutes, seconds]) => Number(minutes) * 60 + Number(seconds),
        );
        expect(ends.length).toBeGreaterThan(5);
        expect(Math.max(...ends)).toBeLessThan(films[locale].seconds);
    },
);

test.each(withFilm)(
    "the film on %s can be found by search",
    async (address, locale) => {
        const html = await read(fileOf(address));
        const data = JSON.parse(
            html.match(/ld\+json">(.+?)<\/script>/)?.[1] ?? "",
        );
        const found = data["@graph"].find(
            (item: { "@type": string }) => item["@type"] === "VideoObject",
        );
        expect(found.contentUrl).toBe(`${origin}/media/${films[locale].file}`);
        expect(found.duration).toMatch(/^PT\d+S$/);
        expect(Number.isNaN(Date.parse(found.uploadDate))).toBe(false);
        const picture = found.thumbnailUrl.replace(origin, "");
        expect(await Bun.file(join(out, picture)).exists()).toBe(true);
    },
);

test("the worker knows where the films are", async () => {
    const bucket = {
        get: async () => null,
        head: async (key: string) => ({
            httpEtag: key,
            size: 1,
            writeHttpMetadata() {},
        }),
    };
    for (const { file } of Object.values(films)) {
        const answer = await worker.fetch(
            new Request(`${origin}/media/${file}`, { method: "HEAD" }),
            { MEDIA: bucket },
        );
        expect(answer.headers.get("ETag")).toBe(file);
    }
});

test("nothing of the feedback form loads before it is asked for", async () => {
    for (const [address] of pages) {
        const html = await read(fileOf(address));
        expect(html).toContain("data-feedback=");
        expect(html).not.toMatch(/(?:src)="[^"]*pingpolls/);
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
    expect(all).toContain("script-src 'self' https://pingpolls.com;");
    // The coupon page asks the licence service, and nobody else is asked anything.
    expect(all).toContain(`connect-src ${service};`);
    expect(all).not.toContain("unsafe");
});

describe("copy", () => {
    test("both languages fill the same slots", () => {
        expect(Object.keys(copy.en)).toEqual(Object.keys(copy.id));
    });

    test("guides and legal pages have no dashes, colon reveals or curly quotes", () => {
        for (const locale of locales)
            expect(
                JSON.stringify([guides[locale], legal[locale]], null, 0),
            ).not.toMatch(/[–—‘’“”]|\w:\s/);
    });

    test("only uses characters the fonts have", async () => {
        for (const [address] of pages)
            expect(
                (await read(fileOf(address))).replace("\u2764\ufe0f", ""),
            ).not.toMatch(
                /[^\n\u0020-\u007e\u00a0\u00a9\u00b7\u00e9\u2018\u2019\u201c\u201d\u2026]/,
            );
    });

    test("has no dashes and no colon reveals", () => {
        for (const locale of locales) {
            for (const [slot, text] of Object.entries(copy[locale])) {
                expect(text.trim(), slot).not.toBe("");
                expect(text, slot).not.toMatch(/[–—]/);
                expect(text, slot).not.toMatch(/:\s/);
            }
        }
    });
});

test.each([
    ["Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/143.0", "windows"],
    ["Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) Safari/605", "mac"],
    ["Mozilla/5.0 (X11; Linux x86_64; rv:140.0) Firefox/140.0", "linux"],
    ["Mozilla/5.0 (Linux; Android 16; Pixel 9) Chrome/143.0 Mobile", "phone"],
    ["Mozilla/5.0 (iPhone; CPU iPhone OS 19_0 like Mac OS X)", "phone"],
])("the download offered for %s", (agent, platform) => {
    expect<string | undefined>(platformOf(agent)).toBe(platform);
});

describe.if(!selling)("while Gesit is not for sale", () => {
    test("no page leads to a shop, a price in data or the buy page", async () => {
        for (const file of await readdir(out, { recursive: true })) {
            if (!/\.(?:html|xml)$/.test(file)) continue;
            const text = await read(file);
            expect(text, file).not.toContain('"Offer"');
            for (const { address } of Object.values(payments))
                expect(text, file).not.toContain(address);
            for (const locale of locales) {
                if (file.replace(/\.html$/, "").match(/^(?:buy|beli)/))
                    continue;
                for (const path of Object.values(buyPath[locale]))
                    expect(text, file).not.toContain(`href="${path}"`);
            }
        }
    });

    test.each(
        locales.flatMap((locale) =>
            [...Object.values(buyPath[locale]), couponPath[locale]].map(
                (path) => [path, locale] as const,
            ),
        ),
    )("%s says so and stays out of search", async (path, locale) => {
        const html = await read(fileOf(path));
        expect(html).toContain(`<h1>${copy[locale].closed_h1}</h1>`);
        expect(html).toContain('content="noindex"');
        expect(html).not.toContain("<form");
    });

    test.each(pages)("%s says it at the top", async (address, locale) => {
        expect(await read(fileOf(address))).toContain(copy[locale].closed_bar);
    });
});

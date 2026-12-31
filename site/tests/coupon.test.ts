import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import { mkdtemp, readdir, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { build } from "../scripts/build";
import { couponErrors, renderCoupon } from "../src/coupon";
import { ask, couponIn, digitsOf, isEmail } from "../src/js/redeem.js";
import {
    buyPath,
    copy,
    couponPath,
    home,
    locales,
    selling,
    service,
} from "../src/site";
import { standIn } from "./stand-in";

let out: string;
const read = (path: string) => Bun.file(join(out, path)).text();
const site = "https://gesit.azvya.dev";
const server = standIn(site);
const start = (body: object, patience?: number) =>
    ask(`${server.url.origin}/coupon/start`, body, patience);
const finish = (body: object, patience?: number) =>
    ask(`${server.url.origin}/coupon/finish`, body, patience);

beforeAll(async () => {
    out = await mkdtemp(join(tmpdir(), "gesit-coupon-"));
    await build(out);
});
afterAll(async () => {
    await server.stop(true);
    await rm(out, { force: true, recursive: true });
});

describe.if(selling).each([...locales])("the coupon page in %s", (locale) => {
    const html = () => read(`${couponPath[locale]}.html`);

    test("stays out of search and out of the sitemaps", async () => {
        expect(await html()).toContain('name="robots" content="noindex"');
        for (const tongue of locales)
            expect(await read(`${home[tongue]}sitemap.xml`)).not.toContain(
                couponPath[locale],
            );
    });

    test("is linked once from each buy page and from nowhere else", async () => {
        const link = `href="${couponPath[locale]}"`;
        const buy = Object.values(buyPath[locale]).map(
            (path) => `${path.slice(1)}.html`,
        );
        const own = Object.values(couponPath).map(
            (path) => `${path.slice(1)}.html`,
        );
        for (const file of await readdir(out, { recursive: true })) {
            if (!file.endsWith(".html") || own.includes(file)) continue;
            expect((await read(file)).split(link).length - 1, file).toBe(
                buy.includes(file) ? 1 : 0,
            );
        }
    });

    test("has a sentence of its own for every refusal", async () => {
        const said = JSON.parse(
            (await html())
                .match(/data-said="([^"]+)"/)?.[1]
                ?.replaceAll("&quot;", '"')
                .replaceAll("&#39;", "'")
                .replaceAll("&amp;", "&") ?? "",
        );
        expect(Object.keys(said)).toEqual([...couponErrors]);
        expect(new Set(Object.values(said)).size).toBe(couponErrors.length);
        for (const text of Object.values<string>(said))
            expect(text.length).toBeGreaterThan(10);
    });

    test("does not say where coupons are found or how many there are", async () => {
        const words = Object.entries(copy[locale])
            .filter(([slot]) => slot.startsWith("coupon_"))
            .map(([, text]) => text)
            .join("\n");
        expect(words).not.toMatch(
            /\b(?:x|twitter|threads|instagram)\b|\d|hundred|ratus|first people|orang pertama/i,
        );
    });

    test("talks to the licence service and to nothing else", async () => {
        expect(await html()).toContain(`data-service="${service}"`);
        expect(service).toBe("https://api.gesit.azvya.dev");
    });
});

test("both languages lead to each other", () => {
    const assets = new Proxy({}, { get: () => "/x" }) as never;
    expect(renderCoupon("en", assets)).toContain(
        `class="round lang" href="${couponPath.id}"`,
    );
    expect(renderCoupon("id", assets)).toContain(
        `class="round lang" href="${couponPath.en}"`,
    );
});

describe("asking the service", () => {
    const good = { coupon: "try me", email: "a@example.com" };

    test("a coupon is redeemed in two steps, however it is typed", async () => {
        for (const coupon of ["TRY-ME", "tryme", " Try Me "]) {
            expect(await start({ ...good, coupon })).toBe("");
            expect(await finish({ ...good, code: "123456", coupon })).toBe("");
        }
    });

    test.each([
        ["bad_coupon", { ...good, coupon: "nothing" }],
        ["used_up", { ...good, coupon: "ALL-GONE" }],
        ["too_many", { ...good, email: "many@example.com" }],
    ])("the first step can answer %s", async (refusal, body) => {
        expect(await start(body)).toBe(refusal);
    });

    test.each([
        ["wrong_code", { ...good, code: "111111" }],
        ["no_code", { ...good, code: "000000" }],
        ["used_up", { ...good, code: "123456", coupon: "LAST-ONE" }],
        ["already_used", { code: "123456", ...good, email: "again@a.id" }],
        ["already_owned", { code: "123456", ...good, email: "owned@a.id" }],
    ])("the second step can answer %s", async (refusal, body) => {
        expect(await finish(body)).toBe(refusal);
    });

    test("a service that says nothing, talks rubbish or is not there is offline", async () => {
        const silent = { ...good, email: "silent@example.com" };
        expect(await start(silent, 100)).toBe("offline");
        const late = { ...good, code: "123456", email: "late@example.com" };
        expect(await finish(late, 100)).toBe("offline");
        const broken = { ...good, email: "broken@example.com" };
        expect(await start(broken)).toBe("offline");
        expect(await ask("http://localhost:1/coupon/start", good)).toBe(
            "offline",
        );
    });

    test("a refusal the page does not know is still said", async () => {
        expect(await start({ ...good, email: "failed@example.com" })).toBe(
            "unknown",
        );
        expect(couponErrors).toContain("unknown");
    });
});

test("a link brings its coupon along", () => {
    const places = (word: string) => word === "main";
    const at = (address: string) =>
        couponIn(new URL(address, `${site}/coupon`), places);
    expect(at("?c=GESIT-7KQ2")).toBe("GESIT-7KQ2");
    expect(at("?utm_source=a&c=gesit%207kq2")).toBe("gesit 7kq2");
    expect(at("#GESIT-7KQ2")).toBe("GESIT-7KQ2");
    expect(at("?c=GESIT-7KQ2#main")).toBe("GESIT-7KQ2");
    for (const nothing of ["", "#", "#main", "#%", "?c=", "?c=<b>hello</b>"])
        expect(at(nothing)).toBe("");
});

test("an email and a code are read the way people type them", () => {
    expect(isEmail(" a+b@example.com ")).toBe(true);
    for (const wrong of ["", "a", "a@", "@b.c", "a@b", "a b@c.d", "a@b@c.d"])
        expect(isEmail(wrong)).toBe(false);
    expect(digitsOf("123 456")).toBe("123456");
    expect(digitsOf(" 123-456 ")).toBe("123456");
    for (const wrong of ["", "12345", "1234567", "12345a"])
        expect(digitsOf(wrong)).toBe("");
});

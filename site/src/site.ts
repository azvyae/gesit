import en from "./copy/en.json";
import id from "./copy/id.json";

export const origin = "https://gesit.azvya.dev";
export const email = "hi@azvya.dev";
/** The source of 0.7 and earlier, under MIT. The program is closed since 0.8: nothing newer is in there. */
export const oldSource = "https://github.com/azvyae/gesit/tree/v0.7.0";
/** Gesit on Product Hunt, and the badge with its votes that each build copies. */
export const productHunt = "https://www.producthunt.com/posts/gesit";
export const productHuntBadge =
    "https://api.producthunt.com/widgets/embed-image/v1/featured.svg?post_id=1365343&theme=dark";

/**
 * Whether what Product Hunt answered is the badge and may be served from
 * here: a drawing, with or without the XML line before it, that runs no
 * script and links nowhere.
 */
export function isBadge(answer: string): boolean {
    return (
        /^\s*(<\?xml[^>]*\?>\s*)?<svg[\s>]/.test(answer) &&
        !/<script|href=/i.test(answer)
    );
}

/** The feedback form on PingPolls. */
export const feedbackForm = "XyREJ9";

export type Locale = "id" | "en";
export type Copy = typeof id;

export const locales: readonly Locale[] = ["id", "en"];
const written: Record<Locale, Copy> = { en, id };

/**
 * The languages Gesit hears are said in one place, `speech_languages` of the copy. Wherever else they are named, in the
 * copy, a guide or a legal page, the text says `{languages}`, and this fills it in.
 */
export const said = <T>(locale: Locale, texts: T): T => {
    if (typeof texts === "string")
        return texts.replaceAll(
            "{languages}",
            written[locale].speech_languages,
        ) as T;
    if (Array.isArray(texts))
        return texts.map((text) => said(locale, text)) as T;
    if (texts && typeof texts === "object")
        return Object.fromEntries(
            Object.entries(texts).map(([key, text]) => [
                key,
                said(locale, text),
            ]),
        ) as T;
    return texts;
};
export const copy: Record<Locale, Copy> = {
    en: said("en", en),
    id: said("id", id),
};

/** Where each language's page lives; Indonesian has no prefix. */
export const home: Record<Locale, string> = { en: "/en/", id: "/" };
/** A guide exists in one language, so its address says which. No slash at the end. */
export const guidePath = (locale: Locale, slug: string) =>
    `${home[locale]}${slug}`;
/** Every page has a share image of its own, drawn by `scripts/og.ts`. */
export const ogImage = (locale: Locale, slug = "") =>
    slug ? `${home[locale]}og/${slug}.png` : `${home[locale]}og.png`;
export const languageName: Record<Locale, string> = {
    en: "English",
    id: "Bahasa Indonesia",
};

/** The guides the home page points to from its sections. */
export const further: Record<
    Locale,
    {
        app: string;
        assist: string;
        browser: string;
        handsFree: string;
        models: string;
    }
> = {
    en: {
        app: "use-your-computer-from-your-ai-app",
        assist: "meeting-assistant-on-your-computer",
        browser: "ai-agent-in-your-own-browser",
        handsFree: "hands-free-computer",
        models: "bring-your-own-model-desktop-agent",
    },
    id: {
        app: "pakai-laptop-dari-aplikasi-ai",
        assist: "asisten-rapat-di-laptop",
        browser: "ai-di-browser-sendiri",
        handsFree: "pakai-laptop-tanpa-mouse",
        models: "ai-lokal-di-laptop",
    },
};

/** Addresses that had a page once, and where they lead now. */
export const moved: Readonly<Record<string, string>> = {
    "/ai-yang-bisa-main-game": "/ai-yang-bisa-gerakin-mouse",
    "/asisten-ai-bahasa-indonesia": "/asisten-suara-laptop",
    "/en/ai-that-plays-games-with-you": "/en/ai-that-can-see-your-screen",
    "/en/open-source-computer-use-agent":
        "/en/ai-agent-that-controls-your-desktop",
};

export type Currency = "idr" | "usd";

/**
 * Whether Gesit can be bought. Closed on 2026-12-31: no page shows a price or a way to pay, and the buy and coupon pages
 * say so. Before this is true again, the shops have to be open too: publish the Ko-fi product, reopen the Mayar one
 * (`POST /hl/v2/products/<id>/open`) and, if wanted, the coupons (`POST /admin/coupon` of gesit-api).
 */
export const selling: boolean = false;

/**
 * The two ways to pay for the same thing. The amounts differ on purpose: Ko-fi has no easy way to pay from Indonesia.
 * Every price and payment address on the site comes from here. An empty address makes the page say that this way is not
 * open yet.
 */
export const payments: Record<
    Currency,
    { address: string; amount: string; code: string; price: string }
> = {
    idr: {
        address: "https://azvyadotdev.myr.id/pl/Gesit",
        amount: "49000",
        code: "IDR",
        price: "Rp49.000",
    },
    usd: {
        address: "https://ko-fi.com/s/490112930d",
        amount: "4.99",
        code: "USD",
        price: "$4.99",
    },
};

/**
 * The demo film of each language, in the R2 bucket. Browsers keep a film for a year, so a new one gets a new name. Its
 * first picture is `img/film-<language>.webp` and its subtitles are `film/film-<language>.vtt`.
 */
export const films: Record<
    Locale,
    { file: string; recorded: string; seconds: number }
> = {
    en: { file: "gesit-demo-en-6.mp4", recorded: "2026-12-30", seconds: 66.8 },
    id: { file: "gesit-demo-id-6.mp4", recorded: "2026-12-30", seconds: 67.6 },
};

/** What a language shows first. */
export const currencyOf: Record<Locale, Currency> = { en: "usd", id: "idr" };

/**
 * Where a price is shown. The first one of each language is the page search lists; the other is a switch away.
 * The program opens `/beli` and `/buy`, so those two stay for good.
 */
export const buyPath: Record<Locale, Record<Currency, string>> = {
    en: { idr: "/buy/rupiah", usd: "/buy" },
    id: { idr: "/beli", usd: "/beli/dolar" },
};

/** The licence service. `GESIT_SERVICE` points a local build at the stand-in (`tests/stand-in.ts`). */
export const service =
    process.env.GESIT_SERVICE ?? "https://api.gesit.azvya.dev";

/** Where a coupon is redeemed. `?c=<coupon>` or `#<coupon>` fills it in. Out of search on purpose. */
export const couponPath: Record<Locale, string> = {
    en: "/coupon",
    id: "/kupon",
};

import en from "./copy/en.json";
import id from "./copy/id.json";

export const origin = "https://gesit.azvya.dev";
export const email = "hi@azvya.dev";
export const repo = "https://github.com/azvyae/gesit";
export const kofi = "https://ko-fi.com/azvyae";

/** The feedback form on PingPolls. */
export const feedbackForm = "XyREJ9";

export type Locale = "id" | "en";
export type Copy = typeof id;

export const locales: readonly Locale[] = ["id", "en"];
export const copy: Record<Locale, Copy> = { en, id };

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

/** Gesit Cloud, the paid side. It has a website of its own, with its own account, prices and legal documents. */
const cloudAt = "https://gesit-cloud.azvya.dev";
export const cloud: Record<
    Locale,
    {
        pricing: string;
        privacy: string;
        refund: string;
        subprocessors: string;
        terms: string;
    }
> = {
    en: {
        pricing: `${cloudAt}/en/pricing`,
        privacy: `${cloudAt}/en/privacy-policy`,
        refund: `${cloudAt}/en/refund-policy`,
        subprocessors: `${cloudAt}/en/subprocessors`,
        terms: `${cloudAt}/en/terms-of-service`,
    },
    id: {
        pricing: `${cloudAt}/pricing`,
        privacy: `${cloudAt}/kebijakan-privasi`,
        refund: `${cloudAt}/kebijakan-refund`,
        subprocessors: `${cloudAt}/subprosesor`,
        terms: `${cloudAt}/syarat-ketentuan`,
    },
};
/** What a pack of credits costs and about how many quick decisions it holds, in the words of the price page there. Each is one payment. */
export const packs: Record<
    Locale,
    readonly { holds: readonly string[]; price: string }[]
> = {
    en: [
        {
            holds: [
                "About 3,800 decisions by voice alone",
                "About 1,900 decisions by voice with a look at the screen",
            ],
            price: "$5",
        },
        {
            holds: [
                "About 7,700 decisions by voice alone",
                "About 3,900 decisions by voice with a look at the screen",
            ],
            price: "$10",
        },
    ],
    id: [
        {
            holds: [
                "Kira-kira 2.700 keputusan dari suara saja",
                "Kira-kira 1.400 keputusan dari suara sambil melihat layar",
            ],
            price: "Rp 49.000",
        },
        {
            holds: [
                "Kira-kira 5.500 keputusan dari suara saja",
                "Kira-kira 2.800 keputusan dari suara sambil melihat layar",
            ],
            price: "Rp 99.000",
        },
    ],
};

/** The guides the home page points to from its sections. */
export const further: Record<
    Locale,
    { app: string; assist: string; browser: string; handsFree: string }
> = {
    en: {
        app: "use-your-computer-from-your-ai-app",
        assist: "meeting-assistant-on-your-computer",
        browser: "ai-agent-in-your-own-browser",
        handsFree: "hands-free-computer",
    },
    id: {
        app: "pakai-laptop-dari-aplikasi-ai",
        assist: "asisten-rapat-di-laptop",
        browser: "ai-di-browser-sendiri",
        handsFree: "pakai-laptop-tanpa-mouse",
    },
};

/** Addresses that had a page once, and where they lead now. */
export const moved: Readonly<Record<string, string>> = {
    "/ai-yang-bisa-main-game": "/ai-yang-bisa-gerakin-mouse",
    "/en/ai-that-plays-games-with-you": "/en/ai-that-can-see-your-screen",
};

/** The demo videos live in the R2 bucket `gesit-web`, served by `worker.ts`. A changed video gets a new name because browsers keep it. */
export const media = "/media";
export const video: Record<Locale, { file: string; uploaded: string }> = {
    en: { file: "gesit-demo-en-5.mp4", uploaded: "2026-12-18" },
    id: { file: "gesit-demo-id-5.mp4", uploaded: "2026-12-18" },
};

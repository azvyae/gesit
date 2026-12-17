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
    { pricing: string; privacy: string; refund: string; terms: string }
> = {
    en: {
        pricing: `${cloudAt}/en/pricing`,
        privacy: `${cloudAt}/en/privacy-policy`,
        refund: `${cloudAt}/en/refund-policy`,
        terms: `${cloudAt}/en/terms-of-service`,
    },
    id: {
        pricing: `${cloudAt}/pricing`,
        privacy: `${cloudAt}/kebijakan-privasi`,
        refund: `${cloudAt}/kebijakan-refund`,
        terms: `${cloudAt}/syarat-ketentuan`,
    },
};
/** What a pack of credits costs, as the price page there says it. Each is one payment. */
export const packs: Record<Locale, readonly string[]> = {
    en: ["$10", "$25"],
    id: ["Rp 49.000", "Rp 99.000", "Rp 249.000"],
};

/** The demo videos live in the R2 bucket `gesit-web`, served by `worker.ts`. A changed video gets a new name because browsers keep it. */
export const media = "/media";
export const video: Record<Locale, { file: string; uploaded: string }> = {
    en: { file: "gesit-demo-en-4.mp4", uploaded: "2026-12-16" },
    id: { file: "gesit-demo-id-4.mp4", uploaded: "2026-12-16" },
};

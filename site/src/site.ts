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

/** The demo videos live in the R2 bucket `gesit-web`, served by `worker.ts`. A changed video gets a new name because browsers keep it. */
export const media = "/media";
export const video: Record<Locale, { file: string; uploaded: string }> = {
    en: { file: "gesit-demo-en-4.mp4", uploaded: "2026-12-16" },
    id: { file: "gesit-demo-id-4.mp4", uploaded: "2026-12-16" },
};

import en from "./copy/en.json";
import id from "./copy/id.json";

export const origin = "https://gesit.azvya.dev";
export const email = "hi@azvya.dev";

export type Locale = "id" | "en";
export type Copy = typeof id;

export const locales: readonly Locale[] = ["id", "en"];
export const copy: Record<Locale, Copy> = { en, id };

/** Where each language's page lives; Indonesian has no prefix. */
export const home: Record<Locale, string> = { en: "/en/", id: "/" };
export const ogImage: Record<Locale, string> = {
    en: "/en/og.png",
    id: "/og.png",
};
export const languageName: Record<Locale, string> = {
    en: "English",
    id: "Bahasa Indonesia",
};

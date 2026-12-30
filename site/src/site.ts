import en from "./copy/en.json";
import id from "./copy/id.json";

export const origin = "https://gesit.azvya.dev";
export const email = "hi@azvya.dev";
export const repo = "https://github.com/azvyae/gesit";
export const kofi = "https://ko-fi.com/azvyae";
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
    "/asisten-ai-bahasa-indonesia": "/asisten-suara-laptop",
    "/en/ai-that-plays-games-with-you": "/en/ai-that-can-see-your-screen",
};

/** The demo videos live in the R2 bucket `gesit-web`, served by `worker.ts`. A changed video gets a new name because browsers keep it. */
export const media = "/media";
export const video: Record<Locale, { file: string; uploaded: string }> = {
    en: { file: "gesit-demo-en-5.mp4", uploaded: "2026-12-18" },
    id: { file: "gesit-demo-id-5.mp4", uploaded: "2026-12-18" },
};

/** What every page shares: the head, the menu, the footer and small helpers. */
import { guides } from "./guides";
import type { Guide } from "./guides/types";
import {
    type Copy,
    copy,
    guidePath,
    home,
    type Locale,
    languageName,
    ogImage,
    origin,
} from "./site";

/** Built file names by source path, e.g. `styles/site.css` to `/assets/site.1a2b3c4d.css`. */
export type Assets = Record<string, string>;

const entities: Record<string, string> = {
    '"': "&quot;",
    "&": "&amp;",
    "<": "&lt;",
    ">": "&gt;",
};
export const escapeHtml = (text: string) =>
    text.replace(/[&<>"]/g, (char) => entities[char] ?? char);

/** Copy may mark a command with backticks. */
export const inline = (text: string) =>
    escapeHtml(text).replace(/`([^`]+)`/g, "<code>$1</code>");

export const words = (sentence: string) =>
    sentence
        .split(" ")
        .map((word) => `<span>${escapeHtml(word)}</span>`)
        .join(" ");

export const list = (items: readonly string[]) =>
    items.map((item) => `<li>${inline(item)}</li>`).join("\n");

export const pointer = `<svg viewBox="0 0 48 70" width="48" height="70" aria-hidden="true"><path d="M4 4v56l14.4-13.6L28.8 69l10.4-4.8L28.8 42.4H49z" transform="scale(.94)"/></svg>`;

const mark = `<svg class="mark" viewBox="22 14 92 98" width="34" height="36" aria-hidden="true"><path d="M30 26v70l18-17 13 28 13-6-13-27h25z"/><g fill="none" stroke-width="8" stroke-linecap="round"><path d="M86 34a22 22 0 0 1 0 28"/><path d="M99 22a40 40 0 0 1 0 52"/></g></svg>`;

interface Head {
    assets: Assets;
    locale: Locale;
    title: string;
    description: string;
    /** Path of the page, or nothing for a page that stays out of search. */
    path?: string;
    /** The same page exists in the other language. */
    paired?: boolean;
    /** Structured data for search engines. */
    data?: readonly object[];
    script?: boolean;
}

/** Structured data is data, not script: no browser runs it. */
const structured = (data: readonly object[]) =>
    `<script type="application/ld+json">${JSON.stringify({
        "@context": "https://schema.org",
        "@graph": data,
    }).replaceAll("<", "\\u003c")}</script>`;

export const head = ({
    assets,
    data,
    description,
    locale,
    paired = false,
    path,
    script = false,
    title,
}: Head) => {
    const other: Locale = locale === "id" ? "en" : "id";
    const tongue = (l: Locale) => (l === "id" ? "id_ID" : "en_US");
    const alternates = `<link rel="alternate" hreflang="id" href="${origin}${home.id}">
<link rel="alternate" hreflang="en" href="${origin}${home.en}">
<link rel="alternate" hreflang="x-default" href="${origin}${home.id}">
<meta property="og:locale:alternate" content="${tongue(other)}">
`;
    const addresses = path
        ? `<link rel="canonical" href="${origin}${path}">
${paired ? alternates : ""}<meta property="og:type" content="${paired ? "website" : "article"}">
<meta property="og:site_name" content="Gesit">
<meta property="og:url" content="${origin}${path}">
<meta property="og:title" content="${escapeHtml(title)}">
<meta property="og:description" content="${escapeHtml(description)}">
<meta property="og:image" content="${origin}${ogImage[locale]}">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="${escapeHtml(copy[locale].hero_h1)}">
<meta property="og:locale" content="${tongue(locale)}">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:title" content="${escapeHtml(title)}">
<meta name="twitter:description" content="${escapeHtml(description)}">
<meta name="twitter:image" content="${origin}${ogImage[locale]}">`
        : `<meta name="robots" content="noindex">`;
    return `<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${escapeHtml(title)}</title>
<meta name="description" content="${escapeHtml(description)}">
<meta name="theme-color" content="#0a6b4c">
${addresses}
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="apple-touch-icon" href="/apple-touch-icon.png">
<link rel="preload" href="${assets["fonts/anybody.woff2"]}" as="font" type="font/woff2" crossorigin>
<link rel="preload" href="${assets["fonts/atkinson-next.woff2"]}" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="${assets["styles/site.css"]}">
${script ? `<script type="module" src="${assets["js/main.js"]}"></script>` : ""}
${data ? structured(data) : ""}`;
};

export const brand = (locale: Locale) =>
    `<a class="brand" href="${home[locale]}">${mark}<span>Gesit</span></a>`;

export const top = (locale: Locale, c: Copy, at: string) => {
    const other: Locale = locale === "id" ? "en" : "id";
    return `<a class="skip" href="#main">${escapeHtml(c.skip_link)}</a>
<header class="top wrap">
${brand(locale)}
<nav>
<a class="wide" href="${at}#features">${escapeHtml(c.nav_features)}</a>
<a class="wide" href="${at}#use">${escapeHtml(c.nav_use)}</a>
<a class="wide" href="${at}#status">${escapeHtml(c.nav_status)}</a>
<a href="${at}#download">${escapeHtml(c.nav_dl)}</a>
<a class="lang" href="${home[other]}" hreflang="${other}" lang="${other}">${languageName[other]}</a>
</nav>
</header>`;
};

export const guideLink = (locale: Locale, guide: Guide) =>
    `<li><a href="${guidePath(locale, guide.slug)}">${escapeHtml(guide.label)}</a></li>`;

export const footer = (locale: Locale, c: Copy) => {
    const other: Locale = locale === "id" ? "en" : "id";
    return `<footer>
<div class="wrap">
<nav class="more" aria-labelledby="more">
<h2 id="more">${escapeHtml(c.more_h2)}</h2>
<p>${escapeHtml(c.more_p)}</p>
<ul>
${guides[locale].map((guide) => guideLink(locale, guide)).join("\n")}
</ul>
</nav>
<div class="foot">
<p>${escapeHtml(c.footer_by)}</p>
<p><a href="https://azvya.dev/${locale === "en" ? "en" : ""}">${escapeHtml(c.get_follow)}</a></p>
<p><a href="${home[other]}" hreflang="${other}" lang="${other}">${languageName[other]}</a></p>
</div>
</div>
</footer>`;
};

export const questions = (faq: readonly { q: string; a: string }[]) =>
    faq
        .map(
            ({ q, a }) => `<details>
<summary>${inline(q)}</summary>
<p>${inline(a)}</p>
</details>`,
        )
        .join("\n");

export const questionData = (faq: readonly { q: string; a: string }[]) => ({
    "@type": "FAQPage",
    mainEntity: faq.map(({ q, a }) => ({
        "@type": "Question",
        acceptedAnswer: { "@type": "Answer", text: a.replaceAll("`", "") },
        name: q,
    })),
});

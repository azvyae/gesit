/** What every page shares: the head, the menu, the footer and small helpers. */
import { guides } from "./guides";
import type { Guide } from "./guides/types";
import { legal, legalKeys, legalPath } from "./legal";
import { line } from "./shapes";
import {
    buyPath,
    type Copy,
    currencyOf,
    email,
    feedbackForm,
    guidePath,
    home,
    type Locale,
    languageName,
    locales,
    ogImage,
    oldSource,
    origin,
    selling,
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

/** A picture of the program in both looks. The stylesheet shows the one that fits; the other is never fetched. */
export const shot = (
    assets: Assets,
    name: string,
    alt: string,
    [width, height]: readonly [number, number],
    first = false,
) =>
    (["light", "dark"] as const)
        .map(
            (look) =>
                `<img class="in-${look}" src="${assets[`img/${name}-${look}.webp`]}" width="${width}" height="${height}" alt="${escapeHtml(alt)}"${first ? "" : ' loading="lazy"'}>`,
        )
        .join("\n");

const mark = `<svg class="mark" viewBox="22 14 92 98" width="30" height="32" aria-hidden="true"><path d="M30 26v70l18-17 13 28 13-6-13-27h25z"/><g fill="none" stroke-width="8" stroke-linecap="round"><path d="M86 34a22 22 0 0 1 0 28"/><path d="M99 22a40 40 0 0 1 0 52"/></g></svg>`;

interface Head {
    assets: Assets;
    locale: Locale;
    title: string;
    description: string;
    /** Path of the page, or nothing for a page that stays out of search. */
    path?: string;
    /** Where this page is in each language, if it is in both. */
    paired?: Record<Locale, string>;
    /** Names the share image; the home page has the one without a name. */
    slug?: string;
    /** What the share image says. */
    heading?: string;
    /** The page search should list in place of this one. */
    instead?: string;
    /** The page has an address and a share image and still stays out of search. */
    quiet?: boolean;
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
    instead,
    locale,
    paired,
    path,
    quiet = false,
    script = false,
    slug,
    title,
    heading = title,
}: Head) => {
    const other: Locale = locale === "id" ? "en" : "id";
    const tongue = (l: Locale) => (l === "id" ? "id_ID" : "en_US");
    const alternates = paired
        ? `${locales.map((l) => `<link rel="alternate" hreflang="${l}" href="${origin}${paired[l]}">`).join("\n")}
<link rel="alternate" hreflang="x-default" href="${origin}${paired.id}">
<meta property="og:locale:alternate" content="${tongue(other)}">
`
        : "";
    const image = origin + ogImage(locale, slug);
    const addresses = path
        ? `<link rel="canonical" href="${origin}${instead ?? path}">
${alternates}<meta property="og:type" content="${path === home[locale] ? "website" : "article"}">
<meta property="og:site_name" content="Gesit">
<meta property="og:url" content="${origin}${path}">
<meta property="og:title" content="${escapeHtml(title)}">
<meta property="og:description" content="${escapeHtml(description)}">
<meta property="og:image" content="${image}">
<meta property="og:image:secure_url" content="${image}">
<meta property="og:image:type" content="image/png">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="${escapeHtml(heading)}">
<meta property="og:locale" content="${tongue(locale)}">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:title" content="${escapeHtml(title)}">
<meta name="twitter:description" content="${escapeHtml(description)}">
<meta name="twitter:image" content="${image}">
<meta name="twitter:image:alt" content="${escapeHtml(heading)}">${quiet ? '\n<meta name="robots" content="noindex">' : ""}`
        : `<meta name="robots" content="noindex">`;
    return `<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${escapeHtml(title)}</title>
<meta name="description" content="${escapeHtml(description)}">
<meta name="theme-color" content="#f5fcf7" media="(prefers-color-scheme: light)">
<meta name="theme-color" content="#0d130f" media="(prefers-color-scheme: dark)">
<script src="${assets["js/theme.js"]}"></script>
${addresses}
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="apple-touch-icon" href="/apple-touch-icon.png">
<link rel="preload" href="${assets["fonts/google-sans.woff2"]}" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="${assets["styles/site.css"]}">
${script ? `<script type="module" src="${assets["js/main.js"]}"></script>` : ""}
${data ? structured(data) : ""}`;
};

export const brand = (locale: Locale) =>
    `<a class="brand" href="${home[locale]}">${mark}<span>Gesit</span></a>`;

/** Text and sign of the button that turns the page light or dark. It works with script only, so the stylesheet hides it without. */
const look = (c: Copy) =>
    `<button type="button" class="round" data-look-button data-dark="${escapeHtml(c.theme_dark)}" data-light="${escapeHtml(c.theme_light)}" aria-label="${escapeHtml(c.theme_dark)}">${line("moon")}${line("sun")}</button>`;

/** The bar at the top. `at` is where the home page's sections are, `there` this page in the other language, `told` leaves out the line that sales are closed. */
export const top = (
    locale: Locale,
    c: Copy,
    at: string,
    there: string = home[locale === "id" ? "en" : "id"],
    told: boolean = selling,
) => {
    const other: Locale = locale === "id" ? "en" : "id";
    const buy = buyPath[locale][currencyOf[locale]];
    const links = [
        [`${at}#features`, c.nav_features],
        [`${at}#apps`, c.nav_apps],
        [`${at}#use`, c.nav_use],
        ["#guides", c.nav_guides],
        [`${at}#download`, c.nav_dl],
    ]
        .map(([url, name = ""]) => `<a href="${url}">${escapeHtml(name)}</a>`)
        .join("\n");
    return `<a class="skip" href="#main">${escapeHtml(c.skip_link)}</a>
<header class="top">
${brand(locale)}
<nav class="links" aria-label="${escapeHtml(c.nav_menu)}">
${links}
</nav>
<div class="side">
${look(c)}
<a class="round lang" href="${there}" hreflang="${other}" lang="${other}" aria-label="${escapeHtml(c.nav_lang)}">${other.toUpperCase()}</a>
${selling ? `<a class="button ink" href="${buy}">${escapeHtml(c.nav_buy)}</a>\n` : ""}<details class="menu">
<summary>${escapeHtml(c.nav_menu)}</summary>
<nav aria-label="${escapeHtml(c.nav_menu)}">
${links}
</nav>
</details>
</div>
</header>${told ? "" : `\n<p class="closed">${escapeHtml(c.closed_bar)}</p>`}`;
};

export const guideLink = (locale: Locale, guide: Guide) =>
    `<li><a href="${guidePath(locale, guide.slug)}">${escapeHtml(guide.label)}</a></li>`;

const column = (title: string, links: readonly (readonly [string, string])[]) =>
    `<div>
<h2>${escapeHtml(title)}</h2>
<ul>
${links.map(([name, url]) => `<li><a href="${url}">${escapeHtml(name)}</a></li>`).join("\n")}
</ul>
</div>`;

export const footer = (
    locale: Locale,
    c: Copy,
    there: string = home[locale === "id" ? "en" : "id"],
) => {
    const other: Locale = locale === "id" ? "en" : "id";
    const at = home[locale];
    const site = `https://azvya.dev/${locale === "en" ? "en" : ""}`;
    return `<footer>
<div class="wrap">
<div class="columns">
<div class="about">
${brand(locale)}
<p>${escapeHtml(c.foot_about)}</p>
<p><a class="button tonal" href="https://pingpolls.com/p/${feedbackForm}" data-feedback="${escapeHtml(c.foot_feedback)}" data-form="${feedbackForm}" data-close="${escapeHtml(c.foot_close)}" data-wait="${escapeHtml(c.foot_wait)}" data-tab="${escapeHtml(c.foot_tab)}">${escapeHtml(c.foot_feedback)}</a></p>
</div>
${column(c.foot_product, [
    [c.nav_features, `${at}#features`],
    [c.nav_apps, `${at}#apps`],
    [c.nav_use, `${at}#use`],
    ...(selling
        ? [[c.nav_pay, buyPath[locale][currencyOf[locale]]] as const]
        : []),
    [c.nav_dl, `${at}#download`],
    [c.foot_releases, "/download/notes.txt"],
])}
${column(
    c.foot_legal,
    legalKeys.map(
        (key) => [legal[locale][key].label, legalPath(locale, key)] as const,
    ),
)}
${column(c.foot_contact, [
    [email, `mailto:${email}?subject=Gesit`],
    ["azvya.dev", site],
    [c.foot_old, oldSource],
])}
</div>
<nav class="more" id="guides" aria-labelledby="more">
<h2 id="more">${escapeHtml(c.more_h2)}</h2>
<ul>
${guides[locale].map((guide) => guideLink(locale, guide)).join("\n")}
</ul>
</nav>
<div class="foot">
<p>${escapeHtml(c.foot_love).replace("{love}", `<span role="img" aria-label="${escapeHtml(c.foot_love_word)}">\u2764\ufe0f</span>`)} <a href="${site}">Azvya</a></p>
<p>\u00a9 2026 Azvya.dev</p>
<p><a href="${there}" hreflang="${other}" lang="${other}">${languageName[other]}</a></p>
</div>
</div>
</footer>`;
};

interface Question {
    q: string;
    a: string;
    /** A page that says more, named at the end of the answer. */
    link?: { text: string; url: string };
}

export const questions = (faq: readonly Question[]) =>
    faq
        .map(
            ({ q, a, link }) => `<details>
<summary>${inline(q)}${line("down")}</summary>
<p>${inline(a)}${link ? ` <a href="${link.url}">${escapeHtml(link.text)}</a>` : ""}</p>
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

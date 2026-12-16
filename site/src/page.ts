import {
    type Copy,
    copy,
    email,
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
const inline = (text: string) =>
    escapeHtml(text).replace(/`([^`]+)`/g, "<code>$1</code>");

const pointer = `<svg viewBox="0 0 48 70" width="48" height="70" aria-hidden="true"><path d="M4 4v56l14.4-13.6L28.8 69l10.4-4.8L28.8 42.4H49z" transform="scale(.94)"/></svg>`;

const mark = `<svg class="mark" viewBox="22 14 92 98" width="34" height="36" aria-hidden="true"><path d="M30 26v70l18-17 13 28 13-6-13-27h25z"/><g fill="none" stroke-width="8" stroke-linecap="round"><path d="M86 34a22 22 0 0 1 0 28"/><path d="M99 22a40 40 0 0 1 0 52"/></g></svg>`;

interface Head {
    assets: Assets;
    locale: Locale;
    title: string;
    description: string;
    indexed: boolean;
}

const head = ({ assets, locale, title, description, indexed }: Head) => {
    const url = origin + home[locale];
    const image = origin + ogImage[locale];
    const other: Locale = locale === "id" ? "en" : "id";
    const addresses = indexed
        ? `<link rel="canonical" href="${url}">
<link rel="alternate" hreflang="id" href="${origin}${home.id}">
<link rel="alternate" hreflang="en" href="${origin}${home.en}">
<link rel="alternate" hreflang="x-default" href="${origin}${home.id}">
<meta property="og:type" content="website">
<meta property="og:site_name" content="Gesit">
<meta property="og:url" content="${url}">
<meta property="og:title" content="${escapeHtml(title)}">
<meta property="og:description" content="${escapeHtml(description)}">
<meta property="og:image" content="${image}">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="${escapeHtml(copy[locale].hero_h1)}">
<meta property="og:locale" content="${locale === "id" ? "id_ID" : "en_US"}">
<meta property="og:locale:alternate" content="${other === "id" ? "id_ID" : "en_US"}">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:title" content="${escapeHtml(title)}">
<meta name="twitter:description" content="${escapeHtml(description)}">
<meta name="twitter:image" content="${image}">`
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
<link rel="stylesheet" href="${assets["styles/site.css"]}">`;
};

/** One square of the court. 5 and 6 become buttons once the script runs. */
const square = (
    c: Copy,
    n: 1 | 2 | 3 | 4 | 5 | 6 | 7,
) => `<li class="square s${n}" data-square="${n}">
<span class="num" aria-hidden="true">${n}</span>
<h3>${inline(c[`how_${n}_t`])}</h3>
<p>${inline(c[`how_${n}_p`])}</p>
</li>`;

const words = (sentence: string) =>
    sentence
        .split(" ")
        .map((word) => `<span>${escapeHtml(word)}</span>`)
        .join(" ");

const list = (items: readonly string[]) =>
    items.map((item) => `<li>${inline(item)}</li>`).join("\n");

const repoUrl = "https://github.com/azvyae/gesit";

/** The files of the latest release, under the names the release workflow gives them. */
const downloads = [
    { files: ["gesit-windows-x64.exe"], key: "win" },
    { files: ["gesit-macos-arm64.dmg"], key: "mac" },
    {
        files: [
            "gesit-linux-x64.deb",
            "gesit-linux-x64.rpm",
            "gesit-linux-x64.AppImage",
        ],
        key: "linux",
    },
] as const;

const download = (
    c: Copy,
    { files, key }: (typeof downloads)[number],
) => `<article>
<h3>${escapeHtml(c[`dl_${key}_h3`])}</h3>
<p class="req">${escapeHtml(c[`dl_${key}_req`])}</p>
<ul class="files">
${files
    .map(
        (file) =>
            `<li><a class="button" href="${repoUrl}/releases/latest/download/${file}">${escapeHtml(c.dl_btn)} .${file.split(".").pop()}</a></li>`,
    )
    .join("\n")}
</ul>
<p>${inline(c[`dl_${key}_p`])}</p>
<p class="note">${inline(c[`dl_${key}_note`])}</p>
</article>`;

export const renderHome = (locale: Locale, assets: Assets) => {
    const c = copy[locale];
    const other: Locale = locale === "id" ? "en" : "id";
    const mail = `mailto:${email}?subject=Gesit`;
    const needs = [
        [c.needs_1_t, c.needs_1_p],
        [c.needs_2_t, c.needs_2_p],
        [c.needs_3_t, c.needs_3_p],
        [c.needs_4_t, c.needs_4_p],
    ] as const;
    return `<!doctype html>
<html lang="${locale}">
<head>
${head({ assets, description: c.meta_description, indexed: true, locale, title: c.meta_title })}
<script type="module" src="${assets["js/court.js"]}"></script>
</head>
<body>
<a class="skip" href="#main">${escapeHtml(c.skip_link)}</a>
<header class="top wrap">
<a class="brand" href="${home[locale]}">${mark}<span>Gesit</span></a>
<nav>
<a class="wide" href="#how">${escapeHtml(c.nav_how)}</a>
<a class="wide" href="#needs">${escapeHtml(c.nav_needs)}</a>
<a class="wide" href="#status">${escapeHtml(c.nav_status)}</a>
<a href="#download">${escapeHtml(c.nav_dl)}</a>
<a class="lang" href="${home[other]}" hreflang="${other}" lang="${other}">${languageName[other]}</a>
</nav>
</header>
<main id="main">
<section class="hero wrap">
<h1>${escapeHtml(c.hero_h1)}</h1>
<div class="intro">
<p class="lead">${inline(c.hero_lead)}</p>
<p class="actions"><a class="button" href="#download">${escapeHtml(c.hero_cta_dl)}</a>
<a class="plain" href="#needs">${escapeHtml(c.hero_cta_needs)}</a></p>
</div>
</section>
<section class="how wrap" id="how">
<div class="how-head">
<h2>${escapeHtml(c.how_h2)}</h2>
<p class="said"><span class="orb" aria-hidden="true"></span><q>${words(c.how_request)}</q></p>
</div>
<div class="court" data-court>
<ol>
${([1, 2, 3, 4, 5, 6, 7] as const).map((n) => square(c, n)).join("\n")}
</ol>
<div class="token" data-token>${pointer}</div>
</div>
<p class="note">${escapeHtml(c.how_note)}</p>
</section>
<section class="ask" id="ask">
<div class="wrap">
<h2>${escapeHtml(c.ask_h2)}</h2>
<div class="ask-body">
<figure>
<img src="${assets["img/bar.webp"]}" width="900" height="350" alt="${escapeHtml(c.ask_alt)}" loading="lazy">
<figcaption>${escapeHtml(c.ask_caption)}</figcaption>
</figure>
<p class="big">${inline(c.ask_p)}</p>
</div>
<ul class="controls">
${list([c.ctl_1, c.ctl_2, c.ctl_3])}
</ul>
</div>
</section>
<section class="data" id="data">
<h2 class="wrap">${escapeHtml(c.data_h2)}</h2>
<div class="halves">
<div class="half stay">
<h3>${escapeHtml(c.stay_h3)}</h3>
<ul>
${list([c.stay_1, c.stay_2, c.stay_3, c.stay_4])}
</ul>
</div>
<div class="half leave">
<h3>${escapeHtml(c.leave_h3)}</h3>
<ul>
${list([c.leave_1, c.leave_2, c.leave_3, c.leave_4, c.leave_5])}
</ul>
<p>${inline(c.leave_note)}</p>
</div>
</div>
</section>
<section class="needs wrap" id="needs">
<h2>${escapeHtml(c.needs_h2)}</h2>
<dl>
${needs.map(([term, text]) => `<div><dt>${escapeHtml(term)}</dt><dd>${inline(text)}</dd></div>`).join("\n")}
</dl>
</section>
<section class="dl" id="download">
<div class="wrap">
<h2>${escapeHtml(c.dl_h2)}</h2>
<p class="big">${inline(c.dl_p)}</p>
<div class="dl-grid">
${downloads.map((system) => download(c, system)).join("\n")}
</div>
<p class="sums">${inline(c.dl_sums)} <a class="plain" href="${repoUrl}/releases/latest">${escapeHtml(c.dl_all)}</a></p>
<p class="sums">${inline(c.dl_src_p)} <a class="plain" href="${repoUrl}">${escapeHtml(c.dl_src_btn)}</a></p>
</div>
</section>
<section class="status" id="status">
<div class="wrap">
<div class="status-head">
<h2>${escapeHtml(c.status_h2)}</h2>
<p class="big">${inline(c.status_p)}</p>
<p>${inline(c.dl_status_note)}</p>
</div>
<div class="runs">
<div class="ran">
<h3>${escapeHtml(c.ran_h3)}</h3>
<ul>
${list([c.ran_1, c.ran_2, c.ran_3, c.ran_4])}
</ul>
</div>
<div class="not">
<h3>${escapeHtml(c.not_h3)}</h3>
<ul>
${list([c.not_1, c.not_2, c.not_3])}
</ul>
</div>
</div>
</div>
</section>
<section class="get" id="contact">
<div class="dome">
<p class="lead">${inline(c.dl_contact)}</p>
<p><a class="button" href="${mail}">${escapeHtml(c.get_cta)}</a></p>
<p><a class="plain" href="https://azvya.dev/${locale === "en" ? "en" : ""}">${escapeHtml(c.get_follow)}</a></p>
</div>
</section>
</main>
<footer class="wrap">
<p>${escapeHtml(c.footer_by)}</p>
<p><a href="${home[other]}" hreflang="${other}" lang="${other}">${languageName[other]}</a></p>
</footer>
</body>
</html>
`;
};

export const renderNotFound = (locale: Locale, assets: Assets) => {
    const c = copy[locale];
    return `<!doctype html>
<html lang="${locale}">
<head>
${head({ assets, description: c.nf_p, indexed: false, locale, title: `${c.nf_title} · Gesit` })}
</head>
<body>
<header class="top wrap"><a class="brand" href="${home[locale]}">${mark}<span>Gesit</span></a></header>
<main class="lost wrap" id="main">
<p class="lost-squares" aria-hidden="true"><span>4</span><span></span><span>4</span></p>
<h1>${escapeHtml(c.nf_title)}</h1>
<p class="lead">${escapeHtml(c.nf_p)}</p>
<p><a class="button" href="${home[locale]}">${escapeHtml(c.nf_link)}</a></p>
</main>
</body>
</html>
`;
};

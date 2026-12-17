import { seconds } from "../video/src/script";
import { apps, joke } from "./apps";
import { demo } from "./demos";
import { icon, icons } from "./icons";
import {
    type Assets,
    brand,
    escapeHtml,
    footer,
    head,
    inline,
    list,
    pointer,
    questionData,
    questions,
    top,
    words,
} from "./shell";
import {
    type Copy,
    cloud,
    copy,
    further,
    guidePath,
    home,
    kofi,
    type Locale,
    media,
    origin,
    packs,
    repo,
    video,
} from "./site";

/** One square of the court. 5 and 6 become buttons once the script runs. */
const square = (
    c: Copy,
    n: 1 | 2 | 3 | 4 | 5 | 6 | 7,
) => `<li class="square s${n}" data-square="${n}">
<span class="num" aria-hidden="true">${n}</span>
<h3>${inline(c[`how_${n}_t`])}</h3>
<p>${inline(c[`how_${n}_p`])}</p>
</li>`;

/** The files of the latest release, under the names the release workflow gives them. */
const downloads = [
    { files: ["gesit-windows-x64.exe"], key: "win", logo: "windows" },
    { files: ["gesit-macos-arm64.dmg"], key: "mac", logo: "apple" },
    {
        files: [
            "gesit-linux-x64.deb",
            "gesit-linux-x64.rpm",
            "gesit-linux-x64.AppImage",
        ],
        key: "linux",
        logo: "linux",
    },
] as const;

const fileUrl = (file: string) => `${repo}/releases/latest/download/${file}`;
const ending = (file: string) => `.${file.split(".").pop()}`;

/** What the download button of the hero works with, in the page and in the browser. */
export const heroDownloads = (c: Copy) => ({
    all: "#download",
    systems: downloads.map(({ files, key, logo }) => ({
        files: files.map((file) => ({
            // Firefox on Fedora says so; other systems give no hint.
            ...(file.endsWith(".rpm") ? { best: "Fedora" } : {}),
            href: fileUrl(file),
            label: ending(file),
        })),
        icon: icons[logo],
        key: key === "win" ? ("windows" as const) : key,
        name: c[`dl_${key}_h3`],
    })),
    text: {
        any: c.hero_cta_dl,
        mine: c.hero_dl_mine,
        other: c.hero_dl_other,
        phone: c.hero_dl_phone,
    },
});
export type HeroDownloads = ReturnType<typeof heroDownloads>;

const download = (
    c: Copy,
    { files, key, logo }: (typeof downloads)[number],
) => `<article>
<h3>${icon(logo)}${escapeHtml(c[`dl_${key}_h3`])}</h3>
<p class="req">${escapeHtml(c[`dl_${key}_req`])}</p>
<ul class="files">
${files
    .map(
        (file) =>
            `<li><a class="button" href="${fileUrl(file)}">${icon(logo)}<span>${escapeHtml(c.dl_btn)} ${ending(file)}</span></a></li>`,
    )
    .join("\n")}
</ul>
<p>${inline(c[`dl_${key}_p`])}</p>
<p class="note">${inline(c[`dl_${key}_note`])}</p>
</article>`;

const readOn = (locale: Locale, slug: string, text: string) =>
    `<p class="actions"><a class="plain" href="${guidePath(locale, slug)}">${escapeHtml(text)}</a></p>`;

/** One of the five promises: what hurts, the way out, and a picture of it. */
const feature = (
    c: Copy,
    n: 1 | 2 | 3 | 4 | 5,
    kind: "chore" | "ask" | "local" | "browser" | "assist",
    { extra = "", more = "" } = {},
) => `<section class="feature f${n}" id="feature-${n}">
<div class="wrap">
<div class="tell">
<h2>${escapeHtml(c[`f${n}_h2`])}</h2>
<p>${inline(c[`f${n}_p1`])}</p>
<p>${inline(c[`f${n}_p2`])}</p>
<div class="way">
<h3>${escapeHtml(c.way)}</h3>
<p>${inline(c[`f${n}_way1`])}</p>
<p>${inline(c[`f${n}_way2`])}</p>
</div>
${more}
</div>
${demo(kind, c)}
${extra}
</div>
</section>`;

const purposes = (
    locale: Locale,
    c: Copy,
) => `<section class="needs wrap" id="for">
<h2>${escapeHtml(c.for_h2)}</h2>
<dl>
${([1, 2, 3] as const).map((n) => `<div><dt>${escapeHtml(c[`for_${n}_t`])}</dt><dd>${inline(c[`for_${n}_p`])}</dd></div>`).join("\n")}
</dl>
${readOn(locale, further[locale].handsFree, c.for_link)}
</section>`;

const memory = (c: Copy) => `<section class="needs lined" id="memory">
<div class="wrap">
<h2>${escapeHtml(c.mem_h2)}</h2>
<dl>
${([1, 2, 3] as const).map((n) => `<div><dt>${escapeHtml(c[`mem_${n}_t`])}</dt><dd>${inline(c[`mem_${n}_p`])}</dd></div>`).join("\n")}
</dl>
</div>
</section>`;

/** Two smaller promises side by side, each with its picture. */
const pair = (c: Copy) => `<section class="more-to-see" id="short-and-long">
<div class="wrap">
<h2>${escapeHtml(c.pair_h2)}</h2>
<div class="pair">
${(["fast", "write"] as const)
    .map(
        (kind) => `<div>
<h3>${escapeHtml(c[`${kind}_t`])}</h3>
<p>${inline(c[`${kind}_p`])}</p>
${demo(kind, c)}
</div>`,
    )
    .join("\n")}
</div>
</div>
</section>`;

/** What Gesit costs: nothing, or credits for who wants the quick decisions too. */
const payQuestions = (locale: Locale, c: Copy) =>
    ([9, 10, 11, 12] as const).map((n) => ({
        a: c[`faq_${n}_a`],
        link: {
            9: undefined,
            10: { text: c.faq_10_link, url: cloud[locale].terms },
            11: { text: c.faq_11_link, url: cloud[locale].refund },
            12: undefined,
        }[n],
        q: c[`faq_${n}_q`],
    }));

const pricing = (
    locale: Locale,
    c: Copy,
) => `<section class="pricing" id="pricing">
<div class="wrap">
<h2>${escapeHtml(c.pay_h2)}</h2>
<p class="big">${inline(c.pay_p)}</p>
<div class="plans">
<div>
<h3>${escapeHtml(c.pay_free_t)}</h3>
<p class="price">${escapeHtml(c.pay_free_price)}</p>
<ul>
${list([c.pay_free_1, c.pay_free_2, c.pay_free_3, c.pay_free_4])}
</ul>
<p class="actions"><a class="button" href="#download">${escapeHtml(c.hero_cta_dl)}</a></p>
</div>
<div>
<h3>${escapeHtml(c.pay_cloud_t)} <small>${escapeHtml(c.pay_soon)}</small></h3>
<ul class="packs">
${packs[locale].map(({ holds, price }) => `<li><b>${escapeHtml(price)}</b>${holds.map((line) => `<span>${escapeHtml(line)}</span>`).join("")}</li>`).join("\n")}
</ul>
<ul>
${list([c.pay_cloud_1, c.pay_cloud_2, c.pay_cloud_3, c.pay_cloud_4])}
</ul>
<p class="where">${escapeHtml(c.pay_where)}</p>
<p class="actions"><a class="button" href="${cloud[locale].pricing}">${escapeHtml(c.pay_buy)}</a></p>
</div>
</div>
<p class="note">${escapeHtml(c.pay_note)}</p>
<div class="pair">
<div>
<h3>${escapeHtml(c.dec_t)}</h3>
<p>${inline(c.dec_p1)}</p>
<p>${inline(c.dec_p2)}</p>
</div>
<div>${demo("decide", c)}</div>
</div>
<div class="answers-list">
${questions(payQuestions(locale, c))}
</div>
</div>
</section>`;

export const renderHome = (
    locale: Locale,
    assets: Assets,
    writeDownloads: (props: HeroDownloads) => string,
) => {
    const c = copy[locale];
    const files = heroDownloads(c);
    const needs = [
        [c.needs_1_t, c.needs_1_p],
        [c.needs_2_t, c.needs_2_p],
        [c.needs_3_t, c.needs_3_p],
    ] as const;
    const faq = ([1, 13, 7, 2, 8, 3, 4, 5, 6] as const).map((n) => ({
        a: c[`faq_${n}_a`],
        q: c[`faq_${n}_q`],
    }));
    const clip = video[locale];
    const film = `${media}/${clip.file}`;
    const poster = assets[`img/poster-${locale}.webp`];
    const data = [
        {
            "@type": "SoftwareApplication",
            applicationCategory: "UtilitiesApplication",
            author: { "@type": "Person", name: "Azvya Erstevan" },
            description: c.meta_description,
            downloadUrl: `${origin}${home[locale]}#download`,
            license: "https://opensource.org/license/mit",
            name: "Gesit",
            offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
            operatingSystem: "Windows 10, Windows 11, macOS 13, Linux",
            url: `${origin}${home[locale]}`,
        },
        {
            "@type": "VideoObject",
            contentUrl: origin + film,
            description: c.vid_p,
            duration: `PT${Math.round(seconds(locale))}S`,
            inLanguage: locale,
            name: c.vid_h2,
            thumbnailUrl: `${origin}${poster}`,
            uploadDate: `${clip.uploaded}T00:00:00+07:00`,
        },
        questionData([...faq, ...payQuestions(locale, c)]),
    ];
    return `<!doctype html>
<html lang="${locale}">
<head>
${head({ assets, data, description: c.meta_description, heading: c.hero_h1, locale, paired: home, path: home[locale], script: true, title: c.meta_title })}
</head>
<body>
${top(locale, c, "")}
<main id="main">
<section class="hero wrap">
<div>
<h1>${escapeHtml(c.hero_h1)}</h1>
<p class="lead">${inline(c.hero_lead)}</p>
<div class="get-it" data-downloads="${escapeHtml(JSON.stringify(files))}">${writeDownloads(files)}</div>
<p class="actions"><a class="plain" href="${repo}">${icon("github")}<span>${escapeHtml(c.hero_code)}</span></a>
<a class="plain" href="#video">${escapeHtml(c.hero_cta_video)}</a></p>
<p class="small">${escapeHtml(c.hero_note)}</p>
</div>
${demo("order", c)}
</section>
${joke(c)}
<section class="pain">
<div class="wrap" data-pain>
<p>${words(c.pain_1)}</p>
<p>${words(c.pain_2)}</p>
</div>
</section>
<section class="film" id="video">
<div class="wrap">
<div class="film-head">
<h2>${escapeHtml(c.vid_h2)}</h2>
<p class="big">${inline(c.vid_p)}</p>
</div>
<div class="player" data-film data-on="${escapeHtml(c.vid_sound_on)}" data-off="${escapeHtml(c.vid_sound_off)}" data-play="${escapeHtml(c.vid_play)}" data-pause="${escapeHtml(c.vid_pause)}">
<video controls playsinline preload="none" width="1920" height="1080" poster="${poster}">
<source src="${film}" type="video/mp4">
<track kind="captions" src="/captions-${locale}.vtt" srclang="${locale}" label="${locale === "id" ? "Bahasa Indonesia" : "English"}">
<a href="${film}">${escapeHtml(c.vid_fallback)}</a>
</video>
</div>
<p class="note">${escapeHtml(c.vid_note)}</p>
</div>
</section>
${purposes(locale, c)}
<div id="features">
${feature(c, 1, "chore")}
${feature(c, 2, "ask", {
    extra: `<figure class="real">
<img src="${assets["img/bar.webp"]}" width="900" height="350" alt="${escapeHtml(c.ask_alt)}" loading="lazy">
<figcaption>${escapeHtml(c.ask_caption)}</figcaption>
</figure>
<ul class="controls">
${list([c.ctl_1, c.ctl_2, c.ctl_3])}
</ul>`,
})}
${feature(c, 3, "local")}
${feature(c, 4, "browser", { more: readOn(locale, further[locale].browser, c.f4_link) })}
${feature(c, 5, "assist", { more: readOn(locale, further[locale].assist, c.f5_link) })}
${pair(c)}
${memory(c)}
</div>
${apps(locale, c)}
${pricing(locale, c)}
<section class="use wrap" id="use">
<h2>${escapeHtml(c.use_h2)}</h2>
<ol>
${([1, 2, 3] as const)
    .map(
        (n) => `<li>
<h3>${escapeHtml(c[`use_${n}_t`])}</h3>
<p>${inline(c[`use_${n}_p`])}</p>
</li>`,
    )
    .join("\n")}
</ol>
<p class="big">${inline(c.use_tip)}</p>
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
<section class="data" id="data">
<h2 class="wrap">${escapeHtml(c.data_h2)}</h2>
<div class="halves">
<div class="half stay">
<h3>${escapeHtml(c.stay_h3)}</h3>
<ul>
${list([c.stay_1, c.stay_2, c.stay_3, c.stay_4, c.stay_5])}
</ul>
</div>
<div class="half leave">
<h3>${escapeHtml(c.leave_h3)}</h3>
<ul>
${list([c.leave_1, c.leave_2, c.leave_3, c.leave_4, c.leave_5, c.leave_6])}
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
<p class="sums">${inline(c.dl_sums)} <a class="plain" href="${repo}/releases/latest">${escapeHtml(c.dl_all)}</a></p>
<p class="sums">${inline(c.dl_src_p)} <a class="plain" href="${repo}">${escapeHtml(c.dl_src_btn)}</a></p>
</div>
</section>
<section class="status" id="status">
<div class="wrap">
<div class="status-head">
<h2>${escapeHtml(c.status_h2)}</h2>
<p class="big">${inline(c.status_p)}</p>
</div>
<div class="runs">
<div class="ran">
<h3>${escapeHtml(c.ran_h3)}</h3>
<ul>
${list([c.ran_1, c.ran_2, c.ran_3, c.ran_4, c.ran_5])}
</ul>
</div>
<div class="not">
<h3>${escapeHtml(c.not_h3)}</h3>
<ul>
${list([c.not_6, c.not_8, c.not_7, c.not_5, c.not_2, c.not_9, c.not_1, c.not_3, c.not_4])}
</ul>
</div>
</div>
</div>
</section>
<section class="faq" id="faq">
<div class="wrap">
<h2>${escapeHtml(c.faq_h2)}</h2>
<div class="answers-list">
${questions(faq)}
</div>
</div>
</section>
<section class="get" id="open-source">
<div class="dome">
<h2>${escapeHtml(c.oss_h2)}</h2>
<p class="lead">${inline(c.oss_p)}</p>
<p class="actions"><a class="button kofi" href="${kofi}">${icon("kofi")}<span>${escapeHtml(c.oss_kofi)}</span></a>
<a class="button" href="${repo}">${icon("github")}<span>${escapeHtml(c.oss_code)}</span></a></p>
</div>
</section>
</main>
${footer(locale, c)}
</body>
</html>
`;
};

export const renderNotFound = (locale: Locale, assets: Assets) => {
    const c = copy[locale];
    return `<!doctype html>
<html lang="${locale}">
<head>
${head({ assets, description: c.nf_p, locale, title: `${c.nf_title} · Gesit` })}
</head>
<body>
<header class="top"><div class="float">${brand(locale)}</div></header>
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

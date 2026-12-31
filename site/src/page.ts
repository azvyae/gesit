import { apps, joke } from "./apps";
import { offers } from "./buy";
import { demo } from "./demos";
import { film, filmData } from "./film";
import { icon, icons } from "./icons";
import { face, flower, line } from "./shapes";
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
    shot,
    top,
    words,
} from "./shell";
import {
    buyPath,
    type Copy,
    copy,
    currencyOf,
    further,
    guidePath,
    home,
    type Locale,
    oldSource,
    origin,
    payments,
    productHunt,
    selling,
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

/** The files of the latest release, under the names the release uploads. `worker.ts` serves them. */
const downloads = [
    {
        files: [
            "gesit-linux-x64.deb",
            "gesit-linux-x64.rpm",
            "gesit-linux-x64.AppImage",
        ],
        key: "linux",
        logo: "linux",
    },
    { files: ["gesit-windows-x64.exe"], key: "win", logo: "windows" },
    { files: ["gesit-macos-arm64.dmg"], key: "mac", logo: "apple" },
] as const;

const fileUrl = (file: string) => `/download/${file}`;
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
) => `<article class="on-${key}">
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
    `<p class="actions"><a class="plain" href="${guidePath(locale, slug)}">${escapeHtml(text)}${line("arrow")}</a></p>`;

/** One of the five promises: what hurts, the way out, and a picture of it. */
const feature = (
    c: Copy,
    n: 1 | 2 | 3 | 4 | 5,
    picture: string,
    { block = "", extra = "", more = "" } = {},
) => `<section class="feature f${n}${block ? ` block ${block}` : " wrap"}" id="feature-${n}">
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
<div class="see">
${picture}
</div>
${extra}
</section>`;

const terms = (
    rows: readonly (readonly [string, string])[],
) => `<dl class="stack">
${rows.map(([term, text]) => `<div><dt>${escapeHtml(term)}</dt><dd>${inline(text)}</dd></div>`).join("\n")}
</dl>`;

/** The program as it is: its window, and the bar with the words it hears. */
const pictures = (
    c: Copy,
    assets: Assets,
) => `<section class="look block" id="look">
<div class="look-head">
<h2>${escapeHtml(c.look_h2)}</h2>
<p class="big">${escapeHtml(c.look_p)}</p>
</div>
<div class="stage">
<div class="window">
${shot(assets, "app", c.look_alt, [920, 377])}
</div>
<div class="on-top">
${shot(assets, "bar-hears", c.look_bar_alt, [1020, 100])}
</div>
</div>
</section>`;

const purposes = (
    locale: Locale,
    c: Copy,
) => `<section class="needs wrap" id="for">
<h2>${escapeHtml(c.for_h2)}</h2>
${terms([
    [c.for_1_t, c.for_1_p],
    [c.for_2_t, c.for_2_p],
    [c.for_3_t, c.for_3_p],
])}
${readOn(locale, further[locale].handsFree, c.for_link)}
</section>`;

const memory = (
    c: Copy,
    assets: Assets,
) => `<section class="memory block" id="memory">
<h2>${escapeHtml(c.mem_h2)}</h2>
<div class="shot">
${shot(assets, "memory", c.mem_alt, [694, 388])}
</div>
<dl>
${([1, 2, 3] as const).map((n) => `<div><dt>${escapeHtml(c[`mem_${n}_t`])}</dt><dd>${inline(c[`mem_${n}_p`])}</dd></div>`).join("\n")}
</dl>
</section>`;

/** Two smaller promises side by side, each with its picture. */
const pair = (
    c: Copy,
) => `<section class="more-to-see wrap" id="short-and-long">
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
</section>`;

/** What Gesit costs in the money of this language. The other price is on the page where it is bought. */
const pricing = (locale: Locale, c: Copy) => {
    const mine = currencyOf[locale];
    const other = mine === "idr" ? "usd" : "idr";
    return `<section class="pricing block" id="pricing">
${flower("behind")}
<div>
<h2>${escapeHtml(c.pay_h2)}</h2>
<p class="price">${payments[mine].price}</p>
</div>
<div>
<p class="big">${inline(c.pay_p)}</p>
<ul class="ticks">
${list([c.pay_1, c.pay_2, c.pay_3, c.pay_4])}
</ul>
<p class="actions"><a class="button ink large" href="${buyPath[locale][mine]}">${escapeHtml(c.pay_btn)}</a>
<a class="button quiet large" href="${buyPath[locale][other]}">${escapeHtml(c.pay_other.replace("{other}", c[`money_${other}`]))}</a></p>
</div>
</section>`;
};

export const renderHome = (
    locale: Locale,
    assets: Assets,
    writeDownloads: (props: HeroDownloads) => string,
) => {
    const c = copy[locale];
    const files = heroDownloads(c);
    const { price } = payments[currencyOf[locale]];
    const buy = buyPath[locale][currencyOf[locale]];
    const asked = (
        [
            ...(selling ? ([1] as const) : []),
            10,
            2,
            13,
            7,
            12,
            14,
            8,
            3,
            4,
            5,
            6,
            9,
        ] as const
    ).map((n) => ({
        a: c[`faq_${n}_a`].replace("{price}", price),
        q: c[`faq_${n}_q`],
    }));
    const faq = asked.toSpliced(4, 0, { a: c.tested_a, q: c.tested_q });
    const data = [
        {
            "@type": "SoftwareApplication",
            applicationCategory: "UtilitiesApplication",
            author: { "@type": "Person", name: "Azvya Erstevan" },
            description: c.meta_description,
            downloadUrl: `${origin}${home[locale]}#download`,
            name: "Gesit",
            ...(selling ? { offers: offers(locale) } : {}),
            operatingSystem: "Windows 10, Windows 11, macOS 13, Linux",
            url: `${origin}${home[locale]}`,
        },
        filmData(locale, assets),
        questionData(faq),
    ];
    return `<!doctype html>
<html lang="${locale}">
<head>
${head({ assets, data, description: c.meta_description, heading: c.hero_h1, locale, paired: home, path: home[locale], script: true, title: c.meta_title })}
</head>
<body>
${top(locale, c, "")}
<main id="main">
<section class="hero block">
${flower("behind")}
<div class="say">
<h1>${escapeHtml(c.hero_h1)}</h1>
<p class="lead">${inline(c.hero_lead)}</p>
<div class="ways">
<div class="get-it" data-downloads="${escapeHtml(JSON.stringify(files))}">${writeDownloads(files)}</div>
${selling ? `<a class="button quiet large" href="${buy}">${escapeHtml(c.hero_buy.replace("{price}", price))}</a>\n` : ""}</div>
<p class="small">${escapeHtml(selling ? c.hero_note : c.closed_note)}</p>
</div>
${demo("say", c)}
</section>
${film(locale, assets)}
${joke(c)}
<section class="pain wrap" data-pain>
<p>${words(c.pain_1)}</p>
<p>${words(c.pain_2)}</p>
</section>
${pictures(c, assets)}
<div id="features">
${feature(c, 1, demo("chore", c))}
${feature(c, 2, demo("ask", c), {
    block: "sun",
    extra: `<figure class="real">
${shot(assets, "bar-asks", c.ask_alt, [1100, 138])}
<figcaption>${escapeHtml(c.ask_caption)}</figcaption>
</figure>
<ul class="controls">
${list([c.ctl_1, c.ctl_2, c.ctl_3])}
</ul>`,
})}
${feature(c, 3, demo("local", c))}
${feature(c, 4, demo("browser", c), { more: readOn(locale, further[locale].browser, c.f4_link) })}
${feature(
    c,
    5,
    `<div class="panel">
${shot(assets, "assist", c.assist_alt, [440, 680])}
</div>`,
    {
        block: "azure",
        more: readOn(locale, further[locale].assist, c.f5_link),
    },
)}
${pair(c)}
${memory(c, assets)}
</div>
${apps(locale, c)}
${purposes(locale, c)}
<section class="how wrap" id="how">
<div class="how-head">
<h2>${escapeHtml(c.how_h2)}</h2>
<p class="said">${face("hears")}<q>${words(c.how_request)}</q></p>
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
<div class="half licence">
<h3>${escapeHtml(c.lic_h3)}</h3>
<p>${escapeHtml(c.lic_p)}</p>
</div>
</div>
</section>
<section class="use wrap" id="use">
<h2>${escapeHtml(c.use_h2)}</h2>
<ol>
${([1, 2, 3, 4, 5] as const)
    .map(
        (n) => `<li>
<h3>${escapeHtml(c[`use_${n}_t`])}</h3>
<p>${inline(c[`use_${n}_p`])}</p>
</li>`,
    )
    .join("\n")}
</ol>
<p class="note">${inline(c.use_tip)}</p>
</section>
${selling ? `${pricing(locale, c)}\n` : ""}<section class="dl wrap" id="download">
<div class="dl-head">
<h2>${escapeHtml(c.dl_h2)}</h2>
<p class="big">${inline(c.dl_p)}</p>
</div>
<div class="dl-grid">
${downloads.map((system) => download(c, system)).join("\n")}
</div>
<p class="sums">${inline(c.dl_sums)} <a href="/download/notes.txt">${escapeHtml(c.dl_all)}</a></p>
</section>
<section class="before wrap" id="needs">
<div>
<h2>${escapeHtml(c.needs_h2)}</h2>
${terms([
    [c.needs_1_t, c.needs_1_p],
    [c.needs_2_t, c.needs_2_p],
    [c.needs_3_t, c.needs_3_p],
])}
</div>
<div id="status">
<h2>${escapeHtml(c.state_h2)}</h2>
${terms([
    [c.state_1_t, c.state_1_p],
    [c.state_2_t, c.state_2_p],
    [c.state_3_t, c.state_3_p],
])}
</div>
</section>
<section class="faq wrap" id="faq">
<h2>${escapeHtml(c.faq_h2)}</h2>
<div class="stack">
${questions(faq.map((one, n) => (n === faq.length - 1 ? { ...one, link: { text: c.foot_old, url: oldSource } } : one)))}
</div>
</section>
<section class="end block">
${flower("behind")}
<h2>${escapeHtml(c.end_h2)}</h2>
<p class="lead">${escapeHtml(selling ? c.end_p : c.closed_note)}</p>
<p class="actions">${selling ? `<a class="button ink large" href="${buy}">${escapeHtml(c.pay_btn)}</a>\n` : ""}<a class="button quiet large" href="#download">${escapeHtml(c.hero_cta_dl)}</a></p>
<p class="ph"><a href="${productHunt}"><img src="/producthunt.svg" alt="${escapeHtml(c.ph_alt)}" width="250" height="54" loading="lazy"></a></p>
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
${head({ assets, description: c.nf_p, locale, title: `${c.nf_title} \u00b7 Gesit` })}
</head>
<body>
<header class="top">${brand(locale)}</header>
<main class="lost wrap" id="main">
<p class="lost-face" aria-hidden="true"><span>4</span>${face("asks")}<span>4</span></p>
<h1>${escapeHtml(c.nf_title)}</h1>
<p class="lead">${escapeHtml(c.nf_p)}</p>
<p><a class="button large" href="${home[locale]}">${escapeHtml(c.nf_link)}</a></p>
</main>
</body>
</html>
`;
};

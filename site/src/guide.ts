/** A page that answers one search: the answer first, then how, then the questions people ask next. */
import { demo } from "./demos";
import { guides } from "./guides";
import type { Guide } from "./guides/types";
import {
    type Assets,
    escapeHtml,
    footer,
    guideLink,
    head,
    inline,
    questionData,
    questions,
    top,
} from "./shell";
import {
    buyPath,
    copy,
    currencyOf,
    guidePath,
    home,
    type Locale,
    origin,
    payments,
    selling,
} from "./site";

export const section = ({
    h2,
    links,
    p,
    steps,
    table,
}: Guide["sections"][number]) =>
    `<section>
<h2>${inline(h2)}</h2>
${p.map((text) => `<p>${inline(text)}</p>`).join("\n")}
${steps ? `<ol class="stack steps">\n${steps.map((step) => `<li>${inline(step)}</li>`).join("\n")}\n</ol>` : ""}
${
    table
        ? `<div class="table" tabindex="0" role="region" aria-label="${escapeHtml(h2)}"><table>
<thead><tr>${table.head.map((cell) => (cell ? `<th scope="col">${inline(cell)}</th>` : "<td></td>")).join("")}</tr></thead>
<tbody>
${table.rows.map(([first = "", ...rest]) => `<tr><th scope="row">${inline(first)}</th>${rest.map((cell) => `<td>${inline(cell)}</td>`).join("")}</tr>`).join("\n")}
</tbody>
</table></div>`
        : ""
}
${links ? `<ul>\n${links.map(({ name, url }) => `<li><a href="${url}">${escapeHtml(name)}</a></li>`).join("\n")}\n</ul>` : ""}
</section>`;

export const renderGuide = (locale: Locale, guide: Guide, assets: Assets) => {
    const c = copy[locale];
    const path = guidePath(locale, guide.slug);
    const next = guide.next.map((slug) => {
        const found = guides[locale].find((other) => other.slug === slug);
        if (!found) throw new Error(`${guide.slug}: no page named ${slug}`);
        return found;
    });
    const crumbs = {
        "@type": "BreadcrumbList",
        itemListElement: [
            { item: `${origin}${home[locale]}`, name: "Gesit" },
            { item: `${origin}${path}`, name: guide.label },
        ].map((item, index) => ({
            "@type": "ListItem",
            position: index + 1,
            ...item,
        })),
    };
    return `<!doctype html>
<html lang="${locale}">
<head>
${head({ assets, data: [crumbs, questionData(guide.faq)], description: guide.description, heading: guide.h1, locale, path, script: true, slug: guide.slug, title: guide.title })}
</head>
<body class="guide">
${top(locale, c, home[locale])}
<main id="main">
<section class="hero">
<div>
<h1>${escapeHtml(guide.h1)}</h1>
<p class="lead">${inline(guide.lead)}</p>
<p class="actions"><a class="button large" href="${home[locale]}#download">${escapeHtml(c.hero_cta_dl)}</a>
<a class="button tonal large" href="${home[locale]}">${escapeHtml(c.g_about)}</a></p>
</div>
${demo(guide.demo, c)}
</section>
<article class="read wrap">
${guide.sections.map(section).join("\n")}
</article>
<section class="faq wrap">
<h2>${escapeHtml(c.faq_h2)}</h2>
<div class="stack">
${questions(guide.faq)}
</div>
</section>
<section class="ending wrap">
<div class="offer-again">
<h2>${escapeHtml(c.g_cta_h2)}</h2>
<p>${inline(c.g_cta_p)}</p>
<p class="actions"><a class="button ink" href="${home[locale]}#download">${escapeHtml(c.hero_cta_dl)}</a>${selling ? `\n<a class="button quiet" href="${buyPath[locale][currencyOf[locale]]}">${escapeHtml(c.hero_buy.replace("{price}", payments[currencyOf[locale]].price))}</a>` : ""}</p>
</div>
<div class="onward">
<h3>${escapeHtml(c.g_next)}</h3>
<ul>
${next.map((other) => guideLink(locale, other)).join("\n")}
</ul>
${
    guide.sources
        ? `<h3>${escapeHtml(c.g_sources)}</h3>
<ul>
${guide.sources.map(({ name, url }) => `<li><a href="${url}" rel="noopener">${escapeHtml(name)}</a></li>`).join("\n")}
</ul>`
        : ""
}
</div>
</section>
</main>
${footer(locale, c)}
</body>
</html>
`;
};

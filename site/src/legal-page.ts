/** Privacy, data processing and terms: the same quiet page for each. */
import { section } from "./guide";
import { type LegalKey, legal, legalDate, legalKeys, legalPath } from "./legal";
import { type Assets, escapeHtml, footer, head, inline, top } from "./shell";
import { copy, home, type Locale } from "./site";

export const renderLegal = (locale: Locale, key: LegalKey, assets: Assets) => {
    const c = copy[locale];
    const page = legal[locale][key];
    const paired = { en: legalPath("en", key), id: legalPath("id", key) };
    const there = paired[locale === "id" ? "en" : "id"];
    return `<!doctype html>
<html lang="${locale}">
<head>
${head({ assets, description: page.description, heading: page.h1, locale, paired, path: paired[locale], script: true, slug: page.slug, title: page.title })}
</head>
<body class="legal">
${top(locale, c, home[locale], there)}
<main id="main">
<section class="hero wrap">
<div>
<h1>${escapeHtml(page.h1)}</h1>
<p class="lead">${inline(page.lead)}</p>
<p class="small">${escapeHtml(c.legal_updated)} ${legalDate[locale]}</p>
</div>
</section>
<article class="read wrap">
${page.sections.map(section).join("\n")}
<section>
<h2>${escapeHtml(c.legal_other)}</h2>
<ul>
${legalKeys
    .filter((other) => other !== key)
    .map(
        (other) =>
            `<li><a href="${legalPath(locale, other)}">${escapeHtml(legal[locale][other].label)}</a></li>`,
    )
    .join("\n")}
</ul>
</section>
</article>
</main>
${footer(locale, c, there)}
</body>
</html>
`;
};

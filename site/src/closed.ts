/** What the buy and coupon pages say while Gesit is not for sale (`selling` in `site.ts`). */
import { type Assets, escapeHtml, footer, head, top } from "./shell";
import { copy, email, home, type Locale } from "./site";

export const renderClosed = (locale: Locale, there: string, assets: Assets) => {
    const c = copy[locale];
    return `<!doctype html>
<html lang="${locale}">
<head>
${head({ assets, description: c.closed_lead, locale, script: true, title: c.closed_title })}
</head>
<body class="buying">
${top(locale, c, home[locale], there, true)}
<main id="main">
<section class="opening">
<div class="wrap">
<h1>${escapeHtml(c.closed_h1)}</h1>
<p class="lead">${escapeHtml(c.closed_lead)}</p>
<p class="actions"><a class="button large" href="${home[locale]}#download">${escapeHtml(c.hero_cta_dl)}</a></p>
</div>
</section>
<section class="aid wrap">
<p>${escapeHtml(c.buy_help)} <a href="mailto:${email}?subject=Gesit">${email}</a></p>
</section>
</main>
${footer(locale, c, there)}
</body>
</html>
`;
};

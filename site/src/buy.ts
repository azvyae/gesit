/** The page where Gesit is bought. Each language has it twice, once with each price first, so the switch works as a plain link. */
import { film, filmData } from "./film";
import { icon } from "./icons";
import { face, line } from "./shapes";
import {
    type Assets,
    escapeHtml,
    footer,
    head,
    inline,
    list,
    shot,
    top,
} from "./shell";
import {
    buyPath,
    type Copy,
    type Currency,
    copy,
    couponPath,
    currencyOf,
    email,
    home,
    type Locale,
    ogImage,
    origin,
    payments,
} from "./site";

export const currencies: readonly Currency[] = ["idr", "usd"];
const swapped: Record<Currency, Currency> = { idr: "usd", usd: "idr" };
const tongue: Record<Locale, Locale> = { en: "id", id: "en" };

/** What search engines read about the price, on this page and on the home page. */
export const offers = (locale: Locale) =>
    currencies.map((currency) => ({
        "@type": "Offer",
        price: payments[currency].amount,
        priceCurrency: payments[currency].code,
        url: origin + buyPath[locale][currency],
    }));

/** Everything about one way to pay. Both are in the page; the one that was not asked for is hidden. */
const offer = (
    locale: Locale,
    c: Copy,
    currency: Currency,
    shown: Currency,
) => {
    const { address, price } = payments[currency];
    const other = swapped[currency];
    return `<div class="offer" data-offer="${currency}" data-there="${buyPath[tongue[locale]][currency]}"${currency === shown ? "" : " hidden"}>
<h2>${escapeHtml(c[`buy_${currency}_t`])}</h2>
<p class="price">${price}</p>
<p class="big">${escapeHtml(c[`buy_${currency}_p`])}</p>
<ul class="ticks">
${list([c.pay_1, c.pay_2, c.pay_3, c.pay_4])}
</ul>
<p class="mail">${escapeHtml(c[`buy_${currency}_asks`])} ${escapeHtml(c.buy_mail)}</p>
<p class="final">${escapeHtml(c.buy_final)}</p>
<div class="actions">
${
    address
        ? `<a class="button ink large" href="${address}">${currency === "usd" ? icon("kofi") : ""}<span>${escapeHtml(c[`buy_${currency}_btn`])}</span>${line("arrow")}</a>`
        : `<p class="soon">${escapeHtml(c.buy_soon)}</p>`
}
<a class="button quiet large" data-switch href="${buyPath[locale][other]}">${line("swap")}<span>${escapeHtml(c[`buy_to_${other}`])}</span></a>
</div>
</div>`;
};

export const renderBuy = (locale: Locale, shown: Currency, assets: Assets) => {
    const c = copy[locale];
    const first = buyPath[locale][currencyOf[locale]];
    const path = buyPath[locale][shown];
    const there = buyPath[tongue[locale]][shown];
    const paired = {
        en: buyPath.en[currencyOf.en],
        id: buyPath.id[currencyOf.id],
    };
    const data = {
        "@type": "Product",
        brand: { "@type": "Brand", name: "Gesit" },
        description: c.buy_description,
        image: origin + ogImage(locale, first.slice(1)),
        name: "Gesit",
        offers: offers(locale),
    };
    return `<!doctype html>
<html lang="${locale}">
<head>
${head({ assets, data: [data, filmData(locale, assets)], description: c.buy_description, heading: c.buy_h1, instead: first, locale, paired, path, script: true, slug: first.slice(1), title: c.buy_title })}
</head>
<body class="buying">
${top(locale, c, home[locale], there)}
<main id="main">
<section class="opening">
<div class="wrap">
<h1>${escapeHtml(c.buy_h1)}</h1>
<p class="lead">${escapeHtml(c.buy_lead)}</p>
</div>
</section>
<section class="till block">
${currencies
    .toSorted((one) => (one === shown ? -1 : 1))
    .map((currency) => offer(locale, c, currency, shown))
    .join("\n")}
<p class="have"><a href="${couponPath[locale]}">${escapeHtml(c.coupon_link)}</a></p>
</section>
${film(locale, assets)}
<section class="after wrap">
<div>
<h2>${escapeHtml(c.buy_next_h2)}</h2>
<ol class="stack steps">
${([1, 2, 3, 4] as const).map((n) => `<li>${inline(c[`buy_next_${n}`])}</li>`).join("\n")}
</ol>
<p class="note">${escapeHtml(c.buy_next_note)}</p>
<p class="actions"><a class="button" href="${home[locale]}#download">${escapeHtml(c.hero_cta_dl)}</a></p>
</div>
<figure class="shot tinted">
${shot(assets, "signin", c.buy_alt, [688, 316])}
</figure>
</section>
<section class="know wrap">
<h2>${escapeHtml(c.buy_know_h2)}</h2>
<ul class="stack">
${list([c.buy_know_1, c.buy_know_2, c.buy_know_4, c.buy_know_3])}
<li><b>${escapeHtml(c.tested_q)}</b><br>${escapeHtml(c.tested_a)}</li>
</ul>
<div class="aside">
${face("asks")}
<p>${escapeHtml(c.buy_why)}</p>
<p>${escapeHtml(c.buy_help)} <a href="mailto:${email}?subject=Gesit">${email}</a></p>
</div>
</section>
</main>
${footer(locale, c, there)}
</body>
</html>
`;
};

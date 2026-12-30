/** The page where a coupon is redeemed: the coupon and an email, the code that is mailed, done. */
import { legal, legalPath } from "./legal";
import { face, line } from "./shapes";
import { type Assets, escapeHtml, footer, head, list, top } from "./shell";
import {
    buyPath,
    copy,
    couponPath,
    currencyOf,
    email,
    home,
    type Locale,
    service,
} from "./site";

/** What can go wrong, by the name `js/redeem.js` gives it, and the sentence of the copy that says so. */
export const couponErrors = [
    "already_used",
    "bad_coupon",
    "bad_request",
    "empty",
    "no_code",
    "offline",
    "offline_finish",
    "too_many",
    "unknown",
    "used_up",
    "wrong_code",
] as const;

export const renderCoupon = (locale: Locale, assets: Assets) => {
    const c = copy[locale];
    const there = couponPath[locale === "id" ? "en" : "id"];
    const said = Object.fromEntries(
        couponErrors.map((name) => [name, c[`coupon_e_${name}`]]),
    );
    /** The address that was typed goes where the text says {email}. */
    const named = (text: string) =>
        escapeHtml(text).replace("{email}", "<b data-email></b>");
    const wrong = `<div class="wrong" data-wrong role="alert"></div>`;
    const buy = `<a class="button ink large" data-buy hidden href="${buyPath[locale][currencyOf[locale]]}">${escapeHtml(c.pay_btn)}</a>`;
    const get = `<p class="actions"><a class="button large" href="${home[locale]}#download">${escapeHtml(c.hero_cta_dl)}</a></p>`;
    return `<!doctype html>
<html lang="${locale}">
<head>
${head({ assets, description: c.coupon_description, heading: c.coupon_h1, locale, paired: couponPath, path: couponPath[locale], quiet: true, script: true, slug: couponPath[locale].slice(1), title: c.coupon_title })}
</head>
<body class="buying">
${top(locale, c, home[locale], there)}
<main id="main">
<section class="redeem block">
<div>
<h1>${escapeHtml(c.coupon_h1)}</h1>
<p class="lead">${escapeHtml(c.coupon_lead)}</p>
<ul class="ticks">
${list([c.coupon_note])}
</ul>
</div>
<div class="card" data-coupon data-service="${service}" data-busy="${escapeHtml(c.coupon_busy)}" data-said="${escapeHtml(JSON.stringify(said))}">
<form data-step="ask" novalidate>
<label for="coupon">${escapeHtml(c.coupon_label)}</label>
<input id="coupon" name="coupon" maxlength="64" autocomplete="off" autocapitalize="characters" spellcheck="false" required>
<label for="email">${escapeHtml(c.coupon_email_label)}</label>
<input id="email" name="email" type="email" maxlength="254" autocomplete="email" aria-describedby="email-hint" required>
<p class="hint" id="email-hint">${escapeHtml(c.coupon_email_hint)}</p>
${wrong}
<p class="actions"><button class="button large">${escapeHtml(c.coupon_btn)}</button>${buy}</p>
<p class="hint">${escapeHtml(c.coupon_stored).replace("{privacy}", `<a href="${legalPath(locale, "privacy")}">${escapeHtml(legal[locale].privacy.label)}</a>`)}</p>
<p class="nojs">${escapeHtml(c.coupon_nojs)}</p>
</form>
<form data-step="code" novalidate hidden>
<h2 tabindex="-1">${escapeHtml(c.coupon_sent_t)}</h2>
<p>${named(c.coupon_sent_p)}</p>
<label for="code">${escapeHtml(c.coupon_digits_label)}</label>
<input id="code" class="digits" name="code" maxlength="12" inputmode="numeric" autocomplete="one-time-code" required>
${wrong}
<p class="actions"><button class="button large">${escapeHtml(c.coupon_finish_btn)}</button></p>
<p class="actions"><button type="button" class="button tonal" data-new>${escapeHtml(c.coupon_new_btn)}</button>
<button type="button" class="button tonal" data-back>${escapeHtml(c.coupon_back_btn)}</button></p>
</form>
<div data-step="done" hidden>
${face("done")}
<h2 tabindex="-1">${escapeHtml(c.coupon_done_t)}</h2>
<p>${named(c.coupon_done_p)}</p>
${get}
</div>
<div data-step="owned" hidden>
${face("done")}
<h2 tabindex="-1">${escapeHtml(c.coupon_owned_t)}</h2>
<p>${named(c.coupon_owned_p)}</p>
${get}
</div>
</div>
</section>
<section class="aid wrap">
<p>${escapeHtml(c.coupon_help)} <a href="mailto:${email}?subject=Gesit">${email}</a></p>
<p><a class="plain" href="${home[locale]}">${escapeHtml(c.g_about)}${line("arrow")}</a></p>
</section>
</main>
${footer(locale, c, there)}
</body>
</html>
`;
};

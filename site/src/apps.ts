/** The AI apps that can use Gesit: where to get each, how to connect one, and what stays with its maker. Names are plain text here; only the joke bar has logos. */
import { demo } from "./demos";
import { icon } from "./icons";
import { line } from "./shapes";
import { escapeHtml, inline } from "./shell";
import { type Copy, further, guidePath, type Locale } from "./site";

/** Addresses of the makers' own install pages. */
export const known = [
    {
        command: "claude",
        get: "https://code.claude.com/docs/en/setup",
        key: "claude",
        maker: "Anthropic",
        name: "Claude Code",
    },
    {
        command: "codex login",
        get: "https://github.com/openai/codex",
        key: "codex",
        maker: "OpenAI",
        name: "Codex",
    },
    {
        command: "opencode auth login",
        get: "https://opencode.ai/docs/",
        key: "opencode",
        maker: "Anomaly",
        name: "OpenCode",
    },
    {
        command: "agy",
        get: "https://antigravity.google/docs/install/",
        key: "agy",
        maker: "Google",
        name: "Antigravity CLI",
    },
] as const;

const sponsors = [
    { logo: "anthropic", name: "Anthropic" },
    { logo: "google", name: "Google" },
    { logo: "openai", name: "OpenAI" },
    { logo: "microsoft", name: "Microsoft" },
    { logo: "apple", name: "Apple" },
    { logo: "nvidia", name: "NVIDIA" },
    { logo: "meta", name: "Meta" },
    { logo: "amazon", name: "Amazon" },
] as const;

export const apps = (
    locale: Locale,
    c: Copy,
) => `<section class="apps wrap" id="apps">
<div class="feature">
<div class="tell">
<h2>${escapeHtml(c.apps_h2)}</h2>
<p class="big">${inline(c.apps_p)}</p>
</div>
${demo("order", c)}
</div>
<ul class="apps-list">
${known
    .map(
        ({ command, get, key, maker, name }) => `<li>
<h3>${name} <small>${escapeHtml(c.apps_by.replace("{maker}", maker))}</small></h3>
<p>${inline(c[`apps_${key}_p`])}</p>
<p>${inline(c.apps_login.replace("{command}", command))}</p>
<p><a href="${get}" rel="noopener">${escapeHtml(c.apps_get.replace("{name}", name))}</a></p>
</li>`,
    )
    .join("\n")}
</ul>
<div class="apps-how">
<div>
<h3>${escapeHtml(c.apps_how_h3)}</h3>
<ol class="stack steps">
${([1, 2, 3] as const).map((n) => `<li><b>${escapeHtml(c[`apps_${n}_t`])}</b><br>${inline(c[`apps_${n}_p`])}</li>`).join("\n")}
</ol>
</div>
<div>
<h3>${escapeHtml(c.apps_safe_h3)}</h3>
<ul class="stack">
${([1, 2, 3] as const).map((n) => `<li>${inline(c[`apps_safe_${n}`])}</li>`).join("\n")}
</ul>
</div>
</div>
<p class="actions"><a class="plain" href="${guidePath(locale, further[locale].app)}">${escapeHtml(c.apps_link)}${line("arrow")}</a></p>
<p class="note">${escapeHtml(c.apps_more)} <a href="${guidePath(locale, further[locale].models)}">${escapeHtml(c.apps_more_link)}</a>.</p>
</section>`;

/** The joke bar under the hero. src/js/joke.js lets the logos run past when they don't fit on one line. That nobody sponsors Gesit is in the terms. */
export const joke = (c: Copy) => `<aside class="joke">
<h2 class="wrap"><span class="soon">${escapeHtml(c.joke_soon)}</span> ${escapeHtml(c.joke_h2)}</h2>
<div class="strip" data-strip data-pause="${escapeHtml(c.demo_pause)}">
<ul>
${sponsors.map(({ logo, name }) => `<li>${icon(logo)}${name}</li>`).join("\n")}
</ul>
</div>
</aside>`;

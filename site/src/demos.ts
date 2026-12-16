/**
 * Four moving pictures of Gesit at work. The markup is the last frame, so a page without script shows how it ends;
 * `js/demos.js` plays them. They are drawn, and each one is labelled as an illustration.
 */
import { escapeHtml, pointer, words } from "./shell";
import type { Copy } from "./site";

const keys = "789+456-123x0.C=".split("");

const pill = (text: string) =>
    `<p class="pill" data-pill><span class="orb"></span><span data-words>${words(text)}</span></p>`;

const say = (c: Copy) => `<div class="desk" aria-hidden="true">
<div class="win calc" data-win>
<p class="bar-top"><i></i>${escapeHtml(c.demo_app)}</p>
<p class="display" data-display>192</p>
<div class="keys">${keys.map((key) => `<b data-key="${key}">${key}</b>`).join("")}</div>
</div>
${pill(c.how_request)}
<span class="hand" data-hand>${pointer}</span>
</div>`;

const rows = (names: readonly string[], target: number) =>
    names
        .map(
            (name, n) =>
                `<li${n === target ? " data-target" : ""}>${escapeHtml(name)}</li>`,
        )
        .join("\n");

const chore = (c: Copy) => `<div class="desk" aria-hidden="true">
<div class="win folder" data-win>
<p class="bar-top"><i></i>${escapeHtml(c.demo_files)}</p>
<ul data-old="${escapeHtml(c.demo_f2)}">
${rows([c.demo_f1, c.demo_chore_name, c.demo_f3, c.demo_f4], 1)}
</ul>
</div>
${pill(c.demo_chore_say)}
<span class="hand" data-hand>${pointer}</span>
</div>`;

const ask = (c: Copy) => `<div class="desk">
<div class="win folder" aria-hidden="true" data-win>
<p class="bar-top"><i></i>${escapeHtml(c.demo_files)}</p>
<ul>
${rows([c.demo_f1, c.demo_f2, c.demo_f3, c.demo_f4], 0)}
</ul>
</div>
<p class="pill heard" data-pill aria-hidden="true"><span class="orb"></span><span data-words>${words(c.demo_ask_say)}</span></p>
<div class="pill asks" data-question>
<span class="orb"></span>
<p><span data-asked>${escapeHtml(c.demo_ask_q)}</span><small data-hint>${escapeHtml(c.demo_ask_hint)}</small></p>
<p class="answers" data-answers data-no="${escapeHtml(c.demo_no)}" data-yes="${escapeHtml(c.demo_yes)}"><span data-answer="no">Deny</span><span data-answer="yes">Allow</span></p>
</div>
<span class="hand" data-hand>${pointer}</span>
</div>`;

const local = (c: Copy) => `<div class="desk flow" aria-hidden="true">
<div class="here">
<p>${escapeHtml(c.demo_here)}</p>
<div class="voice" data-voice>${"<i></i>".repeat(18)}</div>
<small>${escapeHtml(c.demo_voice)}</small>
<div class="typed" data-typed>${words(c.demo_text_value)}</div>
<small>${escapeHtml(c.demo_text)}</small>
</div>
<span class="parcel" data-parcel></span>
<div class="there">
<p>${escapeHtml(c.demo_out)}</p>
<ul>
<li data-model class="picked">${escapeHtml(c.demo_m1)}</li>
<li data-model>${escapeHtml(c.demo_m2)}</li>
<li data-model>${escapeHtml(c.demo_m3)}</li>
</ul>
</div>
</div>`;

const scenes = { ask, chore, local, say };

export const demo = (kind: keyof typeof scenes, c: Copy) =>
    `<figure class="demo" data-demo="${kind}" data-play="${escapeHtml(c.demo_play)}" data-pause="${escapeHtml(c.demo_pause)}">
${scenes[kind](c)}
<figcaption><span>${escapeHtml(c.demo_note)}.</span> ${escapeHtml(c[`demo_${kind}_alt`])}</figcaption>
</figure>`;

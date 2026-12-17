/**
 * Ten moving pictures of Gesit at work. The markup is the last frame, so a page without script shows how it ends;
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

/** An order typed in an AI app, and the window in which Gesit carries it out. */
const order = (c: Copy) => `<div class="desk work" aria-hidden="true">
<div class="win chat" data-win>
<p class="bar-top"><i></i>${escapeHtml(c.demo_order_app)}</p>
<p class="mine" data-typed>${escapeHtml(c.demo_order_say)}</p>
<p class="reply" data-reply>${escapeHtml(c.demo_order_done)}</p>
</div>
<div class="win sheet">
<p class="bar-top"><i></i>${escapeHtml(c.demo_order_win)}</p>
<ul>
${([1, 2, 3] as const).map((n) => `<li><span>${escapeHtml(c[`demo_order_m${n}`])}</span><b${n === 3 ? " data-target" : ""}>${escapeHtml(c[`demo_order_n${n}`])}</b></li>`).join("\n")}
</ul>
</div>
<span class="hand" data-hand>${pointer}</span>
</div>`;

/** The question is the last frame: nothing is sent until somebody answers. */
const browser = (c: Copy) => `<div class="desk" aria-hidden="true">
<div class="win page" data-win>
<p class="tabs"><span class="given"><em>Agent</em><b>${escapeHtml(c.demo_browser_tab)}</b></span><span>${escapeHtml(c.demo_browser_other)}</span></p>
<ul>
${([1, 2, 3] as const).map((n) => `<li><small>${escapeHtml(c[`demo_browser_l${n}`])}</small><b data-field>${escapeHtml(c[`demo_browser_v${n}`])}</b></li>`).join("\n")}
</ul>
<p class="send"><b data-send>${escapeHtml(c.demo_browser_send)}</b></p>
</div>
<div class="pill asks" data-question>
<span class="orb"></span>
<p>${escapeHtml(c.demo_browser_q)}</p>
<p class="answers"><span data-answer="no">Deny</span><span data-answer="yes">Allow</span></p>
</div>
<span class="hand" data-hand>${pointer}</span>
</div>`;

const assist = (c: Copy) => `<div class="desk talk" aria-hidden="true">
<div class="heard-from" data-line>
<small>${escapeHtml(c.demo_assist_who)}</small>
<p data-words>${words(c.demo_assist_line)}</p>
</div>
<div class="win help" data-win>
<p class="bar-top"><i></i>Assist</p>
<div data-plain><small>${escapeHtml(c.demo_assist_plain_t)}</small><p>${escapeHtml(c.demo_assist_plain)}</p></div>
<div data-reply><small>${escapeHtml(c.demo_assist_reply_t)}</small><p>${escapeHtml(c.demo_assist_reply)}</p></div>
</div>
</div>`;

/** What Gesit Cloud makes of four sentences. Sky is what goes on to the user's own AI. */
const decide = (c: Copy) => `<div class="desk sorted" aria-hidden="true">
<ul>
${([1, 2, 3, 4] as const).map((n) => `<li data-row><q>${words(c[`demo_decide_s${n}`])}</q><b data-end class="r${n}">${escapeHtml(c[`demo_decide_r${n}`])}</b></li>`).join("\n")}
</ul>
</div>`;

/** Two requests on two roads. Only one of them passes the AI. */
const fast = (c: Copy) => `<div class="desk roads" aria-hidden="true">
<div data-road="quick">
<p class="pill"><span class="orb"></span><span data-words>${words(c.demo_fast_say)}</span></p>
<p class="road"><i data-line></i><b data-end>${escapeHtml(c.demo_fast_end)}</b></p>
</div>
<div data-road="slow">
<p class="pill"><span class="orb"></span><span data-words>${words(c.demo_slow_say)}</span></p>
<p class="road"><i data-line></i><b class="stop" data-stop>${escapeHtml(c.demo_slow_stop)}</b><i data-line></i><b data-end>${escapeHtml(c.demo_slow_end)}</b></p>
</div>
</div>`;

/** The question and what follows it share one place, so nothing jumps when the answer comes. */
const write = (c: Copy) => `<div class="desk mail" aria-hidden="true">
${pill(c.demo_write_say)}
<div class="win" data-win>
<p class="bar-top"><i></i>${escapeHtml(c.demo_write_app)}</p>
<p class="to">${escapeHtml(c.demo_write_to)}</p>
<p class="letter" data-letter>${words(c.demo_write_text)}</p>
</div>
<div class="pill asks" data-question>
<span class="orb"></span>
<p>${escapeHtml(c.demo_write_q)}</p>
<p class="answers"><span data-answer="no">Deny</span><span data-answer="yes">Allow</span></p>
</div>
<p class="pill sent" data-sent><span class="orb"></span><span>${escapeHtml(c.demo_write_done)}</span></p>
</div>`;

const scenes = {
    ask,
    assist,
    browser,
    chore,
    decide,
    fast,
    local,
    order,
    say,
    write,
};
export type Scene = keyof typeof scenes;

export const demo = (kind: Scene, c: Copy) =>
    `<figure class="demo" data-demo="${kind}" data-play="${escapeHtml(c.demo_play)}" data-pause="${escapeHtml(c.demo_pause)}">
${scenes[kind](c)}
<figcaption><span>${escapeHtml(c.demo_note)}.</span> ${escapeHtml(c[`demo_${kind}_alt`])}</figcaption>
</figure>`;

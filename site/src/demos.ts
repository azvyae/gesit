/**
 * Five moving pictures of Gesit at work. The markup is the last frame, so a page without script shows how it ends;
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

/** Chess pieces as plain outlines on a 32 x 32 square. */
const pieces: Record<string, string> = {
    b: "M16 4l2 3c4 3 5 7 3 11h3v4H8v-4h3c-2-4-1-8 3-11zM8 24h16v4H8z",
    k: "M14 3h4v3h3v4h-3v2c6-2 10 3 6 10H8c-4-7 0-12 6-10v-2h-3V6h3zM8 24h16v4H8z",
    n: "M11 22c0-5 5-6 5-9l-6 4-4-4 7-8V3l4 2c7 1 9 8 8 17zM8 24h17v4H8z",
    p: "M16 7a5 5 0 0 1 3 9l3 6H10l3-6a5 5 0 0 1 3-9zM9 24h14v4H9z",
    q: "M5 9l6 5 5-9 5 9 6-5-4 13H9zM8 24h16v4H8z",
    r: "M8 5h4v3h2V5h4v3h2V5h4v7l-3 2v8H11v-8l-3-2zM8 24h16v4H8z",
};

/** The board after two moves each. Capitals are the pale pieces, which Gesit plays. */
const position = [
    "r.bqkbnr",
    "pppp.ppp",
    "..n.....",
    ".B..p...",
    "....P...",
    ".....N..",
    "PPPP.PPP",
    "RNBQK..R",
];

const squares = position
    .flatMap((row, down) =>
        [...row].map((name, across) => {
            const shape = pieces[name.toLowerCase()];
            const side = name === name.toLowerCase() ? "dark" : "pale";
            return `<b data-at="${"abcdefgh"[across]}${8 - down}">${shape ? `<svg class="${side}" viewBox="0 0 32 32"><path d="${shape}"/></svg>` : ""}</b>`;
        }),
    )
    .join("");

const game = (c: Copy) => `<div class="desk" aria-hidden="true">
<div class="win" data-win>
<p class="bar-top"><i></i>${escapeHtml(c.demo_game_app)}</p>
<div class="board">${squares}<span class="look" data-look></span></div>
</div>
${pill(c.demo_game_say)}
<span class="hand" data-hand>${pointer}</span>
</div>`;

const scenes = { ask, chore, game, local, say };

export const demo = (kind: keyof typeof scenes, c: Copy) =>
    `<figure class="demo" data-demo="${kind}" data-play="${escapeHtml(c.demo_play)}" data-pause="${escapeHtml(c.demo_pause)}">
${scenes[kind](c)}
<figcaption><span>${escapeHtml(c.demo_note)}.</span> ${escapeHtml(c[`demo_${kind}_alt`])}</figcaption>
</figure>`;

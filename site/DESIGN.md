---

name: Gesit
description: Material in one green. Tones instead of lines, big round blocks, and an engklek court that a request hops along.
colors:
page: "#f5fcf7 / #0d130f"
surface: "#e7f4eb / #151d18"
surface-high: "#d9ebdf / #1e2923"
surface-highest: "#cae2d2 / #2a382f"
ink: "#111020 / #e8f1eb"
soft: "#385142 / #a7beaf"
mint: "#35c78a / #3ddd97"
mint-word: "#006a3e / #88ddab"
mint-soft: "#bbeccd / #0a492c"
sun: "#ffe27a / #594812"
amber: "#ffb300 / #ffc233"
azure: "#cfe3ff / #243e5f"
typography:
fontFamily: "Google Sans"
h1: "700 clamp(2.75rem, 6.7vw, 6.25rem) / 0.96, -0.045em"
h2: "700 clamp(2.125rem, 4.5vw, 4rem) / 1, -0.04em"
body: "400 1.0625rem / 1.6"
rounded:
block: "clamp(32px, 4vw, 52px)"
card: "clamp(26px, 3vw, 36px)"
group: "26px outside, 8px inside"
button: "half its height, 12px while pressed"
---

# Design

## Overview

The site looks like the program. Gesit's window was redrawn on 30 December 2026 in the Material look of the owner's other product, PingPolls One, and the site follows it: **the design language is shared, the colour is Gesit's own** mint green with azure second. The values of every tone are the program's.

What is only Gesit's is kept from before: **the engklek court** (Indonesian hopscotch), because _Gesit_ means nimble and the court is the mechanism. A request hops from square to square, two things that happen together share a row, and where the way parts the visitor picks the square.

## Colors

Everything is declared once, as `light-dark(day, night)`, at the top of `site.css`. A colour anywhere else is a mistake, also in a script: a script sets a state (`data-lit`, `data-state`) and the stylesheet says what it looks like.

- **Tones of one green** carry the page: `page`, `surface`, `surface-high`, `surface-highest`, from quiet to clear.
- **mint** is the filled thing: buttons, the active square. Words on mint, amber and azure fills are always dark ink. **mint-word** is green for words. **mint-soft** is a big calm ground.
- **hero** is mint by day and its deep container by night, because a full bright block glares in the dark.
- **sun** and **amber** mean _waiting for you_: the block about asking, the square where the way parts. Never decoration.
- **azure** means _goes out_, to your AI: the half of the data section, Assist, square 6.
- Every pair is above 4.5:1 in both looks (3:1 for large type). Measure after a change.

The look follows the system. The button at the top turns it and keeps the choice in this browser; choosing what the system says anyway takes the choice back. `theme.js` runs before the first paint, so nobody sees the wrong look flash.

## Typography

Google Sans alone (OFL, variable 400 to 700, self-hosted and subset to U+0020-007E, 00A0, 00A9, 00B7, 00E9, 2018, 2019, 201C, 201D, 2026). Headings are bold, tight and large; the price is the largest thing on its page. Monospace only for a real command.

## Shapes

- **No lines.** Things are told apart by tone. Rows that belong together lie 3px apart (`.stack`), 26px round outside and 8px inside.
- **Blocks** span nearly the whole width with corners up to 52px. Between two blocks there is a plain part of the page.
- **The flower**: nine petals is the program's face, with bars while it hears, a question mark while it asks, a tick when done. Twelve petals, very large, lies behind a block and turns with the scroll. One per block, never as confetti.
- The court's outline is its own: a round start, a half circle at the end.

## Elevation

Only what floats has a shadow: windows, the bar, the menu, pictures of the program.

## Motion

- Buttons and rows answer with a spring (`--spring`), and a button's corners tighten while it is pressed.
- Drawings play only while they are in view and begin from their finished picture, so nobody meets an empty desk.
- Pictures settle a little as they arrive. Nothing fades in from invisible.
- The price and the look change with a short cross-fade where the browser can.
- Under reduced motion nothing moves and every drawing shows its last frame.

## Layout

- Content is at most 1240px wide with a gutter of 18 to 56px. Parts of the page are 84 to 148px apart.
- The court lies on its side above 1080px and stands up below that, at most 640px wide.
- Two columns fold to one at 1000px, where the menu folds too (1080px).
- **Home order**: the promise with the download and the price, the film, the joke bar, the pain in large type, the program as it is, five features, two smaller ones, what it remembers, the AI apps, what for, how it works, what stays and what leaves, how to start, the price, the download, what it needs and what to know before buying, questions, the close.
- **Buy**: the headline, one price as large as the block allows, what to know before the button, the button, the switch, what you get; then the film, then what happens after paying, then what to know first.
- **Coupon**: one mint block with the headline on the left and one card in the window's colour on the right. The card holds one step at a time. A field that is wrong and the sentence about it turn to the sun tone, there is no red.

## Components

- **Split button** (`.split`): the download for this computer and the way to the others, one button in two parts.
- **Button**: `.button` mint, `.ink` for the one thing to do on a coloured block, `.quiet` beside it, `.tonal` on the page, `.large` 60px high.
- **Way out** (`.way`): the tinted card in a feature that answers the pain above it.
- **Drawn desktop** (`.desk`): windows as white sheets, and the bar as the program shows it. Labelled "Illustration", with a pause button.
- **Pictures of the program** (`shot()` in `shell.ts`): always real, always both looks. The stylesheet shows one and the other is never fetched.
- **Share image**: the heading on mint with the window (home) or the listening bar (all others).
- **Logos**: one colour, the size of the text. AI makers are words, except in the joke bar.

## Do's and Don'ts

- Do give a number only to steps that happen in that order.
- Do keep one court to a page and one coloured block at a time.
- Don't draw a border, a gradient or a glow.
- Don't pass a drawing off as a picture of the program, or crop a picture so that it says something the program does not.
- Don't use PingPolls' orange, or its flowers with icons in them: that is its signature.

---

name: Gesit
description: An engklek court painted on a school yard, with a pointer that hops along it.
colors:
court: "#0a6b4c"
court-deep: "#064431"
ink: "#06261b"
line: "#f3fff9"
held: "#ffb938"
sky: "#93dcff"
mint: "#c5f6dc"
typography:
display:
fontFamily: "Anybody"
fontSize: "clamp(2.125rem, 4.45vw, 3.5rem)"
fontWeight: 850
lineHeight: 1.04
letterSpacing: "-0.025em"
heading:
fontFamily: "Anybody"
fontSize: "clamp(1.875rem, 4vw, 3.25rem)"
fontWeight: 850
lineHeight: 1.04
title:
fontFamily: "Anybody"
fontSize: "1.125rem"
fontWeight: 750
lineHeight: 1.15
body:
fontFamily: "Atkinson Hyperlegible Next"
fontSize: "1.125rem"
fontWeight: 400
lineHeight: 1.55
rounded:
corner: "5px"
components:
button:
backgroundColor: "{colors.line}"
textColor: "{colors.ink}"
rounded: "{rounded.corner}"
padding: "16px 22px"
button-hover:
backgroundColor: "{colors.held}"
square-on:
backgroundColor: "{colors.line}"
textColor: "{colors.ink}"
square-held:
backgroundColor: "{colors.held}"
textColor: "{colors.ink}"
square-dropped:
backgroundColor: "{colors.sky}"
textColor: "{colors.ink}"
square-past:
backgroundColor: "{colors.court-deep}"
textColor: "{colors.line}"
---

# Design

## Overview

**The page is an engklek court** (Indonesian hopscotch) painted on a green school yard. _Gesit_ means nimble, and engklek is the game where a child learns it: you hop the squares in order, hold your balance, and only put both feet down where two squares lie side by side.

The owner asked the designer to choose the direction. The choice, made on 2026-12-16 with the impeccable skill's direction roll (`seed:b66327a363bb7923`):

- **The form says how Gesit works.** The court's single and double squares are real parts of the mechanism. Speech and screen happen at the same time, so they share a row (2 and 3). The model's steps wait on one square (4), as a hop is held on one foot. What happens next depends on you, so it is a choice between two squares (5 and 6). The squares are also windows, and the thing hopping between them is the pointer.
- **It is nobody else's look.** Seven directions were listed: a badminton court, karaoke lyrics filling with colour, a dance step chart, a train timetable graph, the wayang screen, the engklek court, old pointing-hand signs. The roll gave the sixth. The expected page for this product is a near-black terminal with one glowing accent; its expected opposite is a quiet cream page. This is neither, and shares nothing with azvya.dev (grey, Archivo, red balloon), Dot Dev Studio (retro poster) or Saitobench (paper, navy, red).
- **The colours come from the program.** Green from its icon's sound waves, amber because that is the colour of its bar when it asks for permission.

Challengers the roll dealt, and what was kept from each: glyph-rain terminal (declined; the active part is the brightest thing on the page), Googie diner (declined; one shape carries the eye from start to end), coiled clay tower (declined; each course rests on the last), brick build instructions (competitive; the new step is bright, earlier steps recede), film cutting bench (declined; state is a mark in a place), depot destination blind (declined; movement snaps and settles, it never glides).

**Contract.** _Thesis:_ you can play the moment in which Gesit starts early and holds back. _First viewport:_ statement, download and video buttons, and a drawn desktop where a request is carried out. _Signature interaction:_ the pointer hops to 4 and stops; the visitor sends it on by picking 5 or 6. _Close:_ the round end of the court, as tall as the section, holds the state of the source code and the address to write to.

## Colors

Drenched: the ground is the colour, and whole sections change it.

- **court** is the page. **court-deep** is the half that stays on your computer and squares already passed.
- **held** (amber) means _waiting for you_: square 4, the permission section, hover. Do not use it as decoration.
- **sky** means _goes out_ or _thrown away_: the half that is sent to the model, square 6 when picked.
- **mint** is the status section. **line** is paint and text on green; **ink** is text on every light ground.

Text pairs are all above 4.5:1. No grey, no gradients, no glow. The bar's own glow appears only inside the real picture of it.

## Typography

- **Anybody** (Tyler Finck, OFL), weight 500 to 900, width 100 to 150. Its letters are drawn on rounded squares, like the court and like windows. Headings at width 112%, numerals on the court at 130% and weight 900.
- **Atkinson Hyperlegible Next** (Braille Institute, OFL), weight 400 to 700, for everything read in sentences; made to be told apart at a glance, which matters on a saturated ground.
- Both are self-hosted variable woff2 files, subset to U+0020-007E, 00A0, 00A9, 00B7, 00E9, 2018, 2019, 201C, 201D, 2026.
- Monospace only for a real command.

## Layout

- Content is at most 1240px wide with a gutter of 16 to 56px; sections are 72 to 136px apart.
- **The court** lies on its side above 1080px (1, then 2 over 3, then 4, then 5 over 6, then the round end) and stands up below that, the way it is painted on a yard, at most 620px wide.
- Two-column sections fold to one at 760px, where the menu keeps only Download and the language.
- Text measure stays under about 70 characters.

- **Home order**: hero with the download for this computer, joke bar with eight companies' logos in one colour (one line that runs past when it doesn't fit, and stops on hover or a press), the pain in large type, video on a pale ground, five features (text and picture, sides alternate), two smaller ones side by side, what it remembers, the AI apps it works with, pricing with the quick decision and its questions, steps, court, data, needs, download, status, questions, the open code, footer with the guides. **Legal**: heading left and text right, ruled. **Guides**: hero with one picture, heading left and text right, questions, next reads.

## Elevation & Depth

None. Paint has no shadow. The pointer stands out by its ink outline.

## Shapes

- Painted lines are 6px (5px on a phone) with 5px corners. Squares overlap by one line, so two neighbours share it.
- Paint is chipped: `wear.webp` masks the lines, `grain.webp` covers the grounds. Neither goes over text.
- Round only at the end of the court and on the bar with the spoken sentence, which is a pill in the program too.
- In the status lists a filled square has been stepped on and an empty one has not.

## Components

- **Square**: number, title, text. States are set by `data-state`: `on`, `held`, `dropped`, `past`. 5 and 6 get a button in their title when the script runs.
- **Pointer**: the arrow from the program's icon. A hop takes 440 ms, with a small squash on landing. It plays once when the court comes into view. Under reduced motion it stands on 4.
- **Drawn desktop** (`.desk`): ink ground, thick line border, pale windows with a mint title bar, and the dark capsule with its dot copied from the program. Amber only when it waits for an answer or marks what you gave it (the tab group), sky for what goes to your AI. Labelled "Illustration", with a pause button.
- **Motion** (GSAP): a timeline plays only while its picture is in view. Blocks drop 46px and settle, and are readable the whole time. The pain lines brighten with the scroll. Nothing fades in from invisible.
- **Way out** (`.way`): the only bordered box in a feature, holds the answer to the pain above it.
- **Plans** (`.plans`): two columns between thick rules with one line between them, prices in the display face. No boxes, no highlighted one.
- **Pair** (`.pair`): two pictures side by side whose headings, texts and frames start on the same lines.
- **Film**: same shapes at 1920 x 1080; a new scene slides up over the last in 8 frames and stops hard.
- **Button**: painted solid, amber on hover, rises 3px. **Plain link**: underlined, thicker line on hover.
- **Focus**: a 4px outline, amber on green and dark on light grounds.
- **Share image**: the statement over the court with the pointer on 4 (`scripts/og.ts`), one per page with its own heading.
- **Menu**: a pale bar with an ink border that floats centred at the top and stays. Below 1040 px its links fold into "Menu".
- **Logos**: the systems, GitHub and Ko-fi, one colour, the size of the text. AI makers are words, never logos.

## Do's and Don'ts

- Do give a number only to steps that happen in that order.
- Do keep the court to one per page; other sections use its paint and lines, not its squares.
- Don't add cards, icon tiles, kickers above headings, gradients or shadows.
- Don't pass a drawing off as a screenshot. The picture of the bar is real; the court, the drawn desktops and the film are labelled.
- Don't turn this into a terminal theme.

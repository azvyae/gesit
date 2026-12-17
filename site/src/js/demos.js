// Plays the drawn pictures of Gesit (src/demos.ts) and the small movements of the page, with GSAP.
// The markup is the last frame. Under reduced motion nothing here moves, and only the question can be answered.
import { gsap } from "gsap";
import { ScrollTrigger } from "gsap/ScrollTrigger";

gsap.registerPlugin(ScrollTrigger);

const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
const all = (root, name) => [...root.querySelectorAll(`[data-${name}]`)];
const one = (root, name) => root.querySelector(`[data-${name}]`);

/** Where to put the pointer so that its tip is on a thing in the picture. */
const aim = (desk, thing, across = 0.5, down = 0.6) => {
    const outer = desk.getBoundingClientRect();
    const inner = thing.getBoundingClientRect();
    return {
        x: inner.left - outer.left + inner.width * across,
        y: inner.top - outer.top + inner.height * down,
    };
};

const go = (timeline, desk, hand, thing, at) =>
    timeline.to(
        hand,
        {
            duration: 0.55,
            ease: "power3.inOut",
            x: () => aim(desk, thing).x,
            y: () => aim(desk, thing).y,
        },
        at,
    );

const press = (timeline, hand, at) =>
    timeline.to(
        hand,
        { duration: 0.09, repeat: 1, scale: 0.82, yoyo: true },
        at,
    );

const hear = (timeline, pill, at) =>
    timeline
        .from(pill, { duration: 0.4, ease: "back.out(1.6)", yPercent: 170 }, at)
        .from(
            pill.querySelectorAll("[data-words] span"),
            { duration: 0.12, opacity: 0.18, stagger: 0.17 },
            ">-0.05",
        );

/** Writes letter by letter: one step per state, so the timeline can also run backwards. */
const type = (timeline, box, states, every, at) => {
    const cursor = { n: 0 };
    timeline.fromTo(
        cursor,
        { n: 0 },
        {
            duration: every * (states.length - 1),
            ease: "none",
            n: states.length - 1,
            onUpdate: () => {
                box.textContent = states[Math.round(cursor.n)];
            },
            snap: { n: 1 },
        },
        at,
    );
};

const scenes = {
    say(timeline, desk) {
        const hand = one(desk, "hand");
        const display = one(desk, "display");
        const key = (name) => desk.querySelector(`[data-key="${name}"]`);
        timeline.set(hand, { opacity: 1, x: 24, y: 24 }, 0);
        timeline.call(
            () => {
                display.textContent = "0";
            },
            null,
            0,
        );
        hear(timeline, one(desk, "pill"), 0.3);
        timeline.from(
            one(desk, "win"),
            {
                duration: 0.45,
                ease: "back.out(1.5)",
                opacity: 0,
                scale: 0.6,
                y: 40,
            },
            ">0.3",
        );
        let shown = "";
        for (const name of "128+64") {
            shown += name;
            const now = shown;
            timeline
                .to(
                    key(name),
                    {
                        backgroundColor: "#ffb938",
                        color: "#06261b",
                        duration: 0.1,
                        repeat: 1,
                        repeatDelay: 0.08,
                        yoyo: true,
                    },
                    ">0.04",
                )
                .call(
                    () => {
                        display.textContent = now;
                    },
                    null,
                    "<",
                );
        }
        go(timeline, desk, hand, key("="), ">0.1");
        press(timeline, hand, ">");
        timeline
            .call(
                () => {
                    display.textContent = "192";
                },
                null,
                ">-0.05",
            )
            .from(
                display,
                { duration: 0.35, ease: "back.out(3)", scale: 0.9 },
                "<",
            );
    },

    chore(timeline, desk) {
        const hand = one(desk, "hand");
        const row = one(desk, "target");
        const before = row.parentElement.dataset.old;
        const after = row.textContent;
        const states = [];
        for (let n = before.length; n >= 0; n -= 1)
            states.push(before.slice(0, n) || " ");
        for (let n = 1; n <= after.length; n += 1)
            states.push(after.slice(0, n));
        timeline.set(hand, { opacity: 1, x: 24, y: 24 }, 0);
        timeline.call(
            () => {
                row.textContent = before;
            },
            null,
            0,
        );
        hear(timeline, one(desk, "pill"), 0.3);
        go(timeline, desk, hand, row, ">0.3");
        press(timeline, hand, ">");
        timeline.to(
            row,
            { backgroundColor: "#ffb938", color: "#06261b", duration: 0.12 },
            ">",
        );
        type(timeline, row, states, 0.055, ">0.2");
        timeline.to(
            row,
            { backgroundColor: "#c5f6dc", duration: 0.2 },
            ">0.25",
        );
    },

    game(timeline, desk) {
        const hand = one(desk, "hand");
        const look = one(desk, "look");
        const at = (name) => desk.querySelector(`[data-at="${name}"]`);
        /** Slides the piece that ends on one square there from the square it left. */
        const slide = (from, to, duration, when) =>
            timeline.from(
                at(to).firstElementChild,
                {
                    duration,
                    ease: "power2.inOut",
                    x: at(from).offsetLeft - at(to).offsetLeft,
                    y: at(from).offsetTop - at(to).offsetTop,
                    zIndex: 3,
                },
                when,
            );
        // The answer sets off in the same instant the other piece lands.
        const exchange = (theirs, ours, pace, when) => {
            slide(...theirs, 0.4, when);
            timeline
                .addLabel(ours[1], ">")
                .to(
                    [look, at(theirs[1])],
                    {
                        duration: 0.1,
                        repeat: 1,
                        repeatDelay: 0.12,
                        yoyo: true,
                        "--seen": 1,
                    },
                    ours[1],
                )
                .to(
                    hand,
                    {
                        duration: pace,
                        ease: "power3.out",
                        x: () => aim(desk, at(ours[0])).x,
                        y: () => aim(desk, at(ours[0])).y,
                    },
                    ours[1],
                )
                .to(hand, { duration: 0.06, scale: 0.82 }, ">");
            slide(...ours, pace, ">");
            timeline
                .to(
                    hand,
                    {
                        duration: pace,
                        ease: "power2.inOut",
                        x: () => aim(desk, at(ours[1])).x,
                        y: () => aim(desk, at(ours[1])).y,
                    },
                    "<",
                )
                .to(hand, { duration: 0.06, scale: 1 }, ">");
        };
        timeline.set(hand, { opacity: 1, x: 24, y: 24 }, 0);
        hear(timeline, one(desk, "pill"), 0.3);
        exchange(["e7", "e5"], ["g1", "f3"], 0.36, ">0.5");
        exchange(["b8", "c6"], ["f1", "b5"], 0.24, ">0.6");
    },

    fast(timeline, desk) {
        const road = (name) => desk.querySelector(`[data-road="${name}"]`);
        const unlit = { backgroundColor: "#06261b", color: "#f3fff9" };
        const heard = (box, at) =>
            timeline.from(
                box.querySelectorAll("[data-words] span"),
                { duration: 0.12, opacity: 0.18, stagger: 0.17 },
                at,
            );
        const run = (line, duration) =>
            timeline.from(
                line,
                {
                    duration,
                    ease: "power2.in",
                    scaleX: 0,
                    transformOrigin: "0 50%",
                },
                ">",
            );
        const arrive = (box) =>
            timeline
                .from(box, { duration: 0.12, ...unlit }, ">")
                .from(
                    box,
                    { duration: 0.3, ease: "back.out(3)", scale: 0.92 },
                    "<",
                );
        const quick = road("quick");
        heard(quick, 0.4);
        run(one(quick, "line"), 0.22);
        arrive(one(quick, "end"));

        const slow = road("slow");
        const [first, second] = all(slow, "line");
        const stop = one(slow, "stop");
        heard(slow, ">0.7");
        run(first, 0.3);
        arrive(stop);
        timeline.to(stop, {
            duration: 0.28,
            ease: "sine.inOut",
            repeat: 3,
            y: -5,
            yoyo: true,
        });
        run(second, 0.3);
        arrive(one(slow, "end"));
    },

    write(timeline, desk) {
        const pill = one(desk, "pill");
        const question = one(desk, "question");
        const sent = one(desk, "sent");
        timeline
            .set(question, { visibility: "visible" }, 0)
            .set(sent, { visibility: "hidden" }, 0)
            .from(
                pill,
                { duration: 0.4, ease: "back.out(1.6)", yPercent: -170 },
                0.3,
            )
            .from(
                pill.querySelectorAll("[data-words] span"),
                { duration: 0.12, opacity: 0.18, stagger: 0.17 },
                ">-0.05",
            )
            .from(
                one(desk, "letter").children,
                { duration: 0.1, opacity: 0.12, stagger: 0.09 },
                ">0.4",
            )
            .from(
                question,
                { duration: 0.5, ease: "back.out(1.5)", yPercent: 240 },
                ">0.3",
            )
            // It waits. Nothing is sent meanwhile.
            .set(question, { visibility: "hidden" }, ">1.8")
            .set(sent, { visibility: "visible" }, "<")
            .from(
                sent,
                { duration: 0.3, ease: "back.out(3)", scale: 0.92 },
                "<",
            );
    },

    pay(timeline, desk) {
        const hand = one(desk, "hand");
        const pack = one(desk, "pack");
        const level = one(desk, "level");
        timeline
            .set(hand, { opacity: 1, x: 24, y: 24 }, 0)
            .set(level, { width: "0%" }, 0)
            .set(pack, { backgroundColor: "#f3fff9" }, 0);
        go(timeline, desk, hand, pack, 0.4);
        press(timeline, hand, ">");
        timeline
            .to(pack, { backgroundColor: "#c5f6dc", duration: 0.12 }, "<")
            .to(
                level,
                { duration: 0.8, ease: "power3.out", width: "100%" },
                ">0.15",
            );
        all(desk, "use").forEach((use, n) => {
            timeline
                .to(
                    use,
                    {
                        backgroundColor: "#93dcff",
                        duration: 0.14,
                        repeat: 1,
                        repeatDelay: 0.4,
                        yoyo: true,
                    },
                    ">0.5",
                )
                .to(
                    level,
                    {
                        duration: 0.4,
                        ease: "power2.inOut",
                        width: n === 0 ? "95%" : "90%",
                    },
                    "<0.1",
                );
        });
        timeline.from(
            one(desk, "end"),
            { duration: 0.4, ease: "back.out(1.6)", yPercent: 170 },
            ">0.3",
        );
    },

    start(timeline, desk) {
        const end = one(desk, "end");
        for (const name of ["own", "cloud"]) {
            const way = desk.querySelector(`[data-way="${name}"]`);
            for (const step of all(way, "step"))
                timeline
                    .from(
                        step,
                        {
                            backgroundColor: "#06261b",
                            color: "#f3fff9",
                            duration: 0.15,
                        },
                        ">0.35",
                    )
                    .from(
                        step,
                        { duration: 0.3, ease: "back.out(3)", scale: 0.94 },
                        "<",
                    );
            timeline.to(
                end,
                { duration: 0.12, repeat: 1, scale: 1.08, yoyo: true },
                ">0.1",
            );
        }
    },

    local(timeline, desk) {
        const bars = one(desk, "voice").children;
        const models = all(desk, "model");
        const parcel = one(desk, "parcel");
        timeline
            .fromTo(
                bars,
                { scaleY: 0.15 },
                {
                    duration: 0.22,
                    repeat: 5,
                    scaleY: () => gsap.utils.random(0.3, 1),
                    stagger: { each: 0.03, from: "center" },
                    yoyo: true,
                },
                0.2,
            )
            .from(
                one(desk, "typed").children,
                { duration: 0.14, opacity: 0.12, stagger: 0.2 },
                0.9,
            );
        models.forEach((model, n) => {
            timeline
                .set(parcel, { opacity: 1, x: 0, y: 0 }, ">0.35")
                .to(parcel, {
                    duration: 0.5,
                    ease: "power2.in",
                    x: () =>
                        aim(desk, model, 0.04).x -
                        parcel.offsetLeft -
                        parcel.offsetWidth / 2,
                    y: () =>
                        aim(desk, model, 0.5, 0.5).y -
                        parcel.offsetTop -
                        parcel.offsetHeight / 2,
                })
                .call(() => {
                    for (const other of models)
                        other.classList.toggle("picked", other === model);
                })
                .set(parcel, { opacity: 0 })
                .from(
                    model,
                    { duration: 0.3, ease: "back.out(3)", scale: 0.94 },
                    "<",
                );
            if (n < models.length - 1) timeline.to({}, { duration: 0.5 });
        });
    },
};

/** The question waits for the visitor, the way it does in the program. */
const question = (figure) => {
    const desk = figure.querySelector(".desk");
    const box = one(desk, "question");
    const asked = one(desk, "asked");
    const hint = one(desk, "hint");
    const answers = one(desk, "answers");
    const row = one(desk, "target");
    const hand = one(desk, "hand");
    const ask = asked.textContent;
    const pill = one(desk, "pill");
    asked.setAttribute("aria-live", "polite");
    let intro;

    const reset = () => {
        box.classList.remove("done");
        asked.textContent = ask;
        hint.hidden = false;
        answers.hidden = false;
        row.classList.remove("gone");
    };
    const answer = (name) => {
        intro?.progress(1);
        box.classList.add("done");
        asked.textContent = answers.dataset[name];
        hint.hidden = true;
        row.classList.toggle("gone", name === "yes");
        answers.hidden = true;
        again.hidden = false;
        again.focus();
    };
    for (const span of all(answers, "answer")) {
        const button = document.createElement("button");
        button.type = "button";
        button.textContent = span.textContent;
        button.addEventListener("click", () => answer(span.dataset.answer));
        span.replaceChildren(button);
    }
    const again = document.createElement("button");
    again.type = "button";
    again.className = "toggle";
    again.textContent = figure.dataset.play;
    again.hidden = true;
    again.addEventListener("click", () => {
        reset();
        again.hidden = true;
        intro?.restart();
        box.querySelector("button").focus();
    });
    figure.querySelector("figcaption").append(" ", again);
    if (still) return;

    intro = gsap.timeline({ paused: true });
    intro.set(hand, { opacity: 1, x: 24, y: 24 }, 0);
    hear(intro, pill, 0.2);
    go(intro, desk, hand, row, ">0.2");
    intro
        .to(
            row,
            { backgroundColor: "#ffb938", color: "#06261b", duration: 0.12 },
            ">",
        )
        .from(
            box,
            { duration: 0.5, ease: "back.out(1.5)", yPercent: 240 },
            ">0.15",
        );
    ScrollTrigger.create({
        once: true,
        onEnter: () => intro.play(),
        start: "top 70%",
        trigger: figure,
    });
};

for (const figure of document.querySelectorAll("[data-demo]")) {
    const kind = figure.dataset.demo;
    if (kind === "ask") {
        question(figure);
        continue;
    }
    if (still) continue;
    const desk = figure.querySelector(".desk");
    let timeline;
    const draw = () => {
        // The last frame is what the markup holds, so a new drawing starts from there.
        timeline?.progress(1).revert();
        timeline = gsap.timeline({
            paused: true,
            repeat: -1,
            repeatDelay: 2.4,
        });
        scenes[kind](timeline, desk);
    };

    let stopped = false;
    let seen = false;
    const settle = () => timeline?.paused(stopped || !seen);
    const toggle = document.createElement("button");
    toggle.type = "button";
    toggle.className = "toggle";
    toggle.textContent = figure.dataset.pause;
    toggle.addEventListener("click", () => {
        stopped = !stopped;
        toggle.textContent = stopped
            ? figure.dataset.play
            : figure.dataset.pause;
        settle();
    });
    figure.querySelector("figcaption").append(" ", toggle);
    ScrollTrigger.create({
        end: "bottom 5%",
        onToggle: ({ isActive }) => {
            seen = isActive;
            settle();
        },
        start: "top 85%",
        trigger: figure,
    });
    // The pointer aims at places, and they move when the picture changes width.
    let width = 0;
    new ResizeObserver(([entry]) => {
        if (entry.contentRect.width === width) return;
        width = entry.contentRect.width;
        draw();
        settle();
    }).observe(desk);
}

if (!still) {
    for (const line of document.querySelectorAll("[data-pain] p"))
        gsap.from(line.children, {
            opacity: 0.2,
            scrollTrigger: {
                end: "bottom 55%",
                scrub: 0.4,
                start: "top 85%",
                trigger: line,
            },
            stagger: 0.1,
        });

    // Blocks land like a foot on a square: they drop a little and settle. They are readable the whole time.
    for (const block of document.querySelectorAll(
        ".feature .tell, .feature .demo, .pair > div, .plans > div, .use li, .film video, .dl-grid article",
    ))
        gsap.from(block, {
            duration: 0.6,
            ease: "back.out(1.7)",
            scrollTrigger: { once: true, start: "top 88%", trigger: block },
            y: 46,
        });
}

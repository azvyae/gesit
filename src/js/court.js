// The court: the pointer hops along the squares the way a request travels, waits on 4 with its steps held,
// and lets the visitor pick how it goes on: stay quiet (5, then 7) or speak again (6, then back to 1).
// The page is complete without this file. Under reduced motion nothing hops; picking 5 or 6 only marks squares.

const court = document.querySelector("[data-court]");
const token = document.querySelector("[data-token]");
const words = [...document.querySelectorAll(".said q span")];
const still = matchMedia("(prefers-reduced-motion: reduce)");

if (court && token) {
    const squares = new Map(
        [...court.querySelectorAll("[data-square]")].map((el) => [
            Number(el.dataset.square),
            el,
        ]),
    );
    let run = 0;
    let at = { x: 0, y: 0 };

    const wait = (ms) => new Promise((done) => setTimeout(done, ms));

    /** Where the pointer stands for a step: its square's top right corner, or the line two squares share. */
    const spot = (step) => {
        const boxes = step.map((n) => squares.get(n));
        const left = Math.min(...boxes.map((b) => b.offsetLeft));
        const right = Math.max(
            ...boxes.map((b) => b.offsetLeft + b.offsetWidth),
        );
        const top = Math.min(...boxes.map((b) => b.offsetTop));
        const bottom = Math.max(
            ...boxes.map((b) => b.offsetTop + b.offsetHeight),
        );
        const { offsetWidth: w, offsetHeight: h } = token;
        if (step.length > 1) {
            const across = boxes[0].offsetTop === boxes[1].offsetTop;
            return across
                ? { x: (left + right) / 2 - w / 2, y: top - h * 0.3 }
                : { x: right - w * 1.3, y: (top + bottom) / 2 - h / 2 };
        }
        return step[0] === 7
            ? { x: (left + right) / 2 - w / 2, y: top - h * 0.4 }
            : { x: right - w * 1.1, y: top - h * 0.35 };
    };

    const place = (x, y) => {
        token.style.transform = `translate(${x}px, ${y}px)`;
        at = { x, y };
    };

    const paint = (step, state) => {
        for (const [n, el] of squares) {
            if (step.includes(n)) el.dataset.state = state;
            else if (el.dataset.state) el.dataset.state = "past";
        }
    };

    const clear = () => {
        for (const el of squares.values()) delete el.dataset.state;
    };

    const hop = async (step, state = "on") => {
        const to = spot(step);
        if (still.matches) place(to.x, to.y);
        else {
            const lift = Math.min(at.y, to.y) - 46;
            const middle = (at.x + to.x) / 2;
            const flight = token.animate(
                [
                    {
                        transform: `translate(${at.x}px, ${at.y}px) scale(1.08, .9)`,
                    },
                    {
                        easing: "cubic-bezier(.5, 0, .9, .6)",
                        offset: 0.5,
                        transform: `translate(${middle}px, ${lift}px) scale(.97, 1.05)`,
                    },
                    {
                        offset: 0.84,
                        transform: `translate(${to.x}px, ${to.y + 7}px) scale(1.1, .88)`,
                    },
                    { transform: `translate(${to.x}px, ${to.y}px)` },
                ],
                { duration: 440, easing: "cubic-bezier(.1, .6, .4, 1)" },
            );
            place(to.x, to.y);
            await flight.finished.catch(() => {});
        }
        paint(step, state);
    };

    const hear = async (mine) => {
        for (const word of words) word.classList.add("unheard");
        for (const word of words) {
            await wait(130);
            if (mine !== run) return;
            word.classList.remove("unheard");
        }
    };

    /** Runs steps until another run takes over. */
    const play = async (steps) => {
        run += 1;
        const mine = run;
        for (const step of steps) {
            if (mine !== run) return;
            await step(mine);
        }
    };

    const start = [
        () => hop([1]),
        (mine) => (still.matches ? undefined : hear(mine)),
        () => wait(still.matches ? 0 : 500),
        () => hop([2, 3]),
        () => wait(still.matches ? 0 : 1000),
        () => hop([4], "held"),
    ];

    const choose = {
        5: [
            () => hop([5]),
            () => wait(still.matches ? 0 : 900),
            () => hop([7]),
        ],
        6: [
            () => hop([6], "dropped"),
            () => wait(still.matches ? 0 : 1300),
            clear,
            ...start,
        ],
    };

    for (const n of [5, 6]) {
        const title = squares.get(n).querySelector("h3");
        const button = document.createElement("button");
        button.type = "button";
        button.textContent = title.textContent;
        button.addEventListener("click", () => {
            for (const word of words) word.classList.remove("unheard");
            play(choose[n]);
        });
        title.replaceChildren(button);
    }

    const settle = () => {
        const current = [...squares].filter(
            ([, el]) => el.dataset.state && el.dataset.state !== "past",
        );
        const { x, y } = spot(current.length ? current.map(([n]) => n) : [1]);
        place(x, y);
    };

    document.documentElement.classList.add("js");
    settle();
    new ResizeObserver(settle).observe(court);

    if (still.matches) {
        hop([4], "held");
    } else {
        const seen = new IntersectionObserver(
            ([entry]) => {
                if (!entry.isIntersecting) return;
                seen.disconnect();
                play([() => wait(500), ...start]);
            },
            { threshold: 0.2 },
        );
        seen.observe(court);
    }
}

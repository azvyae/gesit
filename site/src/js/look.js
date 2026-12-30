// The button that turns the page light or dark. The choice is kept in this browser and nowhere else. Choosing what the
// system says anyway takes the choice back, so the page follows the system again.
const root = document.documentElement;
const button = document.querySelector("[data-look-button]");
const system = matchMedia("(prefers-color-scheme: dark)");
const still = matchMedia("(prefers-reduced-motion: reduce)");
const bars = [...document.querySelectorAll('meta[name="theme-color"]')];
const own = bars.map((bar) => bar.content);

const now = () => root.dataset.look ?? (system.matches ? "dark" : "light");

const settle = () => {
    const other = now() === "dark" ? "light" : "dark";
    button.setAttribute("aria-label", button.dataset[other]);
    // The browser's own bar follows the page, not the system.
    for (const [n, bar] of bars.entries())
        bar.content = root.dataset.look
            ? own[root.dataset.look === "dark" ? 1 : 0]
            : own[n];
};

const turn = () => {
    // Grounds and words change together: nothing fades on its own meanwhile.
    root.dataset.turning = "";
    requestAnimationFrame(() =>
        requestAnimationFrame(() => delete root.dataset.turning),
    );
    const next = now() === "dark" ? "light" : "dark";
    const mine = next !== (system.matches ? "dark" : "light");
    if (mine) root.dataset.look = next;
    else delete root.dataset.look;
    try {
        if (mine) localStorage.setItem("look", next);
        else localStorage.removeItem("look");
    } catch {
        // Without storage the choice holds for this page.
    }
    settle();
};

if (button) {
    settle();
    system.addEventListener("change", settle);
    button.addEventListener("click", () => {
        if (still.matches || !document.startViewTransition) turn();
        else document.startViewTransition(turn);
    });
}

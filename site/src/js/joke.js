// Lets the logos under the hero run past when they don't fit on one line. Pressing them stops and starts them.
const strip = document.querySelector("[data-strip]");

if (strip && !matchMedia("(prefers-reduced-motion: reduce)").matches) {
    const list = strip.querySelector("ul");
    const copy = list.cloneNode(true);
    copy.setAttribute("aria-hidden", "true");
    const toggle = document.createElement("button");
    toggle.type = "button";
    toggle.setAttribute("aria-label", strip.dataset.pause);
    toggle.setAttribute("aria-pressed", "false");
    toggle.addEventListener("click", () => {
        const paused = toggle.getAttribute("aria-pressed") === "true";
        toggle.setAttribute("aria-pressed", String(!paused));
    });
    const fit = () => {
        const moving = list.offsetWidth > strip.clientWidth + 1;
        strip.classList.toggle("moving", moving);
        if (!moving) {
            copy.remove();
            toggle.remove();
        } else if (!copy.isConnected) strip.append(copy, toggle);
    };
    // The list changes width too, once its typeface has arrived.
    const watch = new ResizeObserver(fit);
    watch.observe(strip);
    watch.observe(list);
}

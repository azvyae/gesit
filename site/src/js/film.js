// The demo film plays by itself, silent and without controls, while it is in view. A click on it starts it from the
// beginning with sound, and another click mutes it. What the narrator says is written below the picture the whole time.
// Without this file the browser's own controls are there; under reduced motion nothing plays until it is asked to.

const player = document.querySelector("[data-film]");

if (player) {
    const video = player.querySelector("video");
    const { off, on, pause, play } = player.dataset;
    const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
    let stopped = still;
    let seen = false;

    const button = (text) => {
        const made = document.createElement("button");
        made.type = "button";
        made.textContent = text;
        return made;
    };
    const cover = button("");
    const toggle = button(pause);
    toggle.className = "toggle";
    const hint = document.createElement("span");
    const row = document.createElement("p");
    row.className = "hint";
    row.append(hint, toggle);
    const spoken = document.createElement("p");
    spoken.className = "spoken";

    const show = () => {
        hint.textContent = video.muted ? on : off;
        cover.setAttribute("aria-label", hint.textContent);
        toggle.textContent = stopped ? play : pause;
    };
    const settle = () => {
        if (stopped || !seen) video.pause();
        // A browser may refuse to start by itself; then the first click does it.
        else video.play().catch(() => {});
        show();
    };

    video.controls = false;
    video.loop = true;
    video.muted = true;
    video.preload = "metadata";
    player.append(cover, spoken, row);

    cover.addEventListener("click", () => {
        if (video.muted) {
            video.currentTime = 0;
            stopped = false;
        }
        video.muted = !video.muted;
        settle();
    });
    toggle.addEventListener("click", () => {
        stopped = !stopped;
        settle();
    });

    const [track] = video.textTracks;
    track.mode = "hidden";
    track.addEventListener("cuechange", () => {
        spoken.textContent = track.activeCues?.[0]?.text ?? "";
    });

    new IntersectionObserver(
        ([entry]) => {
            seen = entry.isIntersecting;
            settle();
        },
        { threshold: 0.25 },
    ).observe(video);
    show();
}

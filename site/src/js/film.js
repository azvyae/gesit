// The browser's own player shows the film. This puts a button in the middle until it runs, and turns the subtitles on
// at that moment and not earlier, because a browser fetches them as soon as they are on.
for (const player of document.querySelectorAll("[data-film]")) {
    const video = player.querySelector("video");
    const button = player.querySelector("button");
    const picture = player.querySelector("img");
    // Chrome paints an empty player grey, over the picture. A poster it shows, and the browser has this one already.
    const settle = () => {
        video.poster = picture.src;
    };
    if (picture.complete) settle();
    else picture.addEventListener("load", settle, { once: true });

    button.hidden = false;
    button.addEventListener("click", () => {
        // After a film that did not come, a press asks for it once more. Never ask from the error itself: it comes again
        // at once and the browser would go on asking.
        if (video.networkState === HTMLMediaElement.NETWORK_NO_SOURCE)
            video.load();
        video.play().catch(() => {});
        video.focus();
    });
    video.addEventListener("play", () => {
        button.hidden = true;
    });
    // Once, so that somebody who turns them off keeps them off.
    video.addEventListener(
        "play",
        () => {
            video.textTracks[0].mode = "showing";
        },
        { once: true },
    );
    video.querySelector("source").addEventListener("error", () => {
        button.hidden = false;
    });
}

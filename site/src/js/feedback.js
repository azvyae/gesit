// The feedback form is PingPolls'. Nothing of it loads before the button is pressed; then it opens in a window over the
// page. Without this file the button is a link to the same form.

const button = document.querySelector("[data-feedback]");

const host = "https://pingpolls.com";

const make = ({ close, feedback, form, tab, wait }) => {
    const dialog = document.createElement("dialog");
    dialog.className = "ask";
    dialog.setAttribute("aria-label", feedback);
    const shut = document.createElement("button");
    shut.type = "button";
    shut.className = "button";
    shut.textContent = close;
    shut.addEventListener("click", () => dialog.close());
    // Only the ground around the window is the dialog itself.
    dialog.addEventListener("click", (event) => {
        if (event.target === dialog) dialog.close();
    });
    // The form as a plain frame. PingPolls' <pingpolls-container> needs an inline style, which this site's policy refuses.
    const frame = document.createElement("iframe");
    frame.title = feedback;
    frame.allow = "clipboard-write; fullscreen; microphone";
    frame.src = `${host}/embed/${form}?dynamicHeight=1&theme=light`;
    // Its questions show before they can be answered, so they stay covered until the form says it runs.
    const cover = document.createElement("p");
    cover.className = "ask-wait";
    const own = document.createElement("a");
    own.href = button.href;
    own.target = "_blank";
    own.rel = "noopener";
    own.textContent = tab;
    cover.append(wait, own);
    const ready = (event) => {
        if (event.origin !== host || event.source !== frame.contentWindow)
            return;
        cover.remove();
        window.removeEventListener("message", ready);
    };
    window.addEventListener("message", ready);
    const place = document.createElement("div");
    place.className = "ask-form";
    place.append(frame, cover);
    const head = document.createElement("div");
    head.className = "ask-head";
    const title = document.createElement("h2");
    title.textContent = feedback;
    head.append(title, shut);
    dialog.append(head, place);
    document.body.append(dialog);

    // Fits the frame to the conversation and keeps the answer above a phone's keyboard. The form works without it.
    const script = document.createElement("script");
    script.src = `${host}/pingpolls.js`;
    script.async = true;
    document.head.append(script);
    return dialog;
};

let dialog;
button?.addEventListener("click", (event) => {
    if (event.ctrlKey || event.metaKey || event.shiftKey) return;
    event.preventDefault();
    dialog ??= make(button.dataset);
    dialog.showModal();
});

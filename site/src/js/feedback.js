// The feedback form is PingPolls'. Nothing of it loads before the button is pressed; then it opens in a window over the
// page. Without this file the button is a link to the same form.

const button = document.querySelector("[data-feedback]");

/** The embed writes its size rules as an inline style, which this site's policy refuses, so they are given here. */
const fill = (form) => {
    const sheet = new CSSStyleSheet();
    sheet.replaceSync(
        ":host{display:block;height:100%}iframe{border:0;display:block;height:100%;width:100%}",
    );
    form.shadowRoot.adoptedStyleSheets = [sheet];
};

const make = ({ close, feedback, form }) => {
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
    const place = document.createElement("pingpolls-container");
    place.setAttribute("formid", form);
    place.setAttribute("title", feedback);
    const head = document.createElement("div");
    head.className = "ask-head";
    const title = document.createElement("h2");
    title.textContent = feedback;
    head.append(title, shut);
    dialog.append(head, place);
    document.body.append(dialog);

    const script = document.createElement("script");
    script.src = "https://pingpolls.com/pingpolls.js";
    script.async = true;
    script.addEventListener("load", () => fill(place));
    // Blocked or offline: leave the visitor with the form's own page.
    script.addEventListener("error", () => location.assign(button.href));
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

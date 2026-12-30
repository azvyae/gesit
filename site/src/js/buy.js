// The two prices of the buy page. Without this file the switch is a link to the same page with the other price first;
// with it the price changes in place, and the address and the link to the other language follow.
const offers = [...document.querySelectorAll("[data-offer]")];
const still = matchMedia("(prefers-reduced-motion: reduce)");

const show = (wanted, address) => {
    for (const offer of offers) offer.hidden = offer !== wanted;
    for (const link of document.querySelectorAll("a[hreflang]"))
        link.href = wanted.dataset.there;
    history.replaceState(null, "", address);
};

for (const offer of offers) {
    const other = offers.find((one) => one !== offer);
    const link = offer.querySelector("[data-switch]");
    link.addEventListener("click", (event) => {
        if (event.ctrlKey || event.metaKey || event.shiftKey) return;
        event.preventDefault();
        const change = () => {
            show(other, link.href);
            // The button that was pressed is gone; its twin takes its place for the keyboard.
            other.querySelector("[data-switch]").focus();
        };
        if (still.matches || !document.startViewTransition) change();
        else document.startViewTransition(change);
    });
}

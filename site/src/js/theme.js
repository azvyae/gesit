// Runs before the page is drawn, so a visitor who chose a look never sees the other one first. No choice means the
// system decides, which the stylesheet does alone.
try {
    const look = localStorage.getItem("look");
    if (look === "dark" || look === "light")
        document.documentElement.dataset.look = look;
} catch {
    // Storage is off: the system decides.
}

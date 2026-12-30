// The coupon page: coupon and email, the mailed code, done. The coupon is only taken with the last step.
import { ask, couponIn, digitsOf, isEmail } from "./redeem.js";

const card = document.querySelector("[data-coupon]");

if (card) {
    const steps = [...card.querySelectorAll("[data-step]")];
    const step = (name) => steps.find((one) => one.dataset.step === name);
    const [first, second] = [step("ask"), step("code")];
    const said = JSON.parse(card.dataset.said);
    const { service, busy } = card.dataset;
    /** The coupon and the address the last code was mailed for. */
    let asked;

    const clear = (form) => {
        form.querySelector("[data-wrong]").textContent = "";
        for (const field of form.querySelectorAll("input"))
            field.removeAttribute("aria-invalid");
        const buy = form.querySelector("[data-buy]");
        if (buy) buy.hidden = true;
    };

    const show = (name) => {
        for (const one of steps) one.hidden = one.dataset.step !== name;
        for (const place of card.querySelectorAll("[data-email]"))
            place.textContent = asked?.email ?? "";
        const now = step(name);
        (now.querySelector("input") ?? now.querySelector("h2")).focus();
    };

    /** Says what went wrong in a form, and puts the visitor where it can be put right. */
    const complain = (form, name, field) => {
        clear(form);
        form.querySelector("[data-wrong]").textContent = said[name];
        const buy = form.querySelector("[data-buy]");
        if (buy) buy.hidden = name !== "used_up";
        if (!field) return;
        form.elements[field].setAttribute("aria-invalid", "true");
        form.elements[field].focus();
    };

    /** Runs one question to the service with its button at rest, so nobody asks twice. */
    const during = async (button, work) => {
        if (card.ariaBusy === "true") return;
        const text = button.textContent;
        card.ariaBusy = "true";
        button.textContent = busy;
        try {
            await work();
        } finally {
            card.ariaBusy = "false";
            button.textContent = text;
        }
    };

    const typed = () => ({
        coupon: first.elements.coupon.value.trim(),
        email: first.elements.email.value.trim(),
    });
    /** Refusals about the coupon or the address belong to the first form, whenever they come. */
    const fields = {
        already_used: "email",
        bad_coupon: "coupon",
        bad_request: "email",
        used_up: "coupon",
    };

    const mail = (button, form, wanted) =>
        during(button, async () => {
            const refusal = await ask(`${service}/coupon/start`, wanted);
            if (!refusal) {
                asked = wanted;
                clear(second);
                second.elements.code.value = "";
                show("code");
            } else if (fields[refusal]) {
                show("ask");
                complain(first, refusal, fields[refusal]);
            } else complain(form, refusal);
        });

    first.addEventListener("submit", (event) => {
        event.preventDefault();
        clear(first);
        const wanted = typed();
        if (!wanted.coupon) return complain(first, "empty", "coupon");
        if (!isEmail(wanted.email))
            return complain(first, "bad_request", "email");
        mail(first.querySelector("button"), first, wanted);
    });

    second.addEventListener("submit", (event) => {
        event.preventDefault();
        clear(second);
        const code = digitsOf(second.elements.code.value);
        if (!code) return complain(second, "wrong_code", "code");
        during(second.querySelector("button"), async () => {
            const refusal = await ask(`${service}/coupon/finish`, {
                ...asked,
                code,
            });
            if (!refusal) show("done");
            else if (refusal === "already_owned") show("owned");
            // Here the service can only mean the digits.
            else if (refusal === "bad_request" || refusal === "wrong_code")
                complain(second, "wrong_code", "code");
            else if (fields[refusal]) {
                show("ask");
                complain(first, refusal, fields[refusal]);
            } else
                complain(
                    second,
                    refusal === "offline" ? "offline_finish" : refusal,
                );
        });
    });

    const again = second.querySelector("[data-new]");
    again.addEventListener("click", () => {
        clear(second);
        mail(again, second, asked);
    });
    second.querySelector("[data-back]").addEventListener("click", () => {
        clear(first);
        show("ask");
    });

    const brought = couponIn(
        location,
        (word) => document.getElementById(word) !== null,
    );
    if (brought) {
        first.elements.coupon.value = brought;
        // The page in the other language gets it too.
        for (const link of document.querySelectorAll("a[hreflang]"))
            link.search = new URLSearchParams({ c: brought });
    }
}

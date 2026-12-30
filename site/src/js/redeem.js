// Talks to the licence service about a coupon. Nothing here touches the page, so it is tested without one.

/** What the service calls a refusal that the page has a sentence for. */
const known = [
    "already_owned",
    "already_used",
    "bad_coupon",
    "bad_request",
    "no_code",
    "too_many",
    "used_up",
    "wrong_code",
];

/** Asks the service. Returns "" when it agreed, the name of its refusal, or "offline" when there was no real answer. */
export const ask = async (address, body, patience = 15000) => {
    try {
        const response = await fetch(address, {
            body: JSON.stringify(body),
            headers: { "Content-Type": "application/json" },
            method: "POST",
            signal: AbortSignal.timeout(patience),
        });
        // An answer that is not JSON comes from something in between.
        const { error } = await response.json();
        if (response.ok) return "";
        return known.includes(error) ? error : "unknown";
    } catch {
        return "offline";
    }
};

/** The coupon an address brings along as `?c=` or after `#`, or "". `isPlace` knows the page's own anchors. */
export const couponIn = ({ hash, search }, isPlace = () => false) => {
    let coupon = new URLSearchParams(search).get("c") ?? "";
    if (!coupon && hash.length > 1)
        try {
            const word = decodeURIComponent(hash.slice(1));
            if (!isPlace(word)) coupon = word;
        } catch {
            // Not an address anybody would write.
        }
    coupon = coupon.trim();
    return /^[a-z0-9][a-z0-9 _-]{2,63}$/i.test(coupon) ? coupon : "";
};

export const isEmail = (text) => /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(text.trim());
/** Six digits, however they were typed or pasted, or "". */
export const digitsOf = (text) => {
    const digits = text.replace(/[\s-]/g, "");
    return /^\d{6}$/.test(digits) ? digits : "";
};

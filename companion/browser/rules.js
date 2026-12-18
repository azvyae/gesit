// What can be decided without a page or a browser, so that `node --test` can
// check it. Used by the background script and, inside a page, by page.js: a
// plain script in both, so it leaves one object behind.
globalThis.GesitRules = (() => {
  // Fields that only the user fills in: passwords, codes sent to them, and
  // how they pay. Field names are written in many ways, so "cardNumber",
  // "card-number" and "card_number" are all read as "card number".
  const SECRET_WORDS = new RegExp(
    [
      "pass ?(word|wd|code|phrase)",
      "passwd|pwd",
      "kata ?sandi",
      "\\b(pin|otp|totp|cvv2?|cvc2?|csc|iban)\\b",
      "(one ?time|verification|security|auth(entication)?|2fa|mfa|recovery|backup) ?(code|key|token)",
      "kode ?(verifikasi|otp|keamanan)",
      "(credit|debit) ?card|kartu (kredit|debit)",
      "card ?(number|num|no|holder|code|expiry|exp)\\b|\\bcc ?(number|num|no|name|exp|csc|cvc|cvv)\\b|nomor kartu",
      "(expiry|expiration) ?(date|month|year)?\\b",
      "(account|routing) ?(number|no)\\b|nomor rekening|\\bswift\\b",
      "(seed|secret|recovery) ?(phrase|key)|private ?key",
    ].join("|"),
  );
  const SECRET_AUTOCOMPLETE = /(^|\s)(current-password|new-password|one-time-code|cc-[a-z-]+)(\s|$)/;

  const words = (text) =>
    String(text || "")
      .replace(/([a-z])([A-Z])/g, "$1 $2")
      .replace(/[^\p{L}\p{N}]+/gu, " ")
      .trim()
      .toLowerCase();

  /** Whether a field is one that only the user fills in. */
  function isSecret({ type, autocomplete, name, id, label, placeholder, masked }) {
    if (String(type).toLowerCase() === "password" || masked) return true;
    if (SECRET_AUTOCOMPLETE.test(String(autocomplete || "").toLowerCase())) return true;
    return [name, id, label, placeholder].some((text) => SECRET_WORDS.test(words(text)));
  }

  /** The address to open. Only pages of the web: no files, no scripts. */
  function webAddress(input) {
    let url = String(input ?? "").trim();
    if (!url) throw new Error("Give an address.");
    // "localhost:3000" is a host and a port, not a scheme.
    if (!/^[a-z][a-z0-9+.-]*:/i.test(url) || /^[\w.-]+:\d+([/?#]|$)/.test(url))
      url = (/^(localhost|127\.0\.0\.1)\b/i.test(url) ? "http://" : "https://") + url;
    if (!URL.canParse(url)) throw new Error("That is not an address.");
    const { protocol, href } = new URL(url);
    if (protocol !== "http:" && protocol !== "https:") throw new Error(`Addresses with ${protocol} are not opened.`);
    return href;
  }

  const KEYS = {
    Enter: { keyCode: 13, code: "Enter", text: "\r" },
    Tab: { keyCode: 9, code: "Tab" },
    Escape: { keyCode: 27, code: "Escape" },
    Backspace: { keyCode: 8, code: "Backspace" },
    Delete: { keyCode: 46, code: "Delete" },
    ArrowUp: { keyCode: 38, code: "ArrowUp" },
    ArrowDown: { keyCode: 40, code: "ArrowDown" },
    ArrowLeft: { keyCode: 37, code: "ArrowLeft" },
    ArrowRight: { keyCode: 39, code: "ArrowRight" },
    PageUp: { keyCode: 33, code: "PageUp" },
    PageDown: { keyCode: 34, code: "PageDown" },
    Home: { keyCode: 36, code: "Home" },
    End: { keyCode: 35, code: "End" },
    Space: { keyCode: 32, code: "Space", text: " ", key: " " },
  };

  function key(name) {
    if (!Object.hasOwn(KEYS, name)) throw new Error(`There is no key ${name} here. Use one of: ${Object.keys(KEYS).join(", ")}`);
    return { key: name, ...KEYS[name] };
  }

  function ref(value) {
    if (!/^r\d+$/.test(value ?? "")) throw new Error("ref must look like r12, from browser_read_page or browser_find.");
    return value;
  }

  /** A number between two others; `usual` where none was given. */
  function within(value, least, most, usual) {
    const number = value === undefined || value === null ? usual : Number(value);
    return Number.isFinite(number) ? Math.min(Math.max(number, least), most) : usual;
  }

  function cut(text, most) {
    return text.length > most ? `${text.slice(0, most)}\n… cut off at ${most} characters` : text;
  }

  /** What is written down about a target, to see later that it is the same. */
  const mark = ({ kind, label, submits, site }) => JSON.stringify([kind, label, submits, site]);

  /** The browser's name, from what it says about itself. */
  function browserName(brands, agent) {
    const names = (brands || []).map((brand) => brand.brand);
    for (const [brand, name] of [
      ["Microsoft Edge", "Edge"],
      ["Brave", "Brave"],
      ["Google Chrome", "Chrome"],
      ["Chromium", "Chromium"],
    ])
      if (names.includes(brand)) return name;
    return /Firefox\//.test(agent || "") ? "Firefox" : "Browser";
  }

  /** Whether the companion can work a tab with this address: a page of the
   * web, or an empty new tab, which it can send somewhere. The browser's own
   * pages (settings, extensions) and files are out of its reach. */
  function workable(url) {
    const address = String(url || "");
    if (/^https?:\/\//i.test(address)) return true;
    return /^(chrome|edge|brave|vivaldi|opera):\/\/(newtab|new-tab-page)\/?$|^about:(newtab|home|blank)$/i.test(address);
  }

  /** The tab to go to among `ids` (in the order the browser shows them),
   * from the one in front: "next", "previous", or a tab's id. A tab in front
   * that is none of them counts as standing before the first. */
  function otherTab(ids, front, to) {
    if (!ids.length) throw new Error("There are no tabs you may use yet. Use tab_open.");
    if (to !== "next" && to !== "previous") {
      const wanted = Number(to);
      if (!ids.includes(wanted)) throw new Error(`Tab ${to} is not one you may use. tabs_list says which are.`);
      return wanted;
    }
    const at = ids.indexOf(front);
    if (at < 0) return to === "next" ? ids[0] : ids.at(-1);
    return ids[(at + (to === "next" ? 1 : ids.length - 1)) % ids.length];
  }

  return { isSecret, webAddress, key, ref, within, cut, mark, browserName, workable, otherTab };
})();

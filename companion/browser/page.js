// What runs inside a page, beside its own scripts and out of their sight. It
// is put there, after rules.js, each time a tool needs it.
globalThis.GesitPage = (() => {
  const rules = globalThis.GesitRules;
  const REF = "data-gesit-ref";
  const INTERACTIVE =
    'a[href],button,input:not([type=hidden]),select,textarea,summary,[role=button],[role=link],[role=checkbox],[role=radio],[role=tab],[role=menuitem],[role=switch],[role=combobox],[role=textbox],[role=option],[contenteditable=""],[contenteditable=true],[contenteditable=plaintext-only]';
  const TEXT = "h1,h2,h3,h4,h5,h6,p,li,td,th,blockquote,pre,figcaption,dt,dd";

  const clean = (text, most = 100) => (text || "").replace(/\s+/g, " ").trim().slice(0, most);
  const isField = (el) => /^(INPUT|TEXTAREA|SELECT)$/.test(el.tagName) || el.isContentEditable;
  // Also the ones a page keeps to itself, for a field may be in there.
  const shadow = (el) => el.openOrClosedShadowRoot ?? globalThis.chrome?.dom?.openOrClosedShadowRoot?.(el) ?? el.shadowRoot;

  function visible(el) {
    const box = el.getBoundingClientRect();
    if (box.width < 1 || box.height < 1) return false;
    const style = getComputedStyle(el);
    return style.visibility !== "hidden" && style.display !== "none" && style.opacity !== "0";
  }

  function secret(el) {
    if (!isField(el)) return false;
    return rules.isSecret({
      type: el.type,
      autocomplete: el.getAttribute("autocomplete"),
      name: el.getAttribute("name"),
      id: el.id,
      label: el.getAttribute("aria-label") || el.labels?.[0]?.innerText,
      placeholder: el.getAttribute("placeholder"),
      masked: !["none", "", undefined].includes(getComputedStyle(el).webkitTextSecurity),
    });
  }

  const label = (el) =>
    clean(
      el.getAttribute("aria-label") ||
        el.labels?.[0]?.innerText ||
        el.getAttribute("placeholder") ||
        el.getAttribute("title") ||
        el.getAttribute("alt") ||
        el.innerText ||
        (/^(submit|button|reset)$/.test(el.type) ? el.value || el.type : "") ||
        el.querySelector?.("img[alt],svg [aria-label]")?.getAttribute("alt") ||
        el.querySelector?.("title")?.textContent ||
        (secret(el) ? "" : el.value),
    );

  const role = (el) =>
    el.getAttribute("role") ||
    { A: "link", BUTTON: "button", SELECT: "select", TEXTAREA: "textarea", SUMMARY: "summary" }[el.tagName] ||
    (el.tagName === "INPUT" ? `input:${el.type}` : el.isContentEditable ? "editable" : el.tagName.toLowerCase());

  function ref(el) {
    let name = el.getAttribute(REF);
    if (!name) {
      globalThis.gesitRefs = (globalThis.gesitRefs || 0) + 1;
      el.setAttribute(REF, (name = `r${globalThis.gesitRefs}`));
    }
    return name;
  }

  function line(el) {
    let text = `[${ref(el)}] ${role(el)} "${label(el)}"`;
    if (el.tagName === "A") text += ` -> ${clean(el.getAttribute("href"), 80)}`;
    if (/^(INPUT|TEXTAREA|SELECT)$/.test(el.tagName)) {
      if (secret(el)) text += `${el.value ? " value=[hidden]" : ""} (for the user to fill in)`;
      else if (el.type === "checkbox" || el.type === "radio") text += el.checked ? " checked" : " unchecked";
      else if (el.value) text += ` value="${clean(el.value, 60)}"`;
    }
    if (el.disabled || el.getAttribute("aria-disabled") === "true") text += " disabled";
    const box = el.getBoundingClientRect();
    if (box.bottom < 0 || box.top > innerHeight) text += " (off-screen)";
    return text;
  }

  function page(lines, most) {
    const below = Math.max(0, document.documentElement.scrollHeight - innerHeight);
    const head = `${document.title}\n${location.href}\npage ${innerWidth}x${innerHeight}, scrolled ${Math.round(scrollY)} of ${below}`;
    return rules.cut(`${head}\n\n${lines.join("\n")}`, most);
  }

  function outline(all, most) {
    const lines = [];
    for (const el of document.querySelectorAll(all ? `${INTERACTIVE},${TEXT}` : INTERACTIVE)) {
      if (!visible(el)) continue;
      if (el.matches(INTERACTIVE)) {
        const outer = el.parentElement?.closest(INTERACTIVE);
        if (!outer) lines.push(line(el));
        continue;
      }
      if (el.closest(INTERACTIVE) || el.querySelector(TEXT)) continue;
      const text = clean(el.innerText, 300);
      if (text) lines.push(/^H\d$/.test(el.tagName) ? `${"#".repeat(+el.tagName[1])} ${text}` : text);
    }
    return page(lines, most);
  }

  function find(query, most) {
    const wanted = query.toLowerCase();
    const found = new Map();
    for (const el of document.querySelectorAll(INTERACTIVE)) {
      if (found.size >= 25) break;
      if (visible(el) && label(el).toLowerCase().includes(wanted)) found.set(el, line(el));
    }
    for (const el of document.querySelectorAll(`${TEXT},span,div,label`)) {
      if (found.size >= 25) break;
      const own = [...el.childNodes].filter((node) => node.nodeType === 3).map((node) => node.textContent).join(" ");
      if (!own.toLowerCase().includes(wanted) || !visible(el)) continue;
      const target = el.closest(INTERACTIVE) || el;
      if (!found.has(target)) found.set(target, target === el ? `[${ref(el)}] text "${clean(el.innerText, 160)}"` : line(target));
    }
    return page(found.size ? [...found.values()] : [`Nothing visible matches "${query}".`], most);
  }

  const text = (most) => rules.cut(`${document.title}\n${location.href}\n\n${document.body?.innerText ?? ""}`, most);

  function scroll(direction, amount, name) {
    if (name) byRef(name).scrollIntoView({ block: "center", behavior: "instant" });
    else if (direction === "top") scrollTo(0, 0);
    else if (direction === "bottom") scrollTo(0, document.documentElement.scrollHeight);
    else scrollBy({ top: (direction === "up" ? -1 : 1) * (amount || innerHeight * 0.8), behavior: "instant" });
    return `Scrolled to ${Math.round(scrollY)} of ${Math.max(0, document.documentElement.scrollHeight - innerHeight)}.`;
  }

  function byRef(name) {
    const el = document.querySelector(`[${REF}="${name}"]`);
    if (!el) throw new Error(`There is no element ${name} on this page any more. Read the page again.`);
    return el;
  }

  /** The element that has the keys. */
  function active() {
    let el = document.activeElement;
    for (let inner; el && (inner = shadow(el)?.activeElement); ) el = inner;
    return el;
  }

  /** The element at a point. */
  function at(x, y) {
    let el = document.elementFromPoint(x, y);
    for (let inner; el && (inner = shadow(el)?.elementFromPoint?.(x, y)) && inner !== el; ) el = inner;
    return el;
  }

  /** Where an element is clicked, once it is in view with nothing over it. */
  function point(name) {
    const el = byRef(name);
    el.scrollIntoView({ block: "center", inline: "center", behavior: "instant" });
    const box = el.getBoundingClientRect();
    const [x, y] = [box.left + box.width / 2, box.top + box.height / 2];
    const hit = at(x, y);
    const own = hit && (el.contains(hit) || hit.contains(el) || [...(el.labels || [])].some((label) => label.contains(hit)) || el.contains(hit.getRootNode().host));
    if (!own) throw new Error(`${name} cannot be clicked: ${hit ? `"${label(hit)}" lies over it` : "it is out of sight"}.`);
    return { x, y };
  }

  /** A form that only looks something up: sending it changes nothing. */
  const searches = (form) =>
    !!form.closest("[role=search]") || !!form.querySelector("input[type=search],[role=searchbox]") || (form.method === "get" && form.querySelectorAll("input:not([type=hidden]),textarea").length === 1);

  /** What is about to be pressed, for Gesit to judge. */
  function about(el, enter) {
    const site = location.host;
    const done = (target) => ({ ...target, mark: rules.mark(target) });
    if (!el || el === document.body || el === document.documentElement) return done({ label: "", kind: "other", submits: false, site });
    // What is in there is out of reach from here.
    if (/^(IFRAME|FRAME|OBJECT|EMBED)$/.test(el.tagName)) return done({ label: label(el), kind: "frame", submits: false, site });
    const part = el.closest?.(INTERACTIVE) ?? el.closest?.("label")?.control ?? el;
    const button = part.matches("button,input[type=submit],input[type=image],input[type=button],input[type=reset],[role=button],[role=menuitem],summary");
    const editor = part.tagName === "TEXTAREA" || part.isContentEditable || part.getAttribute("role") === "textbox";
    const link = part.matches("a[href],[role=link]");
    const kind = button ? "button" : editor ? "editor" : link ? "link" : isField(part) ? "field" : "other";
    const form = part.form ?? part.closest("form");
    const sends = button ? /^(submit|image)$/.test(part.type) : enter && kind === "field" && !/^(checkbox|radio)$/.test(part.type);
    return done({ label: label(part), kind, submits: !!form && sends && !searches(form), site });
  }

  function target(tool, args) {
    if (tool === "click") {
      const { x, y } = args.ref ? point(args.ref) : args;
      return { x, y, target: about(at(x, y), false) };
    }
    return { target: about(args.ref ? byRef(args.ref) : active(), true) };
  }

  /** Puts the keys in a field, with what it holds selected if it is to go. */
  function focus(name, clear) {
    const el = name ? byRef(name) : active();
    if (!el) throw new Error("No field has the keys. Click one first, or give its ref.");
    if (secret(el)) throw new Error("This field is for the user to fill in: Gesit does not type passwords, codes or payment details. Ask them.");
    if (name) {
      el.scrollIntoView({ block: "center", behavior: "instant" });
      el.focus();
      const now = active();
      if (now !== el && !el.contains(now) && !el.contains(now?.getRootNode()?.host)) throw new Error(`${name} does not take text.`);
    }
    if (!clear) return;
    if (typeof el.select === "function") el.select();
    else if (el.isContentEditable) getSelection().selectAllChildren(el);
  }

  /** Whether the keys are in a field for the user, or in a frame. Asked of
   * every frame of the page. */
  function keys() {
    const el = active();
    return { top: window === window.top, secret: !!el && secret(el), frame: !!el && /^(IFRAME|FRAME|OBJECT|EMBED)$/.test(el.tagName) };
  }

  // --- Where the browser has no debugger (Firefox) --------------------------

  function press(x, y, button, count) {
    const el = at(x, y);
    if (!el) throw new Error("There is nothing at that point.");
    const which = { left: 0, middle: 1, right: 2 }[button] ?? 0;
    const event = (kind, detail, Kind = MouseEvent) =>
      new Kind(kind, { bubbles: true, cancelable: true, composed: true, view: window, clientX: x, clientY: y, button: which, detail });
    for (let n = 1; n <= count; n++) {
      el.dispatchEvent(event("pointerdown", n, PointerEvent));
      if (el.dispatchEvent(event("mousedown", n))) (el.closest("input,textarea,select,button,a[href],[tabindex],[contenteditable]") ?? document.activeElement)?.focus?.();
      el.dispatchEvent(event("pointerup", n, PointerEvent));
      el.dispatchEvent(event("mouseup", n));
      if (which === 0) el.dispatchEvent(event("click", n));
      else el.dispatchEvent(event(which === 2 ? "contextmenu" : "auxclick", n));
    }
    if (count === 2) el.dispatchEvent(event("dblclick", 2));
  }

  function insert(text) {
    const el = active();
    if (!el || !isField(el)) throw new Error("No field has the keys. Click one first, or give its ref.");
    if (document.execCommand("insertText", false, text)) return;
    if (typeof el.setRangeText !== "function") throw new Error("The text could not be put in this field.");
    el.setRangeText(text, el.selectionStart, el.selectionEnd, "end");
    el.dispatchEvent(new InputEvent("input", { bubbles: true, inputType: "insertText", data: text }));
  }

  function key({ key, code, keyCode }) {
    const el = active() ?? document.body;
    const send = (kind) => el.dispatchEvent(new KeyboardEvent(kind, { key, code, keyCode, which: keyCode, bubbles: true, cancelable: true, composed: true }));
    if (send("keydown")) {
      // What the browser itself would do for a real key.
      if (code === "Enter" && el.tagName === "INPUT") el.form?.requestSubmit();
      else if ((code === "Enter" || code === "Space") && el.matches("button,summary,a[href],input[type=checkbox],input[type=radio]")) el.click();
      else if (code === "Enter" && (el.isContentEditable || el.tagName === "TEXTAREA")) document.execCommand("insertLineBreak");
      else if (code === "Space" && isField(el)) insert(" ");
      else if (code === "Backspace") document.execCommand("delete");
      else if (code === "Delete") document.execCommand("forwardDelete");
      else if (code === "PageUp" || code === "PageDown") scroll(code === "PageUp" ? "up" : "down");
      else if ((code === "Home" || code === "End") && !isField(el)) scroll(code === "Home" ? "top" : "bottom");
      else if (code === "Tab") {
        const stops = [...document.querySelectorAll("a[href],button,input:not([type=hidden]),select,textarea,[tabindex]")].filter((el) => el.tabIndex >= 0 && !el.disabled && visible(el));
        stops[(stops.indexOf(el) + 1) % stops.length]?.focus();
      }
    }
    send("keyup");
  }

  const size = () => ({ width: innerWidth, height: innerHeight });

  return { outline, find, text, scroll, target, focus, keys, press, insert, key, size };
})();

// `node --test companion/*.test.js`
const assert = require("node:assert/strict");
const { test } = require("node:test");
require("./browser/rules.js");
const rules = globalThis.GesitRules;

test("fields for passwords, codes and payment are known", () => {
  for (const field of [
    { type: "password" },
    { type: "text", masked: true },
    { autocomplete: "section-a billing cc-number" },
    { autocomplete: "one-time-code" },
    { autocomplete: "new-password" },
    { name: "cardNumber" },
    { name: "card_number" },
    { id: "cc-exp" },
    { name: "cvv" },
    { label: "Security code" },
    { label: "Kata sandi" },
    { placeholder: "OTP" },
    { label: "PIN" },
    { label: "Expiry date" },
    { label: "Recovery phrase" },
    { name: "userPassword" },
  ])
    assert.equal(rules.isSecret(field), true, JSON.stringify(field));
});

test("ordinary fields are left alone", () => {
  for (const field of [
    { type: "text", name: "q", label: "Search" },
    { type: "email", autocomplete: "email", label: "Email address" },
    { name: "shipping_address", label: "Address" },
    { label: "Opinion" },
    { label: "Spinning speed" },
    { name: "postcode", label: "Post code" },
    { label: "Discount code" },
    { label: "Business card text" },
    { label: "Photo credit" },
    { label: "Message" },
    {},
  ])
    assert.equal(rules.isSecret(field), false, JSON.stringify(field));
});

test("only pages of the web are opened", () => {
  assert.equal(rules.webAddress("example.com"), "https://example.com/");
  assert.equal(rules.webAddress(" http://example.com/a "), "http://example.com/a");
  assert.equal(rules.webAddress("localhost:3000/x"), "http://localhost:3000/x");
  for (const wrong of ["javascript:alert(1)", "file:///etc/passwd", "chrome://settings", "data:text/html,x", "about:config", "", undefined, "http://"]) assert.throws(() => rules.webAddress(wrong), undefined, String(wrong));
});

test("keys and refs are checked", () => {
  assert.equal(rules.key("Space").key, " ");
  assert.equal(rules.key("Enter").key, "Enter");
  assert.throws(() => rules.key("constructor"));
  assert.equal(rules.ref("r12"), "r12");
  for (const wrong of ['r1"]', "12", undefined]) assert.throws(() => rules.ref(wrong));
});

test("numbers stay in their range and text in its length", () => {
  assert.equal(rules.within(undefined, 0, 10, 5), 5);
  assert.equal(rules.within("x", 0, 10, 5), 5);
  assert.equal(rules.within(99, 0, 10, 5), 10);
  assert.equal(rules.cut("abc", 3), "abc");
  assert.match(rules.cut("abcd", 3), /^abc\n… cut off/);
});

test("a target that changed has another mark", () => {
  const target = { kind: "button", label: "Next", submits: false, site: "a.example" };
  assert.equal(rules.mark(target), rules.mark({ ...target }));
  for (const change of [{ label: "Pay" }, { submits: true }, { site: "b.example" }, { kind: "link" }]) assert.notEqual(rules.mark(target), rules.mark({ ...target, ...change }));
});

test("the companion knows which tabs it can work", () => {
  for (const url of ["https://example.com/", "http://localhost:3000/x", "chrome://newtab/", "chrome://new-tab-page/", "edge://newtab/", "about:newtab", "about:blank"]) assert.equal(rules.workable(url), true, url);
  for (const url of ["chrome://extensions/", "chrome://settings", "file:///home/u/a.html", "about:config", "chrome-extension://abc/popup.html", "view-source:https://a.b/", "", undefined]) assert.equal(rules.workable(url), false, String(url));
});

test("the next and the previous tab go round among the agent's own", () => {
  const ids = [4, 7, 9];
  assert.equal(rules.otherTab(ids, 4, "next"), 7);
  assert.equal(rules.otherTab(ids, 9, "next"), 4);
  assert.equal(rules.otherTab(ids, 4, "previous"), 9);
  assert.equal(rules.otherTab(ids, 7, "previous"), 4);
  // From a tab of the user's own: the first, or the last.
  assert.equal(rules.otherTab(ids, 1, "next"), 4);
  assert.equal(rules.otherTab(ids, 1, "previous"), 9);
  assert.equal(rules.otherTab(ids, 1, "7"), 7);
  assert.throws(() => rules.otherTab(ids, 4, 1), /not one you may use/);
  assert.throws(() => rules.otherTab([], 4, "next"), /no tabs/);
});

test("browsers are told apart", () => {
  const brands = (...names) => names.map((brand) => ({ brand }));
  assert.equal(rules.browserName(brands("Chromium", "Google Chrome")), "Chrome");
  assert.equal(rules.browserName(brands("Chromium", "Microsoft Edge")), "Edge");
  assert.equal(rules.browserName(brands("Brave", "Chromium")), "Brave");
  assert.equal(rules.browserName(brands("Not A Brand", "Chromium")), "Chromium");
  assert.equal(rules.browserName(undefined, "Mozilla/5.0 Gecko/20100101 Firefox/140.0"), "Firefox");
});

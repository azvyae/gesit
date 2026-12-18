// Tries the companion in a real Chrome: without a window, with a profile of
// its own that is thrown away, with the real `gesit browser-host` between, and
// with this script in Gesit's place.
//
//   cargo build && node companion/try-in-chrome.js <an empty folder> [chrome]
//
// It reaches nothing else: its pages come from this script, and Gesit's socket
// is looked for in that folder, not where a running Gesit has it.
const assert = require("node:assert/strict");
const { spawn } = require("node:child_process");
const fs = require("node:fs");
const http = require("node:http");
const net = require("node:net");
const path = require("node:path");
const readline = require("node:readline");

const [folder, chrome = "google-chrome"] = process.argv.slice(2);
if (!folder || (fs.existsSync(folder) && fs.readdirSync(folder).length)) {
  console.error("Give an empty folder to work in.");
  process.exit(2);
}
const at = (...parts) => path.join(path.resolve(folder), ...parts);
const extension = path.join(__dirname, "browser");
const gesit = path.join(__dirname, "..", "target", "debug", "gesit");
const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

const PAGE = `<!doctype html><title>Try it</title>
<h1>Orders</h1>
<form onsubmit="event.preventDefault(); document.title = 'sent ' + this.name.value">
  <label>Name <input name="name"></label>
  <label>Password <input type="password" name="pw"></label>
  <label>Card number <input name="cardNumber" value="4242"></label>
  <button>Pay now</button>
</form>
<button id="next" onclick="document.title = 'next ' + event.isTrusted">Next</button>
<button id="covered">Under</button>
<div style="position:relative"><button style="width:200px">Hidden one</button>
  <div style="position:absolute;inset:0;background:#ccc">A notice</div></div>
<iframe srcdoc="<input autocomplete='cc-number' autofocus>" title="Payment"></iframe>
<p style="margin-top:3000px">The end</p>`;

/** Gesit's side: waits for the browser's host and calls the tools. */
function daemon(file) {
  let nextId = 1;
  const waiting = new Map();
  let arrived;
  const connected = new Promise((done) => (arrived = done));
  // What the companion says of the window in front, newest last.
  const fronts = [];
  const call = (socket) => (name, args = {}) =>
    new Promise((resolve, reject) => {
      const id = nextId++;
      const timer = setTimeout(() => reject(new Error(`${name} took too long`)), 30_000);
      waiting.set(id, (answer) => {
        clearTimeout(timer);
        if (answer.ok) resolve(answer);
        else reject(new Error(answer.error));
      });
      socket.write(`${JSON.stringify({ type: "tool", id, name, args })}\n`);
    });
  fs.mkdirSync(path.dirname(file), { recursive: true, mode: 0o700 });
  const server = net.createServer((socket) => {
    readline.createInterface({ input: socket }).on("line", (line) => {
      const message = JSON.parse(line);
      if (message.type === "result") return waiting.get(message.id)?.(message);
      if (message.type === "front") return fronts.push(message);
      socket.write(`${JSON.stringify({ type: "ready", version: "test" })}\n`);
      arrived({ hello: message, call: call(socket) });
    });
    socket.on("error", () => {});
  });
  return new Promise((done) => server.listen(file, () => done({ connected, fronts, close: () => server.close() })));
}

/** Chrome's own control, over a pair of pipes. */
function control(child) {
  let nextId = 1;
  let rest = "";
  const waiting = new Map();
  const events = [];
  child.stdio[4].on("data", (data) => {
    rest += data;
    for (let end; (end = rest.indexOf("\0")) >= 0; rest = rest.slice(end + 1)) {
      const message = JSON.parse(rest.slice(0, end));
      if (!message.id) events.push(message);
      else if (message.error) waiting.get(message.id)?.reject(new Error(message.error.message));
      else waiting.get(message.id)?.resolve(message.result);
    }
  });
  const send = (method, params = {}, sessionId) =>
    new Promise((resolve, reject) => {
      const id = nextId++;
      waiting.set(id, { resolve, reject });
      child.stdio[3].write(`${JSON.stringify({ id, method, params, sessionId })}\0`);
    });
  return { send, events };
}

async function main() {
  const run = at("run");
  const host = at("profile", "NativeMessagingHosts");
  fs.mkdirSync(host, { recursive: true });
  const manifest = JSON.parse(fs.readFileSync(path.join(extension, "manifest.json")));
  const id = [...require("node:crypto").createHash("sha256").update(Buffer.from(manifest.key, "base64")).digest().subarray(0, 16)].map((byte) => String.fromCharCode(97 + (byte >> 4), 97 + (byte & 15))).join("");
  const name = "io.github.azvyae.gesit";
  fs.writeFileSync(path.join(host, `${name}.json`), JSON.stringify({ name, description: "Gesit", path: gesit, type: "stdio", allowed_origins: [`chrome-extension://${id}/`] }));

  const gesitSide = await daemon(path.join(run, "gesit", "gesit.sock"));
  const pages = http.createServer((_, answer) => answer.setHeader("content-type", "text/html").end(PAGE));
  await new Promise((done) => pages.listen(0, "127.0.0.1", done));
  const address = `http://127.0.0.1:${pages.address().port}/`;

  const child = spawn(chrome, ["--headless=new", "--remote-debugging-pipe", "--enable-unsafe-extension-debugging", `--user-data-dir=${at("profile")}`, "--no-first-run", "--no-default-browser-check", "--disable-gpu", "--disable-sync", "--disable-component-update", "--password-store=basic", "--window-size=1000,700", "about:blank"], {
    stdio: ["ignore", "ignore", "ignore", "pipe", "pipe"],
    env: { ...process.env, XDG_RUNTIME_DIR: run, HOME: at("home"), DISPLAY: "", WAYLAND_DISPLAY: "", DBUS_SESSION_BUS_ADDRESS: "disabled:" },
  });
  fs.mkdirSync(at("home"), { recursive: true });
  const { send, events } = control(child);
  try {
    const loaded = await send("Extensions.loadUnpacked", { path: extension });
    assert.equal(loaded.id, id, "the id that the host lets in");
    const { hello, call } = await Promise.race([gesitSide.connected, sleep(20_000).then(() => Promise.reject(new Error("the companion never came")))]);
    console.log("connected:", JSON.stringify(hello));

    const { targetInfos } = await send("Target.getTargets");
    const worker = targetInfos.find((target) => target.type === "service_worker" && target.url.includes(id));
    const { sessionId } = await send("Target.attachToTarget", { targetId: worker.targetId, flatten: true });
    await send("Runtime.enable", {}, sessionId);

    const refused = async (what, name, args, why) => {
      await assert.rejects(call(name, args), why, what);
      console.log("refused:", what);
    };
    assert.match((await call("tabs_list")).text, /no tabs you may use/);
    const other = targetInfos.find((target) => target.type === "page");
    assert.ok(other, "a tab of the user's own");
    await refused("a tab outside the group", "read_page", { tabId: 1 }, /not one you may use/);
    await refused("a file", "tab_open", { url: "file:///etc/passwd" }, /not opened/);

    const opened = (await call("tab_open", { url: address })).text;
    const tabId = Number(/tab (\d+)/.exec(opened)[1]);
    assert.match((await call("tabs_list")).text, new RegExp(`^${tabId} \\(current\\)`));
    const page = (await call("read_page", { filter: "all" })).text;
    console.log(page);
    assert.ok(!page.includes("4242"), "what is in a field for payment stays there");
    const ref = (label) => new RegExp(`\\[(r\\d+)\\][^\\n]*"${label}`).exec(page)[1];
    const title = async () => /Try it|sent .*|next .*/.exec((await call("tabs_list")).text)[0];

    await refused("a password", "type", { ref: ref("Password"), text: "x" }, /user to fill in/);
    await refused("a card number", "type", { ref: ref("Card number"), text: "x" }, /user to fill in/);
    await refused("what is covered", "click", { ref: ref("Hidden one") }, /lies over it/);
    await refused("scripts", "javascript", { code: "1" }, /JavaScript is off/);

    await call("click", { ref: ref("Next") });
    assert.equal(await title(), "next true", "a click like a person's");

    const pay = JSON.parse((await call("describe", { tool: "click", args: { ref: ref("Pay now") } })).text);
    assert.deepEqual([pay.label, pay.kind, pay.submits], ["Pay now", "button", true]);
    await refused("what is not what was asked about", "click", { ref: ref("Pay now"), mark: "something else" }, /page has changed/);

    assert.match((await call("type", { ref: ref("Name"), text: "Ana", clear: true })).text, /3 characters/);
    const field = JSON.parse((await call("describe", { tool: "press_key", args: { key: "Enter" } })).text);
    assert.deepEqual([field.kind, field.submits], ["field", true]);
    await call("press_key", { key: "Enter", mark: field.mark });
    assert.equal(await title(), "sent Ana");
    await call("type", { ref: ref("Name"), text: "Budi", clear: true, submit: true });
    assert.equal(await title(), "sent Budi");

    const { x, y } = JSON.parse((await evaluateFrame(send, address)).value);
    const frame = JSON.parse((await call("describe", { tool: "click", args: { x, y } })).text);
    assert.equal(frame.kind, "frame");
    await call("click", { x, y });
    await refused("a card number inside a frame", "type", { text: "4242" }, /user to fill in/);

    assert.match((await call("find", { query: "the end" })).text, /The end/);
    assert.match((await call("scroll", { direction: "bottom" })).text, /Scrolled to [1-9]/);
    assert.match((await call("get_text")).text, /Orders/);
    const shot = await call("screenshot");
    const bytes = Buffer.from(shot.image, "base64");
    assert.deepEqual([...bytes.subarray(0, 2)], [0xff, 0xd8]);
    fs.writeFileSync(at("page.jpg"), bytes);

    // What Firefox gets instead of real input, where there is no debugger.
    const inWorker = async (expression) => {
      const { result, exceptionDetails } = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true }, sessionId);
      if (exceptionDetails) throw new Error(exceptionDetails.exception?.description);
      return result.value;
    };
    const made = (name, ...args) => inWorker(`inPage(${[tabId, name, ...args].map((arg) => JSON.stringify(arg)).join()})`);
    await made("focus", ref("Name"), true);
    await made("insert", "Citra");
    await made("key", { key: "Enter", code: "Enter", keyCode: 13 });
    assert.equal(await title(), "sent Citra");
    const next = await made("target", "click", { ref: ref("Next") });
    await made("press", next.x, next.y, "left", 1);
    assert.equal(await title(), "next false");

    await inWorker("chrome.storage.local.set({ allowScripts: true })");
    assert.equal((await call("javascript", { code: "Promise.resolve(6 * 7)" })).text, "42");
    await refused("a script that fails", "javascript", { code: "nothing.here" }, /nothing is not defined/);

    await timeTools(call, address);

    // What Gesit sends instead of keys while the browser is in front.
    const front = await call("tab_open", { url: `${address}?front` });
    const frontId = Number(/tab (\d+)/.exec(front.text)[1]);
    assert.match((await call("scroll", { direction: "down", front: true })).text, /Scrolled to [1-9]/);
    assert.match((await call("press_key", { key: "End", front: true })).text, /Pressed End/);
    assert.match((await call("navigate", { url: `${address}#part`, front: true })).text, /#part/);
    assert.match((await call("navigate", { url: "back", front: true })).text, /\?front$/m);
    assert.match((await call("reload", { front: true })).text, /\?front$/m);
    const empty = Number(/tab (\d+)/.exec((await call("tab_open")).text)[1]);
    assert.match((await call("tab_switch", { to: "previous" })).text, new RegExp(`tab ${frontId}:`));
    assert.match((await call("tab_switch", { to: "next" })).text, new RegExp(`tab ${empty}:`));
    assert.match((await call("tab_close", { front: true })).text, new RegExp(`Closed tab ${empty}`));
    await call("tab_close", { tabId: frontId });
    console.log("worked the tab in front: scroll, End, an address, back, reload, new tab, next and previous tab, close");
    const last = gesitSide.fronts.at(-1);
    console.log("the window in front, as the companion says:", JSON.stringify(last));
    assert.ok(last && "focused" in last && "page" in last && "own" in last, "the companion says what is in front");
    assert.ok(!("url" in last), "and not the address");
    await send("Target.activateTarget", { targetId: other.targetId });
    await refused("the user's own tab in front", "scroll", { direction: "down", front: true }, /user's own/);

    await call("navigate", { url: address });
    await call("navigate", { url: "back" });
    await call("tab_close", { tabId });
    assert.match((await call("tabs_list")).text, /no tabs you may use/);

    const { targetId } = await send("Target.createTarget", { url: `chrome-extension://${id}/popup.html` });
    const popup = (await send("Target.attachToTarget", { targetId, flatten: true })).sessionId;
    await send("Runtime.enable", {}, popup);
    await sleep(1000);
    const shown = await send("Runtime.evaluate", { expression: "document.body.innerText" }, popup);
    console.log(shown.result.value);
    assert.match(shown.result.value, /Connected to Gesit/);

    await send("Emulation.setDeviceMetricsOverride", { width: 328, height: 320, deviceScaleFactor: 2, mobile: false }, popup);
    const picture = await send("Page.captureScreenshot", {}, popup);
    fs.writeFileSync(at("popup.png"), Buffer.from(picture.data, "base64"));

    const errors = events.filter(({ method, params }) => method === "Runtime.exceptionThrown" || (method === "Runtime.consoleAPICalled" && params.type === "error"));
    assert.deepEqual(errors, [], "errors in the companion");
    console.log("all good");
  } finally {
    child.kill();
    pages.close();
    gesitSide.close();
  }
}

/** How long each tool takes from Gesit's side, through the real host: the
 * middle of ten rounds, and the slowest. */
async function timeTools(call, address) {
  const times = {};
  const timed = async (label, name, args = {}) => {
    const start = performance.now();
    const answer = await call(name, args);
    (times[label] ??= []).push(performance.now() - start);
    return answer;
  };
  for (let round = 0; round < 10; round++) {
    await timed("wait 0 (the way there and back)", "wait", { ms: 0 });
    await timed("tabs_list", "tabs_list");
    const page = (await timed("read_page", "read_page")).text;
    const next = /\[(r\d+)\][^\n]*"Next"/.exec(page)[1];
    await timed("find", "find", { query: "Next" });
    await timed("describe (before a click)", "describe", { tool: "click", args: { ref: next } });
    await timed("click", "click", { ref: next });
    await timed("press_key ArrowDown", "press_key", { key: "ArrowDown" });
    await timed("scroll", "scroll", { direction: "down" });
    await timed("get_text", "get_text");
    // Chrome takes two pictures a second at most: the time of one is
    // measured where the quota does not count.
    await sleep(1000);
    await timed("screenshot", "screenshot");
    await timed("navigate", "navigate", { url: `${address}?round=${round}` });
    const opened = (await timed("tab_open", "tab_open", { url: `${address}?other=${round}` })).text;
    await timed("tab_close", "tab_close", { tabId: Number(/tab (\d+)/.exec(opened)[1]) });
  }
  const rows = Object.entries(times).map(([label, all]) => {
    const sorted = [...all].sort((a, b) => a - b);
    return `${label.padEnd(34)} ${sorted[sorted.length >> 1].toFixed(1).padStart(8)} ms  (slowest ${sorted.at(-1).toFixed(1)})`;
  });
  console.log(`\nTimes, the middle of ${times.tabs_list.length} rounds:\n${rows.join("\n")}\n`);
}

/** Where the frame is in the page. */
async function evaluateFrame(send, address) {
  const { targetInfos } = await send("Target.getTargets");
  const { targetId } = targetInfos.find((target) => target.url === address);
  const { sessionId } = await send("Target.attachToTarget", { targetId, flatten: true });
  const expression = `(() => { const frame = document.querySelector("iframe"); frame.scrollIntoView({block: "center", behavior: "instant"}); const box = frame.getBoundingClientRect(); return JSON.stringify({ x: box.left + 60, y: box.top + 18 }); })()`;
  const { result } = await send("Runtime.evaluate", { expression }, sessionId);
  await send("Target.detachFromTarget", { sessionId });
  return result;
}

main().then(
  () => process.exit(0),
  (e) => {
    console.error(e);
    process.exit(1);
  },
);

// The companion's background script. It holds the connection to Gesit, which
// the browser starts (native messaging, `gesit browser-host`), and does what
// Gesit sends: one tool after the other, only in the tabs it may use.
//
// What needs the user's approval is decided in Gesit. Here it is seen to that
// only those tabs are touched, that nothing is typed into a field for a
// password or a payment, and that what is pressed is what was asked about.
if (typeof importScripts === "function") importScripts("rules.js");
const rules = globalThis.GesitRules;

const HOST = "io.github.azvyae.gesit";
const GROUP = "Agent";
const MOST_TEXT = 100_000;

const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

// ---------- the connection ----------

let port = null;

const setLink = (link) => chrome.storage.session.set({ link });

function connect() {
  if (port) return;
  const opened = chrome.runtime.connectNative(HOST);
  port = opened;
  opened.onMessage.addListener((message) => {
    if (message.type === "ready") setLink({ state: "connected", version: message.version });
    else if (message.type === "gone") setLink({ state: "closed" });
    else if (message.type === "tool") answer(opened, message);
  });
  opened.onDisconnect.addListener((closed) => {
    const error = (closed?.error ?? chrome.runtime.lastError)?.message || "";
    port = null;
    setLink({ state: "missing", error });
  });
  opened.postMessage({ type: "hello", browser: rules.browserName(navigator.userAgentData?.brands, navigator.userAgent) });
}

// The browser puts this script to sleep once the connection is gone, and a
// timer with it; an alarm wakes it.
chrome.alarms.create("connect", { periodInMinutes: 0.5 });
chrome.alarms.onAlarm.addListener(connect);
chrome.runtime.onStartup.addListener(connect);
chrome.runtime.onInstalled.addListener(connect);

async function answer(to, { id, name, args }) {
  let reply;
  try {
    const result = await runTool(name, args ?? {});
    reply = { ok: true, ...(typeof result === "string" ? { text: result } : result) };
  } catch (e) {
    reply = { ok: false, error: e?.message || String(e) };
  }
  try {
    to.postMessage({ type: "result", id, ...reply });
  } catch {
    // The connection closed meanwhile: nobody waits for this any more.
  }
}

// ---------- the tabs Gesit may use ----------

// A tab group where extensions have them; a window of its own elsewhere.
const hasGroups = !!(chrome.tabGroups?.query && chrome.tabs.group);

async function ownTabs() {
  if (hasGroups) {
    const groups = new Set((await chrome.tabGroups.query({ title: GROUP })).map((group) => group.id));
    return groups.size ? (await chrome.tabs.query({})).filter((tab) => groups.has(tab.groupId)) : [];
  }
  const { ownWindow } = await chrome.storage.session.get("ownWindow");
  return ownWindow === undefined ? [] : chrome.tabs.query({ windowId: ownWindow }).catch(() => []);
}

async function openTab(url) {
  if (!hasGroups) {
    const [known] = await ownTabs();
    if (known) return chrome.tabs.create({ url, windowId: known.windowId, active: true });
    const opened = await chrome.windows.create({ url });
    await chrome.storage.session.set({ ownWindow: opened.id });
    return opened.tabs[0];
  }
  const last = await chrome.windows.getLastFocused({ windowTypes: ["normal"] }).catch(() => null);
  const tab = await chrome.tabs.create({ url, active: true, ...(last?.type === "normal" ? { windowId: last.id } : {}) });
  const [group] = await chrome.tabGroups.query({ title: GROUP, windowId: tab.windowId });
  if (group) await chrome.tabs.group({ groupId: group.id, tabIds: [tab.id] });
  else {
    const groupId = await chrome.tabs.group({ tabIds: [tab.id], createProperties: { windowId: tab.windowId } });
    await chrome.tabGroups.update(groupId, { title: GROUP, color: "purple" });
  }
  return tab;
}

const setCurrent = (currentTab) => chrome.storage.session.set({ currentTab });
const current = async () => (await chrome.storage.session.get("currentTab")).currentTab;

/** The tab a tool is for. Refuses every other tab of the browser. */
async function findTab(tabId) {
  const tabs = await ownTabs();
  if (tabId === undefined || tabId === null) {
    const last = await current();
    tabId = tabs.some((tab) => tab.id === last) ? last : tabs[0]?.id;
    if (tabId === undefined) throw new Error(`There are no tabs you may use yet. Use browser_tab_open${hasGroups ? `, or ask the user to put the page in the tab group "${GROUP}"` : ""}.`);
  }
  const tab = tabs.find((tab) => tab.id === Number(tabId));
  if (!tab) throw new Error(`Tab ${tabId} is not one you may use. browser_tabs_list says which are.`);
  await setCurrent(tab.id);
  return tab;
}

function loaded(tabId, patience = 15_000) {
  return new Promise((resolve) => {
    const done = () => {
      clearTimeout(timer);
      chrome.tabs.onUpdated.removeListener(listener);
      resolve();
    };
    const listener = (id, info) => id === tabId && info.status === "complete" && done();
    const timer = setTimeout(done, patience);
    chrome.tabs.onUpdated.addListener(listener);
    chrome.tabs.get(tabId).then((tab) => tab.status === "complete" && done(), done);
  });
}

// ---------- inside a page ----------

/** Has page.js do something, and gives back what it says. */
async function inPage(tabId, name, ...args) {
  return (await inFrames({ tabId }, name, args))[0];
}

async function inFrames(target, name, args = []) {
  await chrome.scripting.executeScript({ target, files: ["rules.js", "page.js"] });
  const results = await chrome.scripting.executeScript({
    target,
    // An error is handed over as a value: browsers differ in what they do
    // with one that is thrown.
    func: (name, args) => {
      try {
        return { value: globalThis.GesitPage[name](...args) };
      } catch (e) {
        return { error: e.message };
      }
    },
    args: [name, args],
  });
  return results.map(({ result }) => {
    if (result?.error) throw new Error(result.error);
    return result?.value;
  });
}

/** Refuses to type where only the user types. */
async function checkKeys(tabId) {
  const frames = await inFrames({ tabId, allFrames: true }, "keys");
  const top = frames.find((frame) => frame?.top);
  const there = top?.frame ? frames.some((frame) => frame && !frame.top && frame.secret) : top?.secret;
  if (there) throw new Error("The keys are in a field for the user to fill in: Gesit does not type passwords, codes or payment details. Ask them.");
}

/** What is about to be pressed. Refuses what is not what was asked about. */
async function aim(tabId, tool, args) {
  const aimed = await inPage(tabId, "target", tool, { ref: args.ref, x: args.x, y: args.y });
  if (args.mark !== undefined && args.mark !== aimed.target.mark) throw new Error("The page has changed since the user was asked, so nothing was pressed. Read the page again.");
  return aimed;
}

// ---------- real input ----------

// Chrome and its relatives let an extension press keys and buttons as a person
// does. Firefox does not: there page.js makes the events.
const hasDebugger = !!chrome.debugger;
const attached = new Set();

async function letGo(tabId) {
  attached.delete(tabId);
  await chrome.debugger.detach({ tabId }).catch(() => {}); // Was not held.
}

if (hasDebugger) {
  chrome.debugger.onDetach.addListener(({ tabId }) => attached.delete(tabId));
  chrome.tabs.onRemoved.addListener((tabId) => attached.delete(tabId));
  // A tab that the user takes away is let go of at once.
  chrome.tabs.onUpdated.addListener(async (tabId, info) => {
    if (info.groupId === undefined) return;
    if (!(await ownTabs()).some((tab) => tab.id === tabId)) letGo(tabId);
  });
}

async function command(tabId, method, params) {
  if (!attached.has(tabId)) {
    await chrome.debugger.attach({ tabId }, "1.3").catch((e) => {
      if (!/already attached/i.test(e.message)) throw new Error(`This tab cannot be worked: ${e.message}`);
    });
    attached.add(tabId);
  }
  return chrome.debugger.sendCommand({ tabId }, method, params);
}

async function pressKey(tabId, name) {
  const key = rules.key(name);
  if (!hasDebugger) return inPage(tabId, "key", key);
  const base = { key: key.key, code: key.code, windowsVirtualKeyCode: key.keyCode, nativeVirtualKeyCode: key.keyCode };
  await command(tabId, "Input.dispatchKeyEvent", { type: key.text ? "keyDown" : "rawKeyDown", text: key.text, ...base });
  await command(tabId, "Input.dispatchKeyEvent", { type: "keyUp", ...base });
}

async function click(tabId, x, y, button, count) {
  if (!hasDebugger) return inPage(tabId, "press", x, y, button, count);
  await command(tabId, "Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
  for (let n = 1; n <= count; n++)
    for (const type of ["mousePressed", "mouseReleased"]) await command(tabId, "Input.dispatchMouseEvent", { type, x, y, button, clickCount: n });
}

/** A picture whose pixels are the page's own, so that a place on it can be
 * clicked by its x and y on every screen. */
async function picture(tab) {
  const url = await chrome.tabs.captureVisibleTab(tab.windowId, { format: "jpeg", quality: 80 });
  // The browser takes whatever is in front, and the user may have moved on.
  if (!(await chrome.tabs.get(tab.id)).active) throw new Error("The user went to another tab meanwhile. Try again.");
  const bitmap = await createImageBitmap(await (await fetch(url)).blob());
  const { width, height } = await inPage(tab.id, "size").catch(() => bitmap);
  const canvas = new OffscreenCanvas(width, height);
  canvas.getContext("2d").drawImage(bitmap, 0, 0, width, height);
  const bytes = new Uint8Array(await (await canvas.convertToBlob({ type: "image/jpeg", quality: 0.7 })).arrayBuffer());
  let text = "";
  for (let i = 0; i < bytes.length; i += 0x8000) text += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return { image: btoa(text), text: `${tab.title}\n${tab.url}\npicture ${width}x${height}` };
}

async function runScript(tabId, code) {
  let value;
  if (hasDebugger) {
    const ran = await command(tabId, "Runtime.evaluate", { expression: code, returnByValue: true, awaitPromise: true, userGesture: true, timeout: 20_000 });
    if (ran.exceptionDetails) throw new Error(ran.exceptionDetails.exception?.description || ran.exceptionDetails.text);
    value = ran.result.value === undefined ? ran.result.description : JSON.stringify(ran.result.value, null, 2);
  } else {
    const [{ result, error }] = await chrome.scripting.executeScript({
      target: { tabId },
      world: "MAIN",
      func: async (code) => JSON.stringify(await (0, eval)(code), null, 2),
      args: [code],
    });
    if (error) throw new Error(error.message || String(error));
    value = result;
  }
  return rules.cut(value ?? "undefined", MOST_TEXT);
}

// ---------- the tools ----------

async function runTool(name, args) {
  if (name === "wait") {
    const ms = rules.within(args.ms, 0, 10_000, 1000);
    await sleep(ms);
    return `Waited ${ms} ms.`;
  }
  if (!(await chrome.permissions.contains({ origins: ["<all_urls>"] }))) throw new Error("The companion may not read pages yet. Ask the user to click its button in the browser's toolbar and allow it.");
  const most = (usual) => rules.within(args.maxChars, 1, MOST_TEXT, usual);
  const where = async (tabId) => {
    const tab = await chrome.tabs.get(tabId);
    return `${tab.title}\n${tab.url}`;
  };

  if (name === "tabs_list") {
    const [tabs, last] = [await ownTabs(), await current()];
    if (!tabs.length) return `There are no tabs you may use yet. Use browser_tab_open${hasGroups ? `, or ask the user to put the page in the tab group "${GROUP}"` : ""}.`;
    return tabs.map((tab) => `${tab.id}${tab.id === last ? " (current)" : ""}  ${tab.title}\n    ${tab.url}`).join("\n");
  }
  if (name === "tab_open") {
    const tab = await openTab(rules.webAddress(args.url));
    await setCurrent(tab.id);
    await loaded(tab.id);
    return `Opened tab ${tab.id}: ${await where(tab.id)}`;
  }

  const tab = await findTab(args.tabId ?? args.args?.tabId);
  switch (name) {
    case "tab_close":
      await chrome.tabs.remove(tab.id);
      return `Closed tab ${tab.id}.`;
    case "navigate":
      if (args.url === "back") await chrome.tabs.goBack(tab.id);
      else if (args.url === "forward") await chrome.tabs.goForward(tab.id);
      else await chrome.tabs.update(tab.id, { url: rules.webAddress(args.url) });
      await sleep(300);
      await loaded(tab.id);
      return where(tab.id);
    case "read_page":
      return inPage(tab.id, "outline", args.filter === "all", most(20_000));
    case "find":
      return inPage(tab.id, "find", String(args.query ?? ""), most(20_000));
    case "get_text":
      return inPage(tab.id, "text", most(30_000));
    case "scroll":
      return inPage(tab.id, "scroll", args.direction || "down", rules.within(args.amount, 0, 100_000, 0), args.ref ? rules.ref(args.ref) : null);
    case "describe": {
      const { tool, args: of = {} } = args;
      checkPlace(tool, of);
      return JSON.stringify((await aim(tab.id, tool, of)).target);
    }
    case "click": {
      checkPlace("click", args);
      const { x, y } = await aim(tab.id, "click", args);
      const button = ["right", "middle"].includes(args.button) ? args.button : "left";
      await click(tab.id, x, y, button, Math.round(rules.within(args.clickCount, 1, 3, 1)));
      await sleep(400);
      await loaded(tab.id, 8000);
      return `Clicked ${args.ref ?? `at ${Math.round(x)}, ${Math.round(y)}`}. The page: ${await where(tab.id).catch(() => "closed")}`;
    }
    case "type": {
      const text = String(args.text ?? "");
      checkPlace("type", args);
      if (args.submit) await aim(tab.id, "type", args);
      await inPage(tab.id, "focus", args.ref ?? null, !!args.clear);
      await checkKeys(tab.id);
      // Nothing to put there: what was selected goes.
      if (!text) args.clear && (await pressKey(tab.id, "Backspace"));
      else if (hasDebugger) await command(tab.id, "Input.insertText", { text });
      else await inPage(tab.id, "insert", text);
      if (args.submit) {
        await pressKey(tab.id, "Enter");
        await sleep(400);
        await loaded(tab.id, 8000);
      }
      return `Typed ${text.length} characters${args.submit ? " and pressed Enter" : ""}.`;
    }
    case "press_key": {
      const key = String(args.key);
      rules.key(key);
      if (args.mark !== undefined) await aim(tab.id, "press_key", { mark: args.mark });
      await pressKey(tab.id, key);
      return `Pressed ${key}.`;
    }
    case "screenshot":
      if (!tab.active) {
        await chrome.tabs.update(tab.id, { active: true });
        await sleep(300);
      }
      return picture(tab);
    case "javascript": {
      const { allowScripts } = await chrome.storage.local.get("allowScripts");
      if (!allowScripts) throw new Error("JavaScript is off. The user can turn it on in the companion's popup; use browser_read_page, browser_find or browser_get_text instead.");
      return runScript(tab.id, String(args.code ?? ""));
    }
    default:
      throw new Error(`There is no tool called ${name}.`);
  }
}

/** Whether a place was given as it has to be. */
function checkPlace(tool, args) {
  if (args.ref !== undefined && args.ref !== null) rules.ref(args.ref);
  else if (tool === "click" && !(Number.isFinite(args.x) && Number.isFinite(args.y))) throw new Error("Give ref, or x and y.");
}

// ---------- the popup ----------

chrome.runtime.onMessage.addListener((message, sender, reply) => {
  // Only the companion's own popup asks.
  if (sender.id !== chrome.runtime.id || !sender.url?.startsWith(chrome.runtime.getURL(""))) return;
  if (message.type !== "look") return;
  connect();
  ownTabs().then((tabs) => reply({ hasGroups, tabs: tabs.map(({ id, title, url }) => ({ id, title, url })) }));
  return true;
});

connect();

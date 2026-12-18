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
    if (message.type === "ready") {
      setLink({ state: "connected", version: message.version });
      told = "";
      tellFront();
    }
    else if (message.type === "gone") setLink({ state: "closed" });
    else if (message.type === "tool") answer(opened, message);
  });
  opened.onDisconnect.addListener((closed) => {
    const error = (closed?.error ?? chrome.runtime.lastError)?.message || "";
    port = null;
    setLink({ state: "missing", error });
  });
  opened.postMessage({ type: "hello", browser: rules.browserName(navigator.userAgentData?.brands, navigator.userAgent), version: chrome.runtime.getManifest().version });
}

// ---------- what is in front ----------

// Gesit is told whether a window of this browser has the keys, and whether
// the tab in front of it is one the companion may work: while it is, Gesit
// sends every click and key for it here instead of to the screen. Only that,
// never the address.
let told = "";

async function tellFront() {
  if (!port) return;
  const window = await chrome.windows.getLastFocused({ windowTypes: ["normal"] }).catch(() => null);
  const [tab] = window ? await chrome.tabs.query({ active: true, windowId: window.id }) : [];
  const front = {
    type: "front",
    focused: !!window?.focused,
    page: !!tab && rules.workable(tab.url || tab.pendingUrl),
    own: !!tab && (await isOwn(tab)),
  };
  const now = JSON.stringify(front);
  if (now === told || !port) return;
  told = now;
  port.postMessage(front);
}

chrome.windows.onFocusChanged.addListener(() => tellFront());
chrome.tabs.onActivated.addListener(() => tellFront());
chrome.tabs.onUpdated.addListener((_, info, tab) => tab.active && (info.url || info.groupId !== undefined) && tellFront());
chrome.tabGroups?.onUpdated?.addListener(() => tellFront());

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

/** Whether a tab is one the companion may use. Asks about that tab alone,
 * which is quicker than listing every tab of a browser that has hundreds. */
async function isOwn(tab) {
  if (hasGroups) {
    if (tab.groupId === undefined || tab.groupId < 0) return false;
    return (await chrome.tabGroups.get(tab.groupId).catch(() => null))?.title === GROUP;
  }
  const { ownWindow } = await chrome.storage.session.get("ownWindow");
  return ownWindow !== undefined && tab.windowId === ownWindow;
}

/** The tab in front of the window last used. */
async function frontTab() {
  const [tab] = await chrome.tabs.query({ active: true, lastFocusedWindow: true });
  if (!tab) throw new Error("No tab is in front.");
  return tab;
}

const OUTSIDE = `The tab in front is the user's own, outside the tab group "${GROUP}", so Gesit leaves it alone. Open the page in a tab of your own with tab_open, or ask the user to drag this tab into the group "${GROUP}".`;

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

// Kept here as well while the worker is awake: the storage is for after it
// slept.
let currentTab;
async function setCurrent(tabId) {
  if (tabId === currentTab) return;
  currentTab = tabId;
  await chrome.storage.session.set({ currentTab: tabId });
}
async function current() {
  currentTab ??= (await chrome.storage.session.get("currentTab")).currentTab;
  return currentTab;
}

const NO_TABS = `There are no tabs you may use yet. Use tab_open${hasGroups ? `, or ask the user to put the page in the tab group "${GROUP}"` : ""}.`;

/** The tab a tool is for: the one given, the one in front (`front`), or the
 * last one used. Refuses every other tab of the browser. */
async function findTab(tabId, front) {
  let tab;
  if (front) {
    tab = await frontTab();
    if (!(await isOwn(tab))) throw new Error(OUTSIDE);
  } else if (tabId === undefined || tabId === null) {
    const last = await current();
    tab = last === undefined ? null : await chrome.tabs.get(last).catch(() => null);
    if (!tab || !(await isOwn(tab))) tab = (await ownTabs())[0];
    if (!tab) throw new Error(NO_TABS);
  } else {
    tab = await chrome.tabs.get(Number(tabId)).catch(() => null);
    if (!tab || !(await isOwn(tab))) throw new Error(`Tab ${tabId} is not one you may use. tabs_list says which are.`);
  }
  await setCurrent(tab.id);
  return tab;
}

/** Follows a tab's loading from now on. A page that began to load is waited
 * for until it has, or until `patience` ran out; one that never began is not
 * waited for at all. */
function watchLoading(tabId) {
  let began = false;
  let finish;
  const finished = new Promise((done) => (finish = done));
  const listener = (id, info) => {
    if (id !== tabId) return;
    if (info.status === "loading") began = true;
    else if (info.status === "complete" && began) finish();
  };
  const gone = (id) => id === tabId && finish();
  chrome.tabs.onUpdated.addListener(listener);
  chrome.tabs.onRemoved.addListener(gone);
  const stop = () => {
    chrome.tabs.onUpdated.removeListener(listener);
    chrome.tabs.onRemoved.removeListener(gone);
  };
  return {
    stop,
    /** Waits for the page, if one began to load. */
    async settled(patience) {
      const tab = await chrome.tabs.get(tabId).catch(() => null);
      if (began || tab?.status === "loading") {
        began = true;
        const timer = setTimeout(finish, patience);
        await finished;
        clearTimeout(timer);
      }
      stop();
    },
  };
}

/** Waits until a tab that is loading has loaded. */
async function loaded(tabId, patience = 15_000) {
  await watchLoading(tabId).settled(patience);
}

/** Starts something that may load a page in the tab, and waits for that page.
 * A navigation the browser starts itself (an address, back, reload) is
 * loading by the time the browser says it began. */
async function loading(tabId, start, patience = 15_000) {
  const watch = watchLoading(tabId);
  try {
    await start();
  } catch (e) {
    watch.stop();
    throw e;
  }
  await watch.settled(patience);
}

// ---------- inside a page ----------

/** Has page.js do something, and gives back what it says. */
async function inPage(tabId, name, ...args) {
  return (await inFrames({ tabId }, name, args))[0];
}

async function inFrames(target, name, args = []) {
  // A page on its way is read once it is there.
  if ((await chrome.tabs.get(target.tabId)).status === "loading") await loaded(target.tabId);
  const run = () =>
    chrome.scripting.executeScript({
      target,
      // An error is handed over as a value: browsers differ in what they do
      // with one that is thrown.
      func: (name, args) => {
        if (!globalThis.GesitPage) return { missing: true };
        try {
          return { value: globalThis.GesitPage[name](...args) };
        } catch (e) {
          return { error: e.message };
        }
      },
      args: [name, args],
    });
  let results;
  try {
    results = await run();
  } catch (e) {
    // The page went while it was asked: once more, on the new one.
    if (!/removed|closed|navigat|No frame/i.test(e.message)) throw e;
    await loaded(target.tabId);
    results = await run();
  }
  // The scripts are put into a page once, the first time it is used.
  if (results.some(({ result }) => result?.missing)) {
    await chrome.scripting.executeScript({ target, files: ["rules.js", "page.js"] });
    results = await run();
  }
  return results.map(({ result }) => {
    if (result?.error) throw new Error(result.error);
    return result?.value;
  });
}

/** Waits until the page has handled what was just done to it: one turn of
 * its own work, after the events that came before. */
async function handled(tabId) {
  await chrome.scripting
    .executeScript({
      target: { tabId },
      func: () =>
        new Promise((done) => {
          const channel = new MessageChannel();
          channel.port1.onmessage = () => done(true);
          channel.port2.postMessage(0);
        }),
    })
    .catch(() => {}); // The page went: what follows waits for the next one.
}

/** Waits until a tab that was just brought to the front has been painted. */
async function painted(tabId) {
  await chrome.scripting
    .executeScript({
      target: { tabId },
      func: () => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => done(true)))),
    })
    .catch(() => {});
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
  chrome.tabs.onUpdated.addListener(async (tabId, info, tab) => {
    if (info.groupId === undefined) return;
    if (!(await isOwn(tab))) letGo(tabId);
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
// Chrome takes at most two pictures in a second (its
// MAX_CAPTURE_VISIBLE_TAB_CALLS_PER_SECOND) and refuses a third: the oldest of
// the last two has to be a second old.
const captures = [0, 0];

async function capture(windowId) {
  const gap = captures[0] + 1000 - Date.now();
  if (gap > 0) await sleep(gap);
  captures.shift();
  captures.push(Date.now());
  return chrome.tabs.captureVisibleTab(windowId, { format: "jpeg", quality: 80 });
}

async function picture(tab) {
  const url = await capture(tab.windowId).catch(async (e) => {
    if (!/MAX_CAPTURE/.test(e.message)) throw e;
    // Its second is counted otherwise than here: once more, a second later.
    captures.fill(Date.now());
    return capture(tab.windowId);
  });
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
    if (!tabs.length) return NO_TABS;
    return tabs.map((tab) => `${tab.id}${tab.id === last ? " (current)" : ""}  ${tab.title}\n    ${tab.url}`).join("\n");
  }
  if (name === "tab_open") {
    // Without an address: an empty tab, as the browser makes one.
    const url = args.url === undefined || args.url === null || args.url === "" ? undefined : rules.webAddress(args.url);
    const tab = await openTab(url);
    await setCurrent(tab.id);
    if (url) await loaded(tab.id);
    return `Opened tab ${tab.id}: ${await where(tab.id)}`;
  }
  if (name === "tab_switch") {
    const own = (await ownTabs()).sort((a, b) => a.windowId - b.windowId || a.index - b.index);
    const front = await frontTab().catch(() => null);
    const id = rules.otherTab(own.map((tab) => tab.id), front?.id, args.to ?? "next");
    await chrome.tabs.update(id, { active: true });
    await setCurrent(id);
    return `Now on tab ${id}: ${await where(id)}`;
  }

  const of = args.args ?? {};
  const tab = await findTab(args.tabId ?? of.tabId, args.front ?? of.front);
  switch (name) {
    case "tab_close":
      await chrome.tabs.remove(tab.id);
      return `Closed tab ${tab.id}.`;
    case "navigate":
      await loading(tab.id, () => {
        if (args.url === "back") return chrome.tabs.goBack(tab.id);
        if (args.url === "forward") return chrome.tabs.goForward(tab.id);
        return chrome.tabs.update(tab.id, { url: rules.webAddress(args.url) });
      });
      return where(tab.id);
    case "reload":
      await loading(tab.id, () => chrome.tabs.reload(tab.id));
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
      const watch = watchLoading(tab.id);
      await click(tab.id, x, y, button, Math.round(rules.within(args.clickCount, 1, 3, 1)));
      await handled(tab.id);
      await watch.settled(8000);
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
        const watch = watchLoading(tab.id);
        await pressKey(tab.id, "Enter");
        await handled(tab.id);
        await watch.settled(8000);
      }
      return `Typed ${text.length} characters${args.submit ? " and pressed Enter" : ""}.`;
    }
    case "press_key": {
      const key = String(args.key);
      rules.key(key);
      if (args.mark !== undefined) await aim(tab.id, "press_key", { mark: args.mark });
      // Only these press what is in focus, which may load another page.
      if (key !== "Enter" && key !== "Space") {
        await pressKey(tab.id, key);
        return `Pressed ${key}.`;
      }
      const watch = watchLoading(tab.id);
      await pressKey(tab.id, key);
      await handled(tab.id);
      await watch.settled(8000);
      return `Pressed ${key}.`;
    }
    case "screenshot":
      if (!tab.active) {
        await chrome.tabs.update(tab.id, { active: true });
        await painted(tab.id);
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

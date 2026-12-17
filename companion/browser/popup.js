// The popup: whether Gesit is connected, the tabs it may use, and the switch
// for scripts. Nothing is said or asked of an AI here.
const $ = (id) => document.getElementById(id);
const PAGES = { origins: ["<all_urls>"] };

const LINKS = {
  connected: ["Connected to Gesit", ""],
  closed: ["Not connected", "Open Gesit on this computer. This connects by itself."],
  missing: ["Not connected", "This browser does not know Gesit yet. Run “gesit setup --browser” with the browser's name once, then reload this extension."],
};

function showLink(link) {
  const [title, help] = LINKS[link?.state] ?? ["Looking for Gesit", ""];
  $("link").textContent = title;
  $("help").textContent = link?.error ? `${help} (${link.error})` : help;
}

async function showTabs() {
  const { hasGroups, tabs } = await chrome.runtime.sendMessage({ type: "look" });
  $("tabs").replaceChildren(
    ...tabs.map(({ title, url }) => {
      const item = document.createElement("li");
      item.textContent = title || url;
      item.title = url;
      return item;
    }),
  );
  $("none").hidden = tabs.length > 0;
  $("none").textContent = hasGroups ? "None yet. Gesit opens its own, or put a tab in a group named “Agent”." : "None yet. Gesit opens a window of its own for them.";
}

async function showAccess() {
  $("allow").hidden = await chrome.permissions.contains(PAGES);
}

$("allow").addEventListener("click", async () => {
  await chrome.permissions.request(PAGES);
  await showAccess();
});
$("scripts").addEventListener("change", () => chrome.storage.local.set({ allowScripts: $("scripts").checked }));
chrome.storage.onChanged.addListener((changes) => changes.link && showLink(changes.link.newValue));

(async () => {
  const [{ link }, { allowScripts }] = await Promise.all([chrome.storage.session.get("link"), chrome.storage.local.get("allowScripts")]);
  $("scripts").checked = !!allowScripts;
  showLink(link);
  await Promise.all([showTabs(), showAccess()]);
})();

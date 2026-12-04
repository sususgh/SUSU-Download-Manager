const HOST = "com.sususgh.download_manager";
const MENU_ID = "susu-send-to-downloader";
const CAPTURE_KEY = "susuHttpCaptureEnabled";
const REQUESTS_KEY = "susuDetectedRequests";
const MAX_CAPTURED = 300;

chrome.runtime.onInstalled.addListener(async () => {
  chrome.contextMenus.create({
    id: MENU_ID,
    title: "Send to SUSU Download Manager",
    contexts: ["link", "image", "video", "audio"]
  });
  const saved = await chrome.storage.local.get(CAPTURE_KEY);
  if (saved[CAPTURE_KEY] === undefined) {
    await chrome.storage.local.set({ [CAPTURE_KEY]: true });
  }
});

async function recordRequest(item) {
  const state = await chrome.storage.local.get([CAPTURE_KEY, REQUESTS_KEY]);
  if (state[CAPTURE_KEY] !== true) return;
  const previous = Array.isArray(state[REQUESTS_KEY]) ? state[REQUESTS_KEY] : [];
  const next = [{
    ...item,
    seenAt: Date.now()
  }, ...previous.filter(entry => entry.url !== item.url)].slice(0, MAX_CAPTURED);
  await chrome.storage.local.set({ [REQUESTS_KEY]: next });
}

// Observe request metadata only. No response bodies, cookies, credentials or headers are read.
chrome.webRequest.onBeforeRequest.addListener(
  details => {
    if (details.tabId < 0 || !/^https?:\/\//i.test(details.url)) return;
    const type = details.type || "other";
    if (!["main_frame", "sub_frame", "xmlhttprequest", "media", "image", "object", "other"].includes(type)) return;
    void recordRequest({
      url: details.url,
      pageUrl: "",
      title: details.url.split("/").pop() || details.url,
      kind: "network-" + type,
      source: "webRequest"
    });
  },
  { urls: ["http://*/*", "https://*/*"] }
);

chrome.downloads.onCreated.addListener(item => {
  if (!item.url || !/^https?:\/\//i.test(item.url)) return;
  void recordRequest({
    url: item.url,
    pageUrl: item.referrer || "",
    title: item.filename?.split(/[\\/]/).pop() || item.url,
    kind: "browser-download",
    source: "downloads"
  });
});

function enqueue(item) {
  return new Promise((resolve, reject) => {
    chrome.runtime.sendNativeMessage(HOST, {
      type: "enqueue",
      source: "browser-extension",
      item
    }, response => {
      if (chrome.runtime.lastError) return reject(new Error(chrome.runtime.lastError.message));
      if (!response?.ok) return reject(new Error(response?.error || "Desktop app did not accept the task"));
      resolve(response);
    });
  });
}

chrome.contextMenus.onClicked.addListener(async (info, tab) => {
  const url = info.srcUrl || info.linkUrl;
  if (!url || !/^https?:\/\//i.test(url)) return;
  try {
    await enqueue({ url, pageUrl: tab?.url || "", title: tab?.title || url, kind: info.mediaType || "link" });
  } catch (e) {
    console.warn("SUSU handoff failed:", e.message);
  }
});

chrome.runtime.onMessage.addListener((message, sender, sendResponse) => {
  if (message?.type === "SUSU_ENQUEUE" && message.item) {
    enqueue({ ...message.item, pageUrl: sender.tab?.url || message.item.pageUrl || "" })
      .then(result => sendResponse({ ok: true, result }))
      .catch(error => sendResponse({ ok: false, error: error.message }));
    return true;
  }
  if (message?.type === "SUSU_GET_CAPTURED") {
    chrome.storage.local.get([CAPTURE_KEY, REQUESTS_KEY]).then(state => sendResponse({
      enabled: state[CAPTURE_KEY] === true,
      requests: Array.isArray(state[REQUESTS_KEY]) ? state[REQUESTS_KEY] : []
    }));
    return true;
  }
  if (message?.type === "SUSU_SET_CAPTURE") {
    chrome.storage.local.set({ [CAPTURE_KEY]: message.enabled === true })
      .then(() => sendResponse({ ok: true, enabled: message.enabled === true }));
    return true;
  }
  if (message?.type === "SUSU_CLEAR_CAPTURE") {
    chrome.storage.local.set({ [REQUESTS_KEY]: [] }).then(() => sendResponse({ ok: true }));
    return true;
  }
});

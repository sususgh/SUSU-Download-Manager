const HOST = "com.sususgh.download_manager";
const MENU_ID = "susu-send-to-downloader";

chrome.runtime.onInstalled.addListener(() => {
  chrome.contextMenus.create({
    id: MENU_ID,
    title: "Send to SUSU Download Manager",
    contexts: ["link", "image", "video", "audio"]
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
  if (message?.type !== "SUSU_ENQUEUE" || !message.item) return;
  enqueue({ ...message.item, pageUrl: sender.tab?.url || message.item.pageUrl || "" })
    .then(result => sendResponse({ ok: true, result }))
    .catch(error => sendResponse({ ok: false, error: error.message }));
  return true;
});

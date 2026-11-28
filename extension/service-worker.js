const NATIVE_HOST = "com.susu.download_manager";
const MENU_ID = "susu-send-download";

chrome.runtime.onInstalled.addListener(() => {
  chrome.contextMenus.create({
    id: MENU_ID,
    title: "Send link to SUSU Download Manager",
    contexts: ["link"]
  });
});

function sendToNative(message) {
  chrome.runtime.sendNativeMessage(NATIVE_HOST, message, (response) => {
    if (chrome.runtime.lastError) {
      console.info("SUSU native host unavailable:", chrome.runtime.lastError.message);
      return;
    }
    console.debug("SUSU native host response:", response);
  });
}

chrome.contextMenus.onClicked.addListener((info, tab) => {
  if (info.menuItemId !== MENU_ID || !info.linkUrl) return;
  sendToNative({
    type: "enqueue",
    url: info.linkUrl,
    pageUrl: tab?.url ?? null,
    source: "context-menu"
  });
});

// Observe downloads only after the user explicitly enables this setting.
// Existing browser downloads are never silently cancelled or redirected.
chrome.downloads.onCreated.addListener((item) => {
  chrome.storage.local.get({ observeDownloads: false }, (settings) => {
    if (!settings.observeDownloads) return;
    sendToNative({
      type: "observe-download",
      url: item.url,
      filename: item.filename,
      mime: item.mime,
      totalBytes: item.totalBytes,
      source: "browser-download-event"
    });
  });
});

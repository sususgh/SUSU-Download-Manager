(() => {
  if (window.__susuScannerInstalled) return;
  window.__susuScannerInstalled = true;
  const resolve = value => { try { return new URL(value, document.baseURI).href; } catch { return ""; } };
  function scan() {
    const map = new Map();
    const add = (value, kind, title="") => {
      const url = resolve(value);
      if (!/^https?:\/\//i.test(url)) return;
      if (!map.has(url)) map.set(url, {url, kind, title: title || document.title || url});
    };
    document.querySelectorAll("a[href]").forEach(a => {
      const u=a.href;
      if (/\.(zip|7z|rar|tar|gz|pdf|iso|exe|msi|dmg|pkg|mp4|webm|mov|mp3|m4a|flac)(?:$|[?#])/i.test(u)) add(u,"file-or-media",a.textContent.trim());
    });
    document.querySelectorAll("img").forEach(i => add(i.currentSrc || i.src,"image",i.alt));
    document.querySelectorAll("video,audio").forEach(m => {
      add(m.currentSrc || m.src,m.tagName.toLowerCase(),m.getAttribute("title") || "");
      m.querySelectorAll("source[src]").forEach(s => add(s.src,m.tagName.toLowerCase()));
    });
    return [...map.values()];
  }
  chrome.runtime.onMessage.addListener((msg,_sender,sendResponse) => {
    if (msg?.type === "SUSU_SCAN_PAGE") sendResponse({resources:scan()});
  });
})();
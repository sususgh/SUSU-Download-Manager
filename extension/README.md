# SUSU Download Manager — Browser Companion

The browser extension is an integrated module of SUSU Download Manager, not a separate downloader. It works with the SUSU desktop application through Chromium Native Messaging and submits selected tasks to the same desktop download queue and Rust HTTP/HTTPS engine.

## Integrated capabilities
- Chrome and Microsoft Edge (Manifest V3).
- Current-page scanning for direct HTTP/HTTPS file links, images, and HTML audio/video sources.
- Optional HTTP/HTTPS request-URL observation using the browser's webRequest metadata API.
- Browser download event capture.
- Context-menu handoff for links, images, video, and audio.
- Select detected resources and send them to the SUSU desktop download queue.
- Local-only capture history, capped at 300 unique URLs, with enable/disable and clear controls.

## Development install
1. Open chrome://extensions or edge://extensions.
2. Enable Developer mode.
3. Choose **Load unpacked** and select this directory.
4. Ensure the SUSU desktop app and Native Messaging host are installed.
5. Open a normal HTTP/HTTPS website, click the SUSU extension icon, review captured URLs, select resources, and send them to the desktop queue.

## Desktop bridge requirement
The extension sends tasks through Native Messaging host ID `com.sususgh.download_manager`. The desktop installer must register this host and install the companion executable implementing Chrome Native Messaging framing. The host writes accepted tasks into the per-user inbox consumed by the desktop app. Without a registered host, the extension reports a bridge error; it never claims that a task was downloaded.

## HTTPS sniffing boundary
HTTPS traffic is encrypted in transit. The extension observes browser-exposed request metadata and URLs only; it does not decrypt TLS, inspect response bodies, read cookies, passwords, authorization headers, or bypass authentication. Some dynamically generated, service-worker, browser-internal, restricted, DRM-protected, or otherwise inaccessible resources cannot be discovered or downloaded. Users must have access rights to each resource.

## Privacy and control
Request observation is user-toggleable in the popup. Captured URL metadata is stored locally in browser extension storage, limited to the most recent 300 unique URLs, and can be cleared at any time. No unrelated page contents or credentials are collected. Browser downloads are not silently cancelled or replaced.

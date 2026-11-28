# SUSU browser extension

Chrome / Edge Manifest V3 extension. It scans the current ordinary HTTP/HTTPS page for direct file links, image URLs, and HTML video/audio element URLs. The popup lets the user select resources and send them to the desktop downloader. The context menu provides a direct handoff for a selected link or media element.

## Development install
1. Open chrome://extensions or edge://extensions.
2. Enable Developer mode.
3. Choose **Load unpacked** and select this directory.
4. Open a normal website, click the SUSU extension icon, scan, select resources, and send.

## Desktop bridge requirement
The extension sends tasks through Native Messaging host ID `com.sususgh.download_manager`. The desktop installer must register this host and install a companion executable that implements Chrome's Native Messaging framing protocol. Until that host is installed and running, sending tasks will report an error; no download is falsely reported as complete.

The host must validate message types and URL schemes, enforce payload limits, and enqueue the task in the local download engine. Do not collect cookies, passwords, authorization headers, or unrelated page contents.

## Limits
Browser-internal/restricted pages cannot be scanned. Dynamically generated resources not exposed in the DOM may not be discovered. DRM, paywalls, login checks, and site access controls are not bypassed. HLS/DASH processing belongs in the desktop media pipeline.

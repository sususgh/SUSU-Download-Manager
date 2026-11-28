# Web video and image downloads

This document defines the planned browser-media download workflow. It is a feature specification, not a claim that media extraction or downloading is already implemented.

## Supported media sources

- Direct video and audio files exposed by a page, such as MP4, WebM, and common audio formats.
- HTML5 media elements and their accessible `src` / `currentSrc` URLs.
- Non-DRM HLS (`.m3u8`) and DASH (`.mpd`) streams when the manifest and media segments are directly accessible to the user.
- Images exposed by page elements, including common raster formats and browser-supported image formats.
- User-pasted direct media URLs and batch lists of media URLs.

Do not bypass DRM, encrypted media systems, paywalls, authentication, signed-URL restrictions, or other website access controls. Do not extract private page content or browser credentials. The extension must operate only on content the user is authorized to access and save.

## Browser interaction

- Provide a context-menu action **Download video** for detected video/media elements and media links.
- Provide **Download image** for an image element or image link.
- Provide an optional one-click image-download mode, disabled by default, so ordinary image clicks continue to behave normally unless the user enables the mode.
- Provide a toolbar popup listing media detected on the current page, with format, resolution/size when available, and a user-selected download action.
- Send only the selected media URL and minimal required metadata to the desktop app through the permission-scoped Native Messaging bridge.
- Never silently collect all page media, cookies, passwords, authorization headers, or page DOM content. No hidden background scraping.

## Segmented media transfer

- Reuse the shared HTTP download core for direct media files.
- Probe byte-range support and validate HTTP 206 / Content-Range before parallelizing.
- Allow a configurable 1–128 connection ceiling, with a conservative adaptive default.
- For HLS/DASH, schedule accessible media segments as discrete tasks and assemble output only when the stream format and container allow safe remuxing. Preserve required initialization segments and timing metadata.
- Fall back to a safe single-connection or sequential strategy when range requests are unsupported, the server rejects parallel requests, or the manifest requires ordered retrieval.
- Support pause/resume, retries, queueing, progress, speed limits, and integrity checks where the source provides verifiable hashes.

128 connections is a maximum setting, not a speed guarantee. Respect origin limits and avoid request bursts that could overload a site.

## Legal and security boundaries

- Support lawful downloads of public, user-owned, licensed, or otherwise authorized media, including adult material where the user is legally permitted to access and save it.
- Do not bypass DRM, paywalls, access controls, or age/region gates.
- Do not defeat anti-bot controls or reuse session credentials outside the browser's normal authorized context.
- Show the source page/domain and destination path before starting where practical; let users cancel and remove tasks.
- Treat filenames, URLs, manifests, segment paths, and metadata as untrusted input. Sanitize output paths and prevent path traversal.
- Never execute downloaded files automatically.

## Compatibility and tests

Test direct MP4/WebM downloads, image downloads, image links, multiple images selected by the user, HLS and DASH non-DRM streams, range-supported and range-unsupported servers, expired URLs, retries, pause/resume, malformed manifests, path traversal attempts, and Windows/Linux/macOS filesystem behavior. Browser support depends on the extension platform and Native Messaging host availability.

# Architecture

## Components
1. Cross-platform desktop shell — task list, categories, queue, settings, progress, and notifications. Tauri 2 with a Rust backend is the proposed direction for Windows and Linux.
2. Download core — HTTP capability probing, range planning, concurrent workers, retry/resume state, checksums, and speed limiting.
3. Browser extension — Chromium Manifest V3 extension for Chrome and Edge, with explicit context-menu handoff and opt-in download observation.
4. Native Messaging host — OS-specific local bridge that validates messages and accepts explicitly requested tasks.
5. Torrent adapter — isolated BitTorrent engine integration for .torrent and magnet tasks, torrent creation, and seeding.\n6. Browser media adapter — detects user-selected, directly accessible media sources and hands them to the shared download core.

## HTTP segmentation
The setting allows 1–128 connections. Do not assume a server supports segmentation just because HEAD advertises it. Verify a byte-range request, validate HTTP 206 and Content-Range, and fall back to one connection if support is absent or inconsistent.

128 is a configurable ceiling, not a promise of higher speed. Use a conservative default and respect server limits, retries, and user speed caps.

## BitTorrent subsystem
Keep BitTorrent as a dedicated engine adapter behind a stable task API so the UI and task database do not depend on one engine's internal types. Required operations:

- Add a task from a local .torrent file or magnet URI.
- Resolve magnet metadata and display name, file list, total size, trackers, and info hash.
- Download selected files/pieces with piece verification and safe resume data.
- Create .torrent metadata from a user-selected file or directory; calculate piece hashes locally and let the user set piece size, tracker announce URLs, and private/public torrent flag.
- Export the resulting .torrent file to a user-selected destination. Never publish or announce a newly created torrent until the user explicitly starts seeding.
- Seed completed data with upload limits, pause/resume, and optional ratio/time stop rules.
- Display peers, seeds, swarm availability, tracker/DHT state, and upload/download rates.

Support BitTorrent v1 first; evaluate v2 and hybrid torrents as a separately tested compatibility milestone. Validate generated metadata against known-good clients and verify that the source files still match the generated piece hashes before seeding.

## Web video and image downloads\nUse the browser extension to offer explicit Download video / Download image actions for detected media elements and links. Support direct media files and non-DRM HLS/DASH streams only when accessible to the user. For HLS/DASH, schedule media segments and preserve initialization/timing metadata for safe assembly or remuxing. Reuse the HTTP core's range probe and 1–128 connection ceiling for direct files; use sequential fallback when range support or manifest semantics require it. A one-click image mode is optional and disabled by default so normal page clicks are not hijacked. Never bypass DRM, paywalls, login requirements, or other access controls.\n\n## Native host task handoff\nThe `native-host` workspace crate implements Chromium Native Messaging framing and validates incoming enqueue messages. It atomically writes accepted HTTP(S) tasks into a per-user inbox. The desktop application must watch and consume this inbox before browser handoff becomes end-to-end; installers must also register the host manifest with the exact extension origin.\n\n## Local bridge security
- Use Chrome/Edge Native Messaging with a narrowly scoped host manifest.
- Validate every message and cap message sizes.
- Never request or transmit browser cookies, passwords, authorization headers, or page DOM content.
- Do not silently cancel browser downloads.
- Require explicit opt-in before observing download events for handoff.
- If a loopback listener is ever added, bind only to loopback and protect it with an installation-time pairing token.

## Persistence and packaging
The planned task database stores URLs, output paths, segment state, timestamps, retry counts, and integrity metadata. Torrent tasks additionally store info hash, selected files, piece verification state, tracker/DHT metadata, and seeding preferences. Platform-specific installers register the desktop app and Native Messaging host and provide repair/uninstall behavior.

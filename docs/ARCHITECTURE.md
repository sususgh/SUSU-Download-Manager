# Architecture

## Components
1. Windows desktop shell — task list, categories, queue, settings, progress, and notifications. Tauri 2 with a Rust backend is the proposed direction.
2. Download core — HTTP capability probing, range planning, concurrent workers, retry/resume state, checksums, and speed limiting.
3. Browser extension — Chromium Manifest V3 extension for Chrome and Edge, with explicit context-menu handoff and opt-in download observation.
4. Native Messaging host — Windows-installed local bridge that validates messages and accepts explicitly requested tasks.
5. Torrent adapter — isolated BitTorrent engine integration for .torrent and magnet tasks.

## HTTP segmentation
The setting allows 1–128 connections. Do not assume a server supports segmentation just because HEAD advertises it. Verify a byte-range request, validate HTTP 206 and Content-Range, and fall back to one connection if support is absent or inconsistent.

128 is a configurable ceiling, not a promise of higher speed. Use a conservative default and respect server limits, retries, and user speed caps.

## Local bridge security
- Use Chrome/Edge Native Messaging with a narrowly scoped host manifest.
- Validate every message and cap message sizes.
- Never request or transmit browser cookies, passwords, authorization headers, or page DOM content.
- Do not silently cancel browser downloads.
- Require explicit opt-in before observing download events for handoff.
- If a loopback listener is ever added, bind only to loopback and protect it with an installation-time pairing token.

## Persistence and packaging
The planned task database stores URLs, output paths, segment state, timestamps, retry counts, and integrity metadata. The Windows installer will install the desktop application, register the Native Messaging host, and provide repair/uninstall behavior.

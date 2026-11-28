# SUSU Download Manager

A Windows-first open-source download manager with a Chromium browser extension and a local download engine.

> Status: early development. This repository is not yet a released installer. The initial commit establishes the project structure, segmentation planner, extension scaffold, architecture, and CI checks.

## Planned features
- Windows desktop download manager.
- Chrome and Microsoft Edge extension (Manifest V3).
- Secure local bridge between extension and Windows companion.
- HTTP/HTTPS downloads, pause/resume, retries, queues, speed limits, and integrity checks.
- Configurable 1–128 connections when the origin supports byte-range requests; automatic single-connection fallback otherwise.
- BitTorrent .torrent and magnet support.

## Layout
- apps/windows — Tauri 2 Windows desktop shell and interface.
- crates/download-core — Rust download planning primitives.
- extension — Chrome / Edge extension.
- docs — architecture and roadmap.
- .github/workflows — continuous integration.

## Build the core
Install stable Rust, then run:

    cargo fmt --all -- --check
    cargo test --workspace

## Load the extension for development
1. Open chrome://extensions or edge://extensions.
2. Enable Developer mode.
3. Choose Load unpacked and select the extension directory.

The extension scaffold supports an explicit context-menu handoff. Full desktop handoff requires the Native Messaging host, which is not yet implemented.

## Security
The extension handles user-selected links and opt-in download observation. It does not collect passwords, cookies, or private browsing content, and does not bypass website access controls.

See docs/ARCHITECTURE.md and docs/ROADMAP.md. Licensed under MIT; see LICENSE.

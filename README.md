# SUSU Download Manager

A cross-platform open-source download manager targeting Windows 10, Windows 11, and Linux, with Chromium browser integration and a shared Rust download engine.

> **Development status:** early development. This repository is not yet a released installer. The current codebase contains the initial project structure, download segmentation planner, browser-extension scaffold, architecture notes, and CI configuration. Platform support below describes the project targets, not a claim that installers have already been built or tested on every OS.

## Supported platform targets

| Platform | Planned package formats | Notes |
|---|---|---|
| Windows 11 | `.exe` installer, `.msi` | Native desktop application and local browser bridge |
| Windows 10 | `.exe` installer, `.msi` | Target Windows 10 1809 or later; validate on clean Windows 10 images before release |
| Linux | `.AppImage`, `.deb` | Shared Rust engine; package and desktop integration depend on distribution |

The desktop shell is based on Tauri 2 and Rust so the download engine can be shared across Windows and Linux. Linux packaging and native messaging registration will use platform-specific installers/scripts where required.

## Planned features

- Windows 10, Windows 11, and Linux desktop clients.
- Chrome and Microsoft Edge extension (Manifest V3), where the browser is available.
- Platform-specific Native Messaging host for secure local communication between the extension and desktop client.
- HTTP/HTTPS downloads, pause/resume, retries, queues, speed limits, and integrity checks.
- Browser-assisted downloads of directly accessible video/audio, non-DRM HLS/DASH streams, and images; image context-menu download plus optional one-click image mode.
- Multi-connection media downloads up to the configured 1–128 ceiling when the origin supports byte ranges; safe sequential fallback otherwise.
- Configurable 1–128 connections when the origin supports byte-range requests; automatic single-connection fallback otherwise.
- **Full BitTorrent support:** import `.torrent` files, open magnet links, create and export `.torrent` files from user-selected files/folders, seed completed torrents, and inspect peers, seeds, trackers, DHT, and transfer statistics.
- Installers and setup instructions for each supported operating system.

## Layout

- `apps/windows` — current Tauri desktop-shell scaffold; planned to become a shared cross-platform desktop app.
- `crates/download-core` — Rust download planning primitives.
- `extension` — Chrome / Edge extension.\n- `native-host` — Rust Native Messaging bridge; currently persists validated tasks to a local inbox pending desktop-consumer integration.
- `docs` — architecture, platform support, BT specification, and roadmap.
- `.github/workflows` — continuous integration.

## Build the Rust core

Install stable Rust, then run:

    cargo fmt --all -- --check
    cargo test --workspace

## Desktop build prerequisites

Install the Tauri 2 prerequisites for your operating system before building the desktop shell. Linux builds require the relevant system webview and development libraries for the target distribution. See the official Tauri prerequisites documentation: https://v2.tauri.app/start/prerequisites/

## Load the extension for development

1. Open `chrome://extensions` or `edge://extensions`.
2. Enable Developer mode.
3. Choose **Load unpacked** and select the `extension` directory.

The extension scaffold supports an explicit context-menu handoff. The Native Messaging host is implemented as an initial task-inbox bridge. The desktop inbox consumer and OS-specific host registration are still required for end-to-end downloads.

## Security and responsible sharing

The extension handles user-selected links and opt-in download observation. It does not collect passwords, cookies, or private browsing content, and it does not bypass website access controls. The torrent creator hashes files locally and does not upload or publish them automatically. Users choose whether and where to share their generated torrent.

See [docs/MEDIA-DOWNLOADS.md](docs/MEDIA-DOWNLOADS.md), [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), [docs/PLATFORMS.md](docs/PLATFORMS.md), [docs/BT.md](docs/BT.md), and [docs/ROADMAP.md](docs/ROADMAP.md). Licensed under MIT; see [LICENSE](LICENSE).

# Platform support

## Product targets

SUSU Download Manager is intended to ship as a desktop application for:

- **Windows 11** — primary Windows target.
- **Windows 10** — compatibility target, with Windows 10 1809+ as the initial engineering baseline. Actual support must be verified against clean virtual machines and the final Tauri/WebView2 runtime.
- **Linux** — initial packaging targets are AppImage and Debian/Ubuntu `.deb`. Other distributions may be supported after packaging and dependency validation.

These are product targets. They must not be presented as tested/released support until CI builds and manual smoke tests pass on the corresponding operating systems.

## Architecture

- Keep HTTP transfer logic, segmentation, retries, resume metadata, checksums, and torrent integration in shared Rust crates.
- Keep OS-specific behavior behind small platform adapters: download directory selection, notifications, process integration, installer registration, and Native Messaging host registration.
- Use Tauri 2 for the desktop shell. Build and package separately for each operating system.
- Keep the Chrome/Edge Manifest V3 extension shared where possible. Native Messaging host manifests and installation paths are OS-specific.

## Planned release artifacts

| OS | Artifacts |
|---|---|
| Windows 11 | x64 installer: `.exe` and/or `.msi` |
| Windows 10 | x64 installer: `.exe` and/or `.msi` |
| Linux | x86_64 `.AppImage` and Debian/Ubuntu `.deb` |

Additional architectures such as ARM64 should be added only after the Rust dependencies, desktop shell, and torrent engine are validated on those targets.

## Release validation checklist

- Build the Rust workspace and desktop shell on the target OS.
- Install on a clean OS image and verify launch, upgrade, and uninstall.
- Verify file permissions, destination selection, long-running transfers, pause/resume, and disk-full behavior.
- Verify Native Messaging registration and Chrome/Edge handoff on each supported OS.
- Verify HTTP Range fallback and 1–128 connection scheduling against test servers.
- Verify torrent downloads, checksums, and graceful shutdown.
- Publish checksums and signed release artifacts where signing infrastructure is available.

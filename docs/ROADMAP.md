# Roadmap

## Phase 1 — Repository foundation
- [x] Public repository and project documentation
- [x] Rust workspace and 1–128 segment planner
- [x] Chrome / Edge Manifest V3 extension scaffold
- [x] Initial CI workflow

## Phase 2 — Download engine
- [ ] HTTP/HTTPS request and range capability probe
- [ ] Concurrent segment workers with adaptive limits
- [ ] Pause, resume, retry, and crash recovery
- [ ] Safe temporary-file management and segment merge
- [ ] SHA-256 integrity verification
- [ ] Queue, category, and speed-limit model

## Phase 3 — Windows desktop client
- [ ] Tauri 2 desktop shell
- [ ] Download task table and task details
- [ ] Settings for 1–128 connections, paths, and limits
- [ ] Notifications and startup behavior
- [ ] Windows installer and uninstaller

## Phase 4 — Browser integration
- [ ] Native Messaging host
- [ ] Secure host registration and extension pairing
- [ ] Chrome and Edge integration testing
- [ ] User-controlled download interception
- [ ] Official extension store submissions

## Phase 5 — BitTorrent and release
- [ ] .torrent and magnet support
- [ ] Peer/seed and torrent task details
- [ ] Windows signing and reproducible release builds
- [ ] Automated release artifacts and checksums
- [ ] Documentation and first stable release

A feature is complete only after implementation, tests, and documentation.

# Roadmap

## Phase 1 — Repository foundation
- [x] Public repository and project documentation
- [x] Rust workspace and 1–128 segment planner
- [x] Chrome / Edge Manifest V3 extension scaffold
- [x] Initial CI workflow
- [x] Windows 10, Windows 11, and Linux platform targets documented
- [x] Full BitTorrent feature scope documented

## Phase 2 — Download engine
- [x] HTTP range capability probe using GET bytes=0-0
- [x] Concurrent segment workers with strict 206 and Content-Range validation
- [x] Bounded retry for failed segments
- [x] Unique temporary-file staging and final promotion after completion
- [x] Optional SHA-256 verification before destination promotion
- [ ] Persistent segment manifest and crash recovery
- [ ] Pause, resume, and cancel controls
- [ ] Adaptive connection limits based on server response and throughput
- [ ] Direct media file downloads with range-aware segmentation (1–128 ceiling)
- [ ] Browser video/audio and image detection with explicit user-initiated handoff
- [ ] Non-DRM HLS/DASH segment scheduling and safe assembly/remuxing
- [ ] Image context-menu download and optional one-click image mode
- [ ] Queue, category, and speed-limit model
- [ ] End-to-end HTTP integration tests on Windows and Linux

## Phase 3 — Cross-platform desktop client
- [ ] Shared Tauri 2 desktop shell for Windows and Linux
- [ ] Download task table and task details
- [ ] Settings for 1–128 connections, paths, and limits
- [ ] Notifications and startup behavior
- [ ] Windows 10/11 installers and Linux AppImage/DEB packages

## Phase 4 — Browser integration
- [ ] Native Messaging host for Windows and Linux
- [ ] Secure host registration and extension pairing
- [ ] Chrome and Edge integration testing
- [ ] User-controlled download interception
- [ ] Official extension store submissions

## Phase 5 — BitTorrent engine and creator
- [ ] Import and parse .torrent files (single-file and multi-file)
- [ ] Open magnet links and fetch metadata
- [ ] Peer-wire transfer, piece scheduling, and integrity verification
- [ ] DHT, PEX, tracker announce/scrape, and UDP tracker support
- [ ] Create .torrent files from user-selected files and folders
- [ ] Piece size selection, SHA-1 v1 and/or SHA-256 v2 piece hashes, and hybrid torrent validation
- [ ] Export generated .torrent files without automatically publishing them
- [ ] Seed completed torrents, including upload limits and ratio controls
- [ ] Peer/seed, tracker/DHT state, upload/download speeds, and availability details
- [ ] Cross-platform BT integration tests

## Phase 6 — Release
- [ ] Windows signing and reproducible release builds
- [ ] Linux package validation
- [ ] Automated release artifacts and checksums
- [ ] Documentation and first stable release

A feature is complete only after implementation, tests, and documentation. A checked implementation milestone is not a claim that the full product is release-ready.

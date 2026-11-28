# BitTorrent: download, create, and seed

This document defines the planned BT feature set. It is a specification, not a claim that the BT engine is already implemented.

## 1. Add and download torrents

- Open local `.torrent` files.
- Accept `magnet:` URIs and resolve metadata before showing the file selection screen.
- Support single-file and multi-file torrents, selective file download, pause/resume, queueing, and safe restart recovery.
- Verify every completed piece against the torrent's piece hashes before marking it complete.
- Show info hash, name, size, progress, peers, seeds, availability, tracker status, DHT status, download speed, and upload speed.

## 2. Create torrent files

Provide a **Create torrent** workflow:

1. User selects one file or a directory.
2. User chooses a piece size (automatic recommendation plus advanced manual selection).
3. User optionally enters one or more tracker announce URLs and a web seed URL.
4. User chooses the private-torrent flag when appropriate.
5. The app scans the selected content and calculates piece hashes locally.
6. The app creates and validates the metainfo, then asks where to save the `.torrent` file.
7. The app offers **Start seeding now** as a separate, explicit action.

Creating a torrent must not silently upload the source data, publish the torrent, or start seeding. A torrent file is metadata; peers still need reachable peers/trackers/DHT and the original data to exchange content.

## 3. Seeding and sharing

- Seed a torrent from the exact source path after verifying its content against the generated metadata.
- Allow pause/resume, upload speed cap, connection cap, and optional ratio/time stop conditions.
- Display uploaded bytes, ratio, connected peers, tracker announce result, and DHT state.
- Warn if the source files have moved or changed since the torrent was created.

## 4. Network capabilities

Planned protocol capabilities:

- BitTorrent peer-wire protocol.
- Tracker announce/scrape over HTTP(S) and UDP where supported.
- DHT peer discovery.
- Peer Exchange (PEX), subject to privacy settings.
- NAT traversal/uTP where supported by the selected engine.
- IPv4 and IPv6 where supported by the runtime and network.

Private torrents must respect private flag semantics: do not use DHT or PEX for private swarms.

## 5. Integrity and safety

- Verify piece hashes before accepting data and before seeding generated torrents.
- Never execute downloaded files automatically.
- Treat torrent names, paths, tracker responses, and peer metadata as untrusted input; prevent path traversal and unsafe output paths.
- Do not automatically expose local folders or seed data without explicit user consent.
- Respect copyright, distribution rights, and network policies.

## 6. Compatibility and tests

- Start with BitTorrent v1 interoperability.
- Evaluate v2 and hybrid torrents as a separate milestone with fixtures from established clients.
- Test magnet metadata resolution, multi-file layout, selective download, resume, corrupted pieces, private torrent behavior, tracker failures, DHT discovery, seed verification, and cross-platform filesystem paths.
- Validate generated `.torrent` files with independent BitTorrent clients before declaring the creator stable.

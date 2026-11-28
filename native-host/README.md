# Native Messaging host

This executable is the local bridge between the Chrome/Edge extension and the desktop downloader.

## Current behavior

- Implements Chromium Native Messaging's 4-byte little-endian length-prefixed JSON protocol.
- Accepts only `enqueue` messages with HTTP(S) URLs.
- Limits incoming messages to 1 MiB and validates URL/title field lengths.
- Writes accepted tasks atomically to the per-user inbox:
  - Windows: `%APPDATA%\\SUSU-Download-Manager\\inbox`
  - Linux: `$XDG_DATA_HOME/SUSU-Download-Manager/inbox`, or `~/.local/share/SUSU-Download-Manager/inbox`

**Important:** this bridge currently persists tasks in the inbox. The desktop application's inbox watcher/consumer and OS-specific Native Messaging registration are the next integration steps. It does not claim that a download has started.

## Build

From the repository root:

```sh
cargo build -p susu-native-host --release
```

The installer must register a Native Messaging manifest named `com.sususgh.download_manager` and point its `path` to the installed executable. The manifest's `allowed_origins` must contain the exact Chrome/Edge extension ID(s).

# Change: Rebuild the desktop app as a cross-platform Rust core with a web frontend

## Why
The current product is an Electron shell that spawns the TypeScript `jav` CLI. Packaging targets Windows only, the UI and the crawler live in two runtimes, and every crawl pays a Node process. A single Rust core with a web frontend can ship the same launcher on Windows, macOS, and Linux without Electron.

## What Changes
- Add a Tauri 2 desktop app whose frontend keeps the current sakura launcher: config drawer, live log, result gallery, actress filter, detail dialog, and magnet export.
- Reimplement crawl, magnet fetch, poster download, and anti-block URL update in Rust. The GUI calls this core in-process. It does not spawn Node.
- Keep the on-disk result format: `filmData.json` plus poster images in the output directory, so existing result folders still open.
- Ship the same core as a `jav` CLI binary with the current `crawl` and `update` flags.
- **BREAKING**: Stop using Electron and the Windows-only portable builder as the desktop distribution. Desktop installers come from Tauri for Windows, macOS, and Linux.
- **BREAKING**: The npm global package is no longer the primary way to install the app. The TypeScript tree stays in the repo until the Rust app matches the behavior in this change, then it is removed in a follow-up.

## Impact
- Affected specs: packaging (npm/Electron distribution removed), desktop-shell (new), crawl-engine (new), results-browser (new)
- Affected code: new `desktop/` workspace (Rust crates + frontend). Existing `src/`, `gui/`, and `package.json` stay until parity.
- New dependencies: Tauri 2, tokio, reqwest, a CSS HTML parser, and the Tauri JS API. No Electron in the new app.

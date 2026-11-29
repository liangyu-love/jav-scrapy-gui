## Context
`jav-scrapy-gui` is a TypeScript four-stage crawler (`src/`) plus an Electron launcher (`gui/`). The launcher builds CLI args, spawns `node dist/jav.js`, streams stdout, and reads `filmData.json` from disk. electron-builder is configured for a Windows x64 portable exe only.

The rewrite replaces that pair with one cross-platform desktop app: a Rust crawl core and a web frontend. The current UI behavior in `gui/index.html`, `gui/renderer.js`, and `gui/styles.css` is the functional baseline. The CLI flags in `src/jav.ts` are the crawl baseline.

This machine does not currently have `cargo` or `node` on `PATH`. Implementation starts by installing a Rust stable toolchain and the Tauri system prerequisites for the host OS.

## Goals / Non-Goals
- Goals:
  - One codebase runs on Windows, macOS, and Linux.
  - Rust owns crawl, files, proxy, cancellation, and result loading.
  - The frontend keeps the current layout and Chinese copy.
  - Existing `filmData.json` folders remain readable.
  - Crawl can be stopped without killing the whole app.
  - A `jav` CLI is built from the same library.
- Non-Goals:
  - Redesigning the visual theme.
  - Changing the target site's parse rules beyond what `src/core/parser.ts` already does.
  - Keeping Electron and the Rust app as two supported GUIs.
  - Publishing a new npm package in this change.
  - A full Puppeteer-equivalent stealth browser in the first milestone. Cloudflare bypass is a later task inside this change and must fail soft when no browser is available.

## Decisions
- Decision: Use Tauri 2 with a Vite frontend, not a pure-Rust toolkit (egui, iced, Slint) and not Electron.
  - Why: The request is a Rust program plus a frontend, and the current UI is already HTML/CSS. Tauri gives native dialogs, clipboard, shell open, and small installers on three desktops.
  - Alternatives considered: Electron keeps the UI but leaves the crawler in Node. Dioxus or egui would throw away the existing screen structure.

- Decision: Put the new app in `desktop/` and leave `src/` and `gui/` in place until the parity checklist in `tasks.md` is done.
  - Why: The TypeScript parser and request handler are the behavior reference. Deleting them first removes the only working crawler.
  - Layout:
    - `desktop/crates/core` — config, HTTP, parser, four-stage pipeline, file output, anti-block URL cache
    - `desktop/crates/cli` — `jav crawl` and `jav update`
    - `desktop/src-tauri` — Tauri commands and event bridge
    - `desktop/ui` — port of the current launcher

- Decision: Run the crawl inside the Tauri process on a tokio runtime. Emit structured progress events to the webview. Do not shell out to Node or to the CLI binary.
  - Why: Stop, progress, and errors stay typed. One single-instance lock remains: a second crawl is rejected while one is active.

- Decision: Reproduce the four-stage pipeline with tokio semaphores.
  - Index pages: 1× `parallel`
  - Detail pages: 0.75× `parallel` (at least 1)
  - File writes: 2× `parallel`
  - Image downloads: 0.5× `parallel` (at least 1)
  - Base delay stays 2 seconds, timeout stays 30000 ms, retry uses 1.5× exponential backoff.

- Decision: HTTP stack is `reqwest` with a cookie jar, configurable proxy (`http`, `https`, `socks5`), optional insecure TLS, and a rotating modern Chrome User-Agent. HTML parsing uses a CSS-selector crate and the same fallbacks as `Parser` in `src/core/parser.ts`.
  - Magnet links stay an AJAX request with the same gid/uc parameters the current handler sends.
  - Output record shape stays `{ title, magnetLinks: [{ link, size }], category, actress }`, appended to `filmData.json`. Poster files stay in the output directory and use the same filename sanitizing rules.

- Decision: Anti-block URLs stay in `~/.jav-scrapy-antiblock-urls.json`. `update` merges newly parsed URLs with that file. Crawl picks one at random when the user does not pass `--base`.

- Decision: System proxy detection is per OS (Windows Internet Settings, macOS system proxy, Linux `http_proxy` / `https_proxy` / `all_proxy`). An explicit proxy field always wins. Precedence is: UI/CLI values, then the local anti-block cache, then the system proxy, then built-in defaults.

- Decision: Cloudflare bypass is optional and off by default. When enabled, the core drives the host's installed Chrome/Chromium through a Rust browser-automation crate for the age-check page only, then returns cookies to reqwest. If no browser exists, the crawl reports a clear error and does not pretend the bypass ran. The first implementable slice ships the flag and the error path before the browser driver, so the rest of the app is not blocked on it.

- Decision: Port the frontend as vanilla TypeScript, not React or Vue.
  - Why: `renderer.js` is already the whole UI. A component framework would rewrite working screens for no behavior gain. Tauri APIs replace `window.javLauncher`.

- Decision: Persist the last output directory and result directory with the Tauri store plugin (or a small JSON file in the app config dir). Keys match the current meaning of `jav-gui-output-dir` and `jav-gui-result-dir`.

## Risks / Trade-offs
- Parser drift against the live site → Port `parser.ts` behavior with fixture HTML captured from the current parser's expected fragments, and compare extracted links, metadata, categories, actresses, and magnets.
- Cloudflare and anti-bot checks are the fragile part of the old Puppeteer pool → Keep bypass optional and isolated. Normal HTTP crawl must work without it.
- No Rust toolchain in the current environment → First task installs stable Rust and verifies `cargo test` before feature work.
- Large rewrite can stall halfway → Tasks are ordered so the result browser and a single-page crawl are usable before proxy, images, and Cloudflare.
- Two implementations in one repo confuse contributors → README points at `desktop/` as the new app and marks `src/` and `gui/` as the legacy reference.

## Migration Plan
1. Add `desktop/` without changing `npm run gui` or `jav` from the TypeScript tree.
2. Implement the core and UI against the specs in this change.
3. Verify with `cargo test` in `desktop/` and a manual pass of the launcher flows: configure, start, stop, read results, copy magnet, export, update URLs.
4. Switch the README quick start to the Tauri app and the Rust `jav` binary.
5. Remove Electron, `gui/`, and the TypeScript crawler only after that parity pass, in a follow-up change. Rollback until then is to ignore `desktop/`.

## Open Questions
- None that block the first slice. Cloudflare's browser driver is intentionally last. If the host has no Chrome, that flag stays an explicit error.

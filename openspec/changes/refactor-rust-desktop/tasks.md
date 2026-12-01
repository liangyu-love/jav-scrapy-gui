## 1. Workspace
- [x] 1.1 Install the stable Rust toolchain and Tauri prerequisites on the host, then confirm `cargo --version` works
- [x] 1.2 Create `desktop/` as a Cargo workspace with `crates/core`, `crates/cli`, and `src-tauri` (Tauri 2)
- [x] 1.3 Create `desktop/ui` with Vite, and move the current launcher markup and styles in without changing layout
- [x] 1.4 Add `desktop/README.md` with dev commands: `cargo test`, `cargo run -p jav-cli`, and the Tauri dev command

## 2. Crawl core
- [x] 2.1 Define config, film, magnet, and progress types matching `src/types/interfaces.ts` and the `filmData.json` object shape
- [x] 2.2 Implement HTTP fetch with timeout, 1.5× backoff retry, cookie header, proxy, and optional insecure TLS
- [x] 2.3 Port HTML parsing for film links, metadata (`gid`, `uc`, `img`, title), categories, actresses, and anti-block URLs
- [x] 2.4 Port magnet AJAX fetch, including largest-only vs all-magnets and the skip-empty-magnet flag
- [x] 2.5 Implement the four-stage pipeline, limit, delay, cancellation, and poster download with a referer
- [x] 2.6 Append sanitized records to `filmData.json` and write poster files into the output directory
- [x] 2.7 Implement `update` against `~/.jav-scrapy-antiblock-urls.json` and random URL selection when `--base` is absent
- [x] 2.8 Detect the system proxy on Windows, macOS, and Linux, with explicit proxy overriding it
- [x] 2.9 Add fixture tests for the parser and for `filmData.json` read/write

## 3. CLI
- [x] 3.1 Implement `jav crawl` with the existing flags: `--parallel`, `--timeout`, `--limit`, `--output`, `--search`, `--base`, `--proxy`, `--delay`, `--nomag`, `--allmag`, `--nopic`, `--cookies`, `--cloudflare`, `--no-strict-ssl`, `--debug`
- [x] 3.2 Implement `jav update`
- [x] 3.3 Stream progress lines the GUI can also consume as structured events

## 4. Desktop shell
- [x] 4.1 Expose Tauri commands: start crawl, start update, stop, pick directory, open path, open external URL, copy text, save text file, load results
- [x] 4.2 Push log and progress events to the webview and enforce a single active job
- [x] 4.3 Wire the ported UI: command preview, drawers, dashboard counts, log filters, directory memory
- [x] 4.4 Load `filmData.json`, match local posters, and support search, actress chips, detail dialog, copy, open-magnet, and txt export

## 5. Cloudflare and packaging
- [x] 5.1 When `--cloudflare` is off, never launch a browser. When it is on and no Chrome/Chromium exists, return a clear error
- [x] 5.2 Drive the host browser for the age-check flow and hand cookies back to the HTTP client
- [x] 5.3 Add Tauri bundle config for Windows, macOS, and Linux, with the app id `com.raawaa.javscrapy`
- [x] 5.4 Point the root README at the Rust app and mark the TypeScript/Electron tree as legacy until a follow-up removes it

## 6. Parity check
- [x] 6.1 `cargo test` passes for parser fixtures, config precedence, and result loading
- [x] 6.2 Manual pass: start crawl, stop crawl, update URLs, reload an existing result directory, filter, copy a magnet, export magnets
- [x] 6.3 Confirm an old `filmData.json` written by the TypeScript app still renders in the new gallery

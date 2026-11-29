## ADDED Requirements

### Requirement: Four-stage crawl pipeline
The engine MUST crawl through index pages, detail pages, file writes, and poster downloads, with concurrency scaled from the `parallel` setting.

#### Scenario: Default concurrency
- **WHEN** the user starts a crawl with parallel set to 4
- **THEN** index fetches use 4 workers, detail fetches use 3, file writes use 8, and image downloads use 2

#### Scenario: Respect the film limit
- **WHEN** the user sets limit to a positive number
- **THEN** the engine stops scheduling new films after that many films are accepted
- **AND** a limit of 0 means no film cap

#### Scenario: Cancel mid-crawl
- **WHEN** the caller cancels an active crawl
- **THEN** in-flight work stops being scheduled and the engine returns without hanging
- **AND** films already written remain in `filmData.json`

### Requirement: Crawl options
The engine MUST honor the same options as the existing `jav crawl` command.

#### Scenario: Search instead of the default list
- **WHEN** a search string is set
- **THEN** the engine fetches search results rather than the plain listing

#### Scenario: Explicit base URL
- **WHEN** the user sets a base URL
- **THEN** that URL is used as the start page
- **AND** the engine does not substitute a random anti-block URL

#### Scenario: Skip films without magnets
- **WHEN** the nomag flag is set and a film has no magnet link
- **THEN** that film is not written to `filmData.json`

#### Scenario: Largest magnet only
- **WHEN** the all-magnets flag is unset
- **THEN** only the largest magnet link is kept for each film

#### Scenario: All magnets
- **WHEN** the all-magnets flag is set
- **THEN** every parsed magnet link for the film is kept

#### Scenario: Skip posters
- **WHEN** the nopic flag is set
- **THEN** the engine does not download poster images

### Requirement: Request behavior
The engine MUST retry failed network calls, apply the configured delay and timeout, and send the configured cookie and proxy.

#### Scenario: Retry with backoff
- **WHEN** a request fails with a retryable network error
- **THEN** the engine retries with a delay that grows by 1.5× from the previous wait
- **AND** the attempt stops after the configured retry count

#### Scenario: Explicit proxy wins
- **WHEN** the user sets a proxy URL and the operating system also has a proxy
- **THEN** requests use the user proxy

#### Scenario: Insecure TLS
- **WHEN** the user disables strict SSL
- **THEN** the HTTP client accepts invalid certificates for that job

### Requirement: Result files
The engine MUST append each film to `filmData.json` in the output directory and store posters beside that file.

#### Scenario: Append a film record
- **WHEN** a film is saved
- **THEN** `filmData.json` is a JSON array containing an object with `title`, `category`, `actress`, and `magnetLinks`
- **AND** each magnet entry has `link` and `size`
- **AND** a record written by the legacy TypeScript app remains valid for this writer to extend

#### Scenario: Unsafe filename
- **WHEN** a title contains characters that are illegal in a file name, or the name is too long
- **THEN** the poster file name is sanitized and the film record is still written

### Requirement: Anti-block URL cache
The engine MUST read and update the anti-block URL list at `~/.jav-scrapy-antiblock-urls.json`.

#### Scenario: Update the cache
- **WHEN** the user runs the URL update
- **THEN** URLs parsed from the current site page are merged into the cache file without dropping existing unique entries

#### Scenario: Random start URL
- **WHEN** a crawl starts without a base URL and the cache file has one or more URLs
- **THEN** the engine chooses one cached URL as the start page

### Requirement: CLI entry
The same engine MUST be usable as a `jav` command-line program.

#### Scenario: Crawl from the terminal
- **WHEN** the user runs `jav crawl` with a supported flag
- **THEN** the engine uses that flag the same way the desktop form does

#### Scenario: Update from the terminal
- **WHEN** the user runs `jav update`
- **THEN** the anti-block cache is refreshed

### Requirement: Optional Cloudflare bypass
Cloudflare bypass MUST be off unless the user enables it, and it MUST NOT be required for a normal crawl.

#### Scenario: Bypass disabled
- **WHEN** the Cloudflare flag is unset
- **THEN** the engine performs the crawl with the HTTP client only

#### Scenario: Browser missing
- **WHEN** the Cloudflare flag is set and no Chrome or Chromium installation can be found
- **THEN** the job fails with an error that names the missing browser
- **AND** the app process stays open

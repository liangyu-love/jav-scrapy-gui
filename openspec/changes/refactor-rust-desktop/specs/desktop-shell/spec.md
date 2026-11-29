## ADDED Requirements

### Requirement: Cross-platform desktop window
The app MUST run as a native desktop window on Windows, macOS, and Linux, with the crawl core inside the same process.

#### Scenario: Launch the window
- **WHEN** the user starts the desktop app
- **THEN** a window opens showing the result gallery, the config drawer, and an idle run state
- **AND** no Node.js process is spawned to host the UI or the crawler

#### Scenario: Close the window while a job is running
- **WHEN** the user closes the last window during an active crawl
- **THEN** the app cancels the crawl and exits

### Requirement: Crawl configuration form
The config drawer MUST expose the current crawl controls and show the equivalent `jav crawl` command before start.

#### Scenario: Build a command preview
- **WHEN** the user sets limit, parallel, timeout, delay, search, base URL, proxy, cookies, output directory, or any of the flags for Cloudflare, skip-empty-magnet, all magnets, skip images, debug, and insecure TLS
- **THEN** the preview text includes `jav crawl` and only the options that have a value or are checked
- **AND** timeout is shown in the preview as milliseconds

#### Scenario: Reject a second job
- **WHEN** a crawl or URL update is already running and the user starts another
- **THEN** the app refuses the new job and writes an error in the log
- **AND** the running job continues

### Requirement: Live job control
The shell MUST start a crawl, start an anti-block URL update, and stop the active job from the config drawer.

#### Scenario: Start a crawl
- **WHEN** the user clicks start
- **THEN** the status becomes running, the log drawer opens, and log lines arrive as the job progresses
- **AND** the start buttons are disabled until the job ends, fails, or is stopped

#### Scenario: Stop a crawl
- **WHEN** the user clicks stop while a job is running
- **THEN** the job cancels, the status returns to idle, and the log records that the task stopped

#### Scenario: Stop with nothing running
- **WHEN** the user stops while no job is running
- **THEN** the app reports that there is no active task

### Requirement: Host integration
The shell MUST provide native directory picking, opening a folder, opening an external URL, copying text, and saving a text file.

#### Scenario: Choose an output directory
- **WHEN** the user picks an output directory
- **THEN** the output field receives that path
- **AND** the path is restored the next time the app launches

#### Scenario: Copy text
- **WHEN** the user copies a magnet link
- **THEN** the system clipboard contains that link and the log records success

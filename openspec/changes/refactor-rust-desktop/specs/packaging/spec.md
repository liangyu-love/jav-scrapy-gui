## REMOVED Requirements

### Requirement: NPM Package Distribution
**Reason**: The installable product becomes a Tauri desktop app built from the Rust core. A global npm install is no longer how users get the GUI or the crawler.
**Migration**: Users install the Windows, macOS, or Linux bundle produced by Tauri, or run the `jav` binary from `cargo build`. The legacy npm package remains only while `src/` is still in the tree.

### Requirement: Package File Exclusion
**Reason**: npm package contents are no longer the distribution contract.
**Migration**: Desktop bundles include the Tauri web assets and the Rust binary. TypeScript source, Electron files, and `node_modules` are not part of the new installer.

### Requirement: .npmignore Configuration
**Reason**: The new app is not published through npm as part of this change.
**Migration**: No `.npmignore` rule applies to the Tauri bundle. Legacy npm ignore rules stay until the TypeScript package is removed.

## ADDED Requirements

### Requirement: Desktop installers
The project MUST be packageable as a desktop application for Windows, macOS, and Linux from the Rust workspace.

#### Scenario: Bundle identity
- **WHEN** a release bundle is configured
- **THEN** the application id is `com.raawaa.javscrapy`
- **AND** the product name remains `JAV Scrapy Launcher`

#### Scenario: Three desktop targets
- **WHEN** the packager is run on a supported host for that target
- **THEN** it can produce an installer or bundle for Windows, macOS, and Linux
- **AND** the bundle does not embed Node.js or Electron

### Requirement: Legacy tree stays until parity
The TypeScript crawler and Electron launcher MUST remain runnable until the Rust app completes the parity tasks in this change.

#### Scenario: New app added beside the old one
- **WHEN** this change is in progress
- **THEN** `desktop/` contains the Rust app
- **AND** `src/` and `gui/` are still present
- **AND** removing them is out of scope for this change

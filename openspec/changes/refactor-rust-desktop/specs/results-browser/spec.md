## ADDED Requirements

### Requirement: Load saved results
The gallery MUST load films from `filmData.json` in a chosen directory and match poster images that sit in that directory.

#### Scenario: Load a result directory
- **WHEN** the user selects a directory that contains `filmData.json` and clicks load
- **THEN** the gallery shows one card per film with title, code when detectable, actresses, categories, magnet count, and poster when a matching image exists

#### Scenario: Missing result file
- **WHEN** the user loads a directory that has no `filmData.json`
- **THEN** the gallery stays empty and shows the missing file path

#### Scenario: Legacy file
- **WHEN** the file was written by the legacy TypeScript crawler
- **THEN** the gallery still lists its films and magnet links

### Requirement: Filter results
The gallery MUST filter by a text query and by actress.

#### Scenario: Text search
- **WHEN** the user types into the search box
- **THEN** cards remain only when the query matches the title, code, actress, category, magnet size, or magnet link

#### Scenario: Actress chip
- **WHEN** the user selects an actress chip
- **THEN** only films listing that actress are shown
- **AND** selecting the same chip again, or the all chip, clears the actress filter

### Requirement: Film detail and magnets
Opening a card MUST show the poster, tags, and magnet list, and MUST let the user copy or hand a magnet to the OS.

#### Scenario: Open detail
- **WHEN** the user activates a result card
- **THEN** a dialog shows the poster, code, actresses, categories, and each magnet link with its size

#### Scenario: Copy and open
- **WHEN** the user copies one link, copies all links, or opens the first link
- **THEN** the clipboard or the system URL handler receives the magnet URI
- **AND** a disabled state is used when the film has no magnets

### Requirement: Export magnets
The user MUST be able to export the magnets of the current filtered set to a text file.

#### Scenario: Export the filtered set
- **WHEN** the user exports and the filtered films contain magnets
- **THEN** a save dialog appears and the written file contains a comment line per film followed by that film's magnet links

#### Scenario: Nothing to export
- **WHEN** the filtered films have no magnet links
- **THEN** no file is written and the log records that there is nothing to export

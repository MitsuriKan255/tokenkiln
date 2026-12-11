# Changelog

All notable changes to Tokenkiln are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org).

## [1.2.0] - 2026-12-11

### Added

- Linux version for x86_64 as an AppImage and a `.deb` package, with the system's own title bar and the same in-app updater
  (an AppImage replaces itself; a `.deb` install asks for your password to update).
- On Linux, Tokenkiln looks for Node.js in your `PATH` and in nvm, Volta, fnm, asdf and npm's user folder.

### Changed

- The "Windows and Linux builds" workflow replaces the Windows-only one; the release script signs all three platforms.
- CI runs the tests on Ubuntu too.

## [1.1.0] - 2026-12-11

### Added

- Windows 10 and 11 version, with its own window buttons, a per-user installer and the same in-app updater.
- `Ctrl` shortcuts on Windows (`F5` also refreshes); `⌘` shortcuts stay on macOS.

### Changed

- The release script builds the Windows installer on GitHub and signs it locally, then publishes both platforms together.
- CI runs the tests on macOS and Windows.

## [1.0.1] - 2026-12-10

First public release.

### Added

- Spend for today, the last 7 and 30 days, this month and all time, compared with the period before.
- Breakdown by agent and by model, stacked daily and hourly charts with tooltips.
- "When you spend" map by weekday and hour, with peak hour, busiest day and main 8-hour window.
- Tokens, messages, active time and cost per message for each period.
- Settings: start-up period, automatic refresh, refresh on focus, appearance, currency and exchange rate,
  cents, first day of the week, update checks and clearing the saved reading.
- In-app updater that downloads signed releases from GitHub.
- Native macOS window with translucent sidebar, light and dark mode.

[1.1.0]: https://github.com/MitsuriKan255/tokenkiln/releases/tag/v1.1.0
[1.0.1]: https://github.com/MitsuriKan255/tokenkiln/releases/tag/v1.0.1

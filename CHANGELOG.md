# Changelog

All notable changes to Tokenkiln are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org).

## [1.8.0] - 2026-12-23

### Added

- Model prices stay up to date between versions: once a week Tokenkiln downloads the public price lists of LiteLLM,
  OpenRouter and models.dev (about 17 MB). Nothing about your usage is sent. Settings → Data has a switch to turn it
  off and a button to update them now, for a model that just came out.
- In the settings, switches and lists have names for screen readers.

## [1.7.0] - 2026-12-23

### Added

- Each agent now shows its official symbol, in its chart color, instead of a colored dot. Agents without a public
  symbol show their initial.
- Models without a price are listed with their tokens and a note, instead of staying hidden or adding a silent $0.
  They no longer lower the cost per million tokens either.
- Long periods are easier to read: past 120 days the chart draws a bar per week, and past two years a bar per month.
- With automatic checks on, Tokenkiln also looks for updates every 6 hours, since it can stay in the menu bar for weeks.
- The exchange rate you type is remembered for each currency.

### Changed

- Newer price lists, which include Claude Opus 5.6 and Sonnet 5.6. In 1.6.0 both showed as $0.
- "vs yesterday at this time" counts the current hour in proportion instead of as a whole hour.
- The chart no longer replays its opening animation on every automatic refresh.

### Fixed

- macOS: with the window closed, the system paused Tokenkiln after a couple of minutes and today's spend in the menu
  bar stopped updating.
- Windows and Linux: opening Tokenkiln again while it was in the system tray started a second copy. It now brings
  the window back.
- macOS and Linux: the first reading never ended if a shell startup file left a program running in the background.
- A program that hangs during a reading (Codex, Antigravity or Tokscale) no longer leaves the window on "Updating…".
- After a failed reading, Tokenkiln tried again every 30 seconds with a message each time. It now waits for the next
  refresh, and keeps trying by itself when there is no usage yet.
- An automatic refresh no longer erases the exchange rate while you type it, and messages show above the settings.
- The chart's scale showed rounded amounts such as $3 for $2.50, and uneven steps in other currencies.
- Turning Codex cloud usage on or off during a reading had no effect until the next one.
- With many agents, the end of the list was cut off. It now scrolls. Agent colors no longer change between periods.
- Shortcuts work with Caps Lock on and on French keyboards, and AltGr no longer triggers them on Windows.
- Settings work with the keyboard alone, and texts fit at the smallest window size.

## [1.6.0] - 2026-12-18

### Added

- Themes: Settings → Theme recolors the window after Codex, Antigravity or VS Code, in light and dark. Claude stays
  the default. Agents keep their own colors in the charts, so each one reads the same in every theme.

## [1.5.1] - 2026-12-17

### Fixed

- On a computer that had never run Tokscale with internet, Codex, Antigravity and most other agents showed their
  tokens but $0 spent: Tokenkiln reads offline, and Tokscale had no price lists to work from. The app now ships
  the price lists from the day it was built and puts them where Tokscale looks, unless newer ones are already
  there. Nothing new goes over the internet.

## [1.5.0] - 2026-12-12

### Added

- On macOS and Linux, Tokenkiln now reads the variables from your shell's startup files (such as `CODEX_HOME`
  or `CLAUDE_CONFIG_DIR`) when it is opened from the Dock, Finder or a desktop launcher, so agents whose logs
  you moved are found. It also uses your shell's PATH to find Codex.
- The chart opens in Tokens when most of the period is Codex cloud usage, until you pick a view yourself.
- The CSV export has a tokens column, and Codex cloud usage comes as its own rows (model "cloud", no cost).
- CI now checks on macOS, Windows and Linux that the bundled Tokscale reads sample logs of Claude Code, Codex
  and Gemini CLI.

### Changed

- Codex cloud is more accurate around midnight. Your Codex account and the local logs can put the same work on
  neighbouring days, so a surplus on one day is first set against a shortfall on the day before or after.

## [1.4.2] - 2026-12-11

### Added

- A Spend / Tokens switch on the chart. The Tokens view stacks each agent's tokens per day or hour, and
  includes Codex cloud usage, so people who mostly use Codex in the cloud see their days in the chart
  even though that usage has no price. The app remembers your choice.

## [1.4.1] - 2026-12-11

### Added

- Codex cloud usage. Codex work done in the cloud, or on another computer, is not in your local logs, so it
  was missing. If Codex is installed, Tokenkiln now asks your own Codex for your account's tokens per day and
  shows what the local logs lack as "Codex cloud", in tokens and without a price (the account does not say
  which model). It finds Codex inside the ChatGPT app on macOS, the Codex app from the Microsoft Store on
  Windows, or on your PATH. This goes over the internet through Codex and your sign-in, at most every
  15 minutes, and you can turn it off in Settings → Data.

## [1.4.0] - 2026-12-11

### Changed

- Node.js is no longer needed. Tokscale now ships inside Tokenkiln (the same tested 4.25.0), so the app works
  as soon as it is installed, reads your usage without going online and never downloads anything from npm.
  On Windows it also brings the Microsoft C++ runtime Tokscale needs, so a fresh PC works too.
- Every app Tokscale reads now shows by its proper name (Antigravity, Gemini CLI, Copilot CLI, Kilo Code, Zed Agent and
  about 60 more) instead of its internal id.

### Added

- Antigravity usage: if you use Antigravity, Tokenkiln asks Tokscale to copy it from Antigravity's local servers
  before each reading. This only talks to Antigravity on your own computer.

## [1.3.0] - 2026-12-11

### Added

- Today's spend in the macOS menu bar or the Windows and Linux system tray, with Open, Refresh and Quit in its menu.
  With it on, closing the window keeps Tokenkiln running there. On by default on macOS and Windows; a switch in Settings.
- Export to CSV: every day, agent and model with its cost, saved to your Downloads folder (`⌘E` / `Ctrl+E`).
- The macOS app is universal, so it runs on Intel Macs too.
- Linux packages for ARM64 (AppImage and `.deb`).

### Changed

- Tokenkiln runs one exact, tested version of Tokscale (4.25.0) instead of whatever npm publishes as latest.
- Every package is built on GitHub and signed on the maintainer's Mac.
- CI checks formatting and lints the Rust code, tests the release helpers and opens the interface in headless Chrome.

### Fixed

- With several Node.js versions in nvm, the newest is used; before, versions were compared as text (v9 came before v22).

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

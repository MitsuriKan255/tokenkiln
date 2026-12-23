<p align="center">
  <img src="docs/icon.png" width="128" height="128" alt="Tokenkiln icon">
</p>

<h1 align="center">Tokenkiln</h1>

<p align="center">
  A small, native-feeling app for macOS, Windows and Linux that shows what your AI coding agents spend.<br>
  Claude Code, Codex, OpenCode and the other agents <a href="https://github.com/junhoyeo/tokscale">Tokscale</a> supports, in one window, without opening a terminal.
</p>

<p align="center">
  <a href="https://tokenkiln.pages.dev"><b>tokenkiln.pages.dev</b></a> · <a href="https://github.com/MitsuriKan255/tokenkiln/releases/latest">Download</a>
</p>

<p align="center">
  <a href="https://github.com/MitsuriKan255/tokenkiln/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/MitsuriKan255/tokenkiln?color=c4502f"></a>
  <img alt="macOS 11+" src="https://img.shields.io/badge/macOS-11%2B-1e1916?logo=apple">
  <img alt="Windows 10+" src="https://img.shields.io/badge/Windows-10%2B-1e1916">
  <img alt="Linux x86_64" src="https://img.shields.io/badge/Linux-x86__64-1e1916?logo=linux&logoColor=white">
  <a href="LICENSE"><img alt="License: Apache-2.0" src="https://img.shields.io/badge/license-Apache--2.0-f2e9da?labelColor=1e1916"></a>
  <a href="https://github.com/MitsuriKan255/tokenkiln/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/MitsuriKan255/tokenkiln/actions/workflows/ci.yml/badge.svg"></a>
  <a href="https://ko-fi.com/mitsurikan255"><img alt="Support on Ko-fi" src="https://img.shields.io/badge/Ko--fi-support%20me-e8572a?logo=ko-fi&logoColor=white"></a>
</p>

<p align="center">
  <img src="docs/screenshot-dark.png" width="860" alt="Tokenkiln in dark mode, showing 30 days of spend by agent, model and hour">
</p>

> The screenshots use made-up demo data.

## Why

Agents like Claude Code and Codex keep detailed logs on your computer, and
[Tokscale](https://github.com/junhoyeo/tokscale) turns them into token and cost numbers. Tokscale lives in
the terminal. Tokenkiln puts the answers you check every day in a window you can leave open:
how much did I spend today, this week, this month, on which agent and which model, and when.

## Features

- **Spend per period**: today, the last 7 or 30 days, this month or all time, compared with the period before.
  Today is compared with yesterday *up to the same hour*, so half a day is never compared with a full one.
- **By agent and by model**: see how the bill splits between Claude Code, Codex, OpenCode and each model they used,
  each agent with its official symbol.
- **Spend or tokens by day or by hour**: stacked bars per agent, with the daily average and a tooltip for every bar.
  The Tokens view also shows Codex cloud usage, which has no price.
- **When you spend**: a weekday × hour map with your peak hour, busiest day and the 8-hour window where most of the money goes.
- **Tokens, messages, active time and cost per message** for the selected period.
- **Today in the menu bar**: today's spend next to the Tokenkiln icon in the macOS menu bar or the system tray
  (on Windows, point at the icon). Closing the window keeps it there; quit from its menu. On by default on macOS and Windows.
- **Export to CSV**: every day, agent and model with its cost in US dollars and its tokens, saved to your Downloads
  folder (`⌘E` / `Ctrl+E`).
- **Settings**: start-up period, automatic refresh, theme (Claude, Codex, Antigravity or VS Code colors), appearance
  (system, light or dark), weekly price updates, currency with your own exchange rate, cents on or off, and the first day of the week.
- **Built-in updater**: checks GitHub Releases, verifies the signature of the download and restarts into the new version.
- **Light on your computer**: no animation loops; at rest it uses ~0% CPU and about 65 MB of memory.

<p align="center">
  <img src="docs/screenshot-light.png" width="420" alt="Tokenkiln in light mode">
  <img src="docs/settings.png" width="420" alt="The settings panel">
</p>

## Install

### macOS

1. Download `Tokenkiln_<version>_universal.dmg` (Apple Silicon and Intel) from the [latest release](https://github.com/MitsuriKan255/tokenkiln/releases/latest).
2. Open it and drag **Tokenkiln** to **Applications**.
3. The app is not notarized by Apple yet, so the first launch is blocked. Open **System Settings → Privacy & Security**
   and click **Open Anyway** next to the Tokenkiln message. If you prefer the terminal:

   ```bash
   xattr -dr com.apple.quarantine /Applications/Tokenkiln.app
   ```

### Windows

1. Download `Tokenkiln_<version>_x64-setup.exe` from the [latest release](https://github.com/MitsuriKan255/tokenkiln/releases/latest).
2. Run it. It installs for your user only, so it does not ask for administrator rights.
3. The installer is not code-signed yet, so Windows SmartScreen may say *Windows protected your PC*.
   Click **More info**, then **Run anyway**.

### Linux

Two packages, each for 64-bit x86 (`amd64`) and for ARM64 (`aarch64` / `arm64`); both need no account and send nothing anywhere.

- **AppImage**, for any distribution: download `Tokenkiln_<version>_amd64.AppImage`, make it executable and open it.

  ```bash
  chmod +x Tokenkiln_*_amd64.AppImage
  ./Tokenkiln_*_amd64.AppImage
  ```

  On Ubuntu 22.04 and later, AppImages need `libfuse2` (`sudo apt install libfuse2`, or `libfuse2t64` on 24.04).
  On ARM64 the file is `Tokenkiln_<version>_aarch64.AppImage`.
- **.deb**, for Debian, Ubuntu and their derivatives: `sudo apt install ./Tokenkiln_<version>_amd64.deb`
  (`_arm64.deb` on ARM64).
  It pulls in WebKitGTK and the other libraries it needs.

If the window stays blank (some graphics drivers and virtual machines), start it with
`WEBKIT_DISABLE_COMPOSITING_MODE=1` before the command.

On every system, updates install from inside the app afterwards (**Settings → Updates**).
An AppImage replaces itself; a `.deb` install asks for your password to update.

### Requirements

- macOS 11 Big Sur or later on Apple Silicon or Intel,
  Windows 10 or 11, 64-bit (it uses the Microsoft Edge WebView2 runtime, which both versions already include),
  or a 64-bit Linux desktop (x86_64 or ARM64) with WebKitGTK 4.1 (Ubuntu 22.04, Debian 12, Fedora 38 or newer).
  The menu bar option needs `libayatana-appindicator3` on Linux; the `.deb` installs it.
- At least one agent that Tokscale can read, such as Claude Code, Codex, OpenCode, Gemini CLI or Antigravity.
  Nothing else: Tokscale ships inside Tokenkiln, so you don't need Node.js.

## How it works

```
Tokenkiln (Tauri window)
   └─ Rust command load_usage
        ├─ tokscale antigravity sync            → only if you use Antigravity: copies its usage from its local servers
        ├─ tokscale graph --offline             → cost and tokens per day, per agent and model
        └─ tokscale hourly --json --offline     → cost per hour
```

Tokscale 4.25.0 ships inside the app, next to Tokenkiln's own program. Both reads run in parallel. Only aggregated numbers reach the interface: no file paths, project names or chat text.
The last reading is kept on your computer so the window opens instantly, then refreshes in the background.

Costs are **estimates at API list prices** from Tokscale. If you use a subscription plan, they show what the same
usage would cost through the API, not what you pay. The price lists come inside the app, so costs work
without internet from the first day, and are downloaded again once a week. A model that is not in them yet is listed
with its tokens and no price. If you also use the Tokscale command and it has
fetched newer prices, Tokenkiln keeps those.

### Privacy and network use

Tokenkiln has no telemetry and no account. It uses the network for three things, and you can turn off any of them in
Settings:

- The update check, which reads `latest.json` from this repository's GitHub Releases.
- Codex cloud usage. If Codex is installed, Tokenkiln asks your own Codex for your account's daily token usage, so
  cloud tasks and work on other computers show up as "Codex cloud". Codex asks OpenAI with your own sign-in, at most
  every 15 minutes. Only the tokens per day come back; the account does not say which model, so they have no price.
- Model prices. Once a week, Tokscale downloads the public price lists of LiteLLM (from GitHub), OpenRouter and
  models.dev, about 17 MB. They are the same files for everyone, and nothing about your usage is sent.

Reading the local logs happens offline; the Antigravity step only talks to Antigravity's own servers on your computer
(127.0.0.1).

## Build from source

You need [Rust](https://rustup.rs) (stable), the Tauri CLI 2 and Python 3.
On Linux you also need the WebKitGTK development files; on Debian and Ubuntu:
`sudo apt install libwebkit2gtk-4.1-dev librsvg2-dev libxdo-dev libssl-dev`.

```bash
cargo install tauri-cli --version "^2"
git clone https://github.com/MitsuriKan255/tokenkiln.git
cd tokenkiln
python3 scripts/fetch_tokscale.py   # puts Tokscale in src-tauri/binaries; the build needs it
cd src-tauri
cargo tauri dev      # run with live reload
cargo tauri build    # build Tokenkiln.app and the .dmg, the Windows installer, or the AppImage and .deb
cargo test           # run the tests
```

`cargo tauri build` also creates updater artifacts, which need a signing key. To build without one, turn them off for
that build:

```bash
cargo tauri build --config '{"bundle":{"createUpdaterArtifacts":false}}'
```

To work on the interface without building the app, serve the repository root and open the page in a browser.
It loads made-up demo data from `dev/demo.js`:

```bash
python3 -m http.server 8000
# then open http://localhost:8000/ui/index.html
```

## Project layout

```
ui/index.html          the whole interface: HTML, CSS and JavaScript, no build step
src-tauri/src/main.rs  runs Tokscale, shapes the data, update and link commands
src-tauri/tauri.conf.json  window, bundle and updater settings
src-tauri/tauri.windows.conf.json  Windows overrides: own window buttons, NSIS installer
src-tauri/tauri.linux.conf.json    Linux overrides: system title bar, AppImage and .deb
dev/demo.js            synthetic data for the browser preview
scripts/release.sh     builds, signs and publishes a release
scripts/screenshots/   redraws the README and website screenshots from invented data
website/               the project website: static HTML and CSS, deployed on Cloudflare Pages
docs/                  icon and screenshots for this README
```

## Website

`website/` is the project site: plain HTML, CSS and two small scripts, with no build step and no third-party requests.
It follows the system light or dark setting and has a switch to change it.
Security headers (a strict Content Security Policy, HSTS, cross-origin isolation and more) live in `website/_headers`.
To preview it locally with the same headers and clean URLs:

```bash
python3 scripts/serve-website.py
# then open http://127.0.0.1:8000
```

It is deployed on Cloudflare Pages at <https://tokenkiln.pages.dev>, connected to this repository: every push to `main` publishes `website/` (no build command).

## Screenshots

The screenshots in `docs/` and `website/img/` show the real interface with invented usage, never anyone's real numbers.
After a change to the interface, redraw them all, along with the website's social preview image (macOS only; needs Xcode command line tools, Node.js and `cwebp` from `brew install webp`):

```bash
scripts/screenshots/make.sh
```

The data comes from `scripts/screenshots/demo-data.js`, with the clock fixed on 11 December 2026, so every run draws the same month.
The script ends by printing the figures the website quotes (`node scripts/screenshots/figures.js` prints them too); if you change the data, update them in `website/index.html`.

## Releasing

Releases are signed with the updater key, which stays on the maintainer's Mac (by default in
`~/.tauri/tokenkiln.key`) and never goes to GitHub:

1. Bump `version` in `src-tauri/tauri.conf.json` and `src-tauri/Cargo.toml`. To move to a newer Tokscale, change
   `VERSION` and the hashes in `scripts/fetch_tokscale.py` after trying it with your own data.
2. Add a section for it to [CHANGELOG.md](CHANGELOG.md), then commit and push to `main`.
3. Run `scripts/release.sh`. It starts the **Release builds** workflow on GitHub (macOS universal, Windows, Linux x86_64
   and ARM64), downloads and signs every package here, writes `latest.json` and publishes the GitHub release.
   The file names live in `scripts/release_files.py`.
   Use `PRERELEASE=1 scripts/release.sh` for a test release that the in-app updater does not offer yet.
4. For a normal release the script also points `website/index.html` at the new files (links, sizes and SHA-256).
   Commit that change and redeploy the site.

## Contributing

Bug reports, ideas and pull requests are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) first.
Problems with the numbers themselves (a missing agent, a wrong model price) usually belong to
[Tokscale](https://github.com/junhoyeo/tokscale/issues).

## Support

If Tokenkiln is useful to you, you can support its development on [Ko-fi](https://ko-fi.com/mitsurikan255). Thank you!

## Credits

- [Tokscale](https://github.com/junhoyeo/tokscale) by junhoyeo does the hard part: reading agent logs and pricing them.
- Built with [Tauri](https://tauri.app).
- The agents' symbols come from [Lobe Icons](https://github.com/lobehub/lobe-icons) and [Simple Icons](https://simpleicons.org).
  They are trademarks of their owners and only identify each agent.

Tokenkiln is an independent project. It is not affiliated with Anthropic, OpenAI, OpenCode or Tokscale.

## License

Licensed under the [Apache License 2.0](LICENSE). See [NOTICE](NOTICE).

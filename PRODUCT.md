# Product

<!-- impeccable:product-schema 1 -->

## Platform

web (the marketing site in `website/`); the app itself is a Tauri desktop app for macOS, Windows and Linux.

## Stack

Website: plain static HTML and CSS, no framework and no build step, deployed on Cloudflare Pages. Chosen by the maintainer for speed and a small attack surface.

## Users

Developers who use AI coding agents (Claude Code, Codex, OpenCode and the others Tokscale reads) and want to know what that usage costs without opening a terminal. They arrive from GitHub, a post or a link from another developer, usually on a desktop computer, and decide in a minute whether to download.

## Product Purpose

Tokenkiln is a small desktop app that shows what your AI coding agents spend: today, this week, this month, by agent, by model and by hour. The website exists to get the right people to download it, to make them trust it enough to run an unsigned, open-source app, and to give them a way to support the project.

## Positioning

A native window over Tokscale's numbers: no terminal, no account, no telemetry, nothing leaves the computer except the update check against GitHub Releases and, for Codex users, the account-usage request their own Codex makes to OpenAI (Settings can turn off both). Open source under Apache-2.0.

## Operating Context

- Downloads come from GitHub Releases: a universal `.dmg` for macOS 11+ (Apple Silicon and Intel), a per-user NSIS `.exe` for Windows 10/11 x64, and an AppImage and `.deb` for Linux on x86_64 and ARM64.
- The macOS build is not notarized and the Windows installer is not code-signed, so first launch needs Gatekeeper's "Open Anyway" or SmartScreen's "Run anyway". The site must explain this plainly.
- Nothing to install besides the app: Tokscale ships inside it (no Node.js).
- Costs are estimates at API list prices, not what a subscription plan bills.

## Capabilities and Constraints

- Periods: today, last 7 days, last 30 days, this month, all time, compared with the previous period.
- Breakdown by agent (each with its official symbol) and model; stacked daily/hourly chart of spend or tokens; weekday × hour "When you spend" map.
- Settings: start-up period, auto refresh, theme (Claude by default, or Codex, Antigravity and VS Code colors), appearance, currency with own exchange rate, cents, week start, update checks, Codex cloud usage, weekly model price updates.
- Signed in-app updater (minisign) against GitHub Releases.
- Today's spend in the menu bar or system tray, and CSV export of every day, agent and model.

## Brand Commitments

- Name: Tokenkiln.
- Logo (chosen by the maintainer): Bauhaus-style flat mark, a terracotta rounded square with a cream kiln arch, a dark mouth and three orange bars. Source: `ui/index.html` inline SVG, `docs/icon.png`.
- Logo colours: kiln `#c4502f`, fire `#e8572a`, cream `#f2e9da`, ink `#1e1916`.
- Voice: plain, direct, honest about limits (estimates, unsigned builds). No hype.
- Support link: Ko-fi `https://ko-fi.com/mitsurikan255`. Repository: `https://github.com/MitsuriKan255/tokenkiln`.

## Evidence on Hand

- Real screenshots of the app with synthetic demo data: `docs/screenshot-dark.png`, `docs/screenshot-light.png`, `docs/settings.png` (2240×1520).
- The website uses its own screenshots (`website/img/`), rendered from the real app UI with a separate invented dataset, never real usage. Every demo figure on the site (ledger, total, usage history) comes from that same dataset: $595.26 over Nov 12 – Dec 11, 2026. `scripts/screenshots/make.sh` redraws all of them, the README screenshots included, from `scripts/screenshots/demo-data.js`.
- Measured footprint at rest: ~0% CPU, about 65 MB RAM (macOS).
- No users, testimonials, download counts, press or benchmarks exist. Do not invent them.

## Product Principles

1. Trust is earned with facts: say exactly what runs, what touches the network and what does not.
2. Show the real app, never a mock of a better one.
3. Be honest about rough edges (unsigned builds, estimates) instead of hiding them.
4. Supporting the project is an invitation, never a gate.

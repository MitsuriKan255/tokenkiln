# Contributing to Tokenkiln

Thanks for wanting to help! Tokenkiln is small on purpose, so the best contributions keep it simple and fast.

## Before you start

- For anything bigger than a small fix, open an issue first so we can agree on the idea.
- Usage numbers and prices come from [Tokscale](https://github.com/junhoyeo/tokscale).
  If an agent is missing or a price looks wrong, report it there.

## Setting up

You need Rust (stable), the Tauri CLI 2 (`cargo install tauri-cli --version "^2"`) and Python 3.

```bash
python3 scripts/fetch_tokscale.py   # once: puts the Tokscale program the app bundles in src-tauri/binaries
cd src-tauri
cargo tauri dev   # the app with your real usage
cargo test        # Rust tests
cargo fmt && cargo clippy --all-targets -- -D warnings   # what CI checks besides the tests
```

The interface is `ui/index.html`, with no build step and no dependencies. The agents' symbols are in `ui/logos.js`,
written by `scripts/make-logos.py`: to add one, add it there and run the script.
To work on it with demo data, serve the repository root and open `http://localhost:8000/ui/index.html`:

```bash
python3 -m http.server 8000
```

## Guidelines

- Keep the interface dependency-free and light: no animation loops while the window is idle.
- Check your change in light and dark mode and at the minimum window size (900 × 620).
- Never send usage data anywhere. Only aggregated numbers may leave `main.rs`, and only to the interface.
- Interface text is in English, in sentence case.
- Add or update a Rust test when you change how data is built.
- Describe user-visible changes in `CHANGELOG.md` under an "Unreleased" heading.

## Pull requests

1. Fork the repository and create a branch from `main`.
2. Make your change and run `cargo test`, `cargo fmt` and `cargo clippy` in `src-tauri`.
   If you touch the release scripts, run `python3 -m unittest discover -s scripts/tests` from the repository root.
   `python3 scripts/smoke_read.py` checks that the bundled Tokscale still reads sample logs of Claude Code, Codex
   and Gemini CLI and prices them with the bundled price lists; CI runs it on macOS, Windows and Linux.
3. Open a pull request that explains what changed and how you tested it.

By contributing, you agree that your contributions are licensed under the Apache License 2.0.

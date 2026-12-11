#!/usr/bin/env python3
"""Point the website at a release: version, statement date, links, file sizes and SHA-256.

    python3 scripts/update-website.py <version> <folder with the release files> [website/index.html]

scripts/release.sh runs this after building, so the site never links to an old version.
"""
import datetime
import hashlib
import pathlib
import re
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import release_files  # noqa: E402

version, folder = sys.argv[1], pathlib.Path(sys.argv[2])
page = pathlib.Path(sys.argv[3] if len(sys.argv) > 3 else pathlib.Path(__file__).resolve().parent.parent / "website" / "index.html")
# the files the page links to: everything but the updater's own archive
files = {k: folder / f for k, f in release_files.assets(version).items() if k != "mac-update"}
for f in files.values():
    if not f.is_file():
        sys.exit(f"Missing {f}")

html = page.read_text()
V = r"\d+\.\d+\.\d+"
html = re.sub(rf"/releases/download/v{V}/Tokenkiln_{V}_", f"/releases/download/v{version}/Tokenkiln_{version}_", html)
html = re.sub(rf"(<span data-ver>){V}(</span>)", rf"\g<1>{version}\g<2>", html)
today = datetime.date.today()
html = re.sub(r"(<span data-date>)[^<]*(</span>)", rf"\g<1>{today.day} {today:%b %Y}\g<2>", html)
for key, f in files.items():
    sha = hashlib.sha256(f.read_bytes()).hexdigest()
    size = f"{f.stat().st_size / 1_000_000:.1f} MB"
    html, n1 = re.subn(rf'(<code data-sha="{key}">)[0-9a-f]{{64}}(</code>)', rf"\g<1>{sha}\g<2>", html)
    html, n2 = re.subn(rf'(<span data-size="{key}">)[^<]*(</span>)', rf"\g<1>{size}\g<2>", html)
    if not (n1 and n2):
        sys.exit(f"Could not find the {key} checksum or size in {page}")
page.write_text(html)
print(f"Website now points at {version}")

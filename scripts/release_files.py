#!/usr/bin/env python3
"""The files of a Tokenkiln release and the latest.json the in-app updater reads.

    python3 scripts/release_files.py names <version>                 # "key file" per line
    python3 scripts/release_files.py latest <folder> <version> <repo> # writes <folder>/latest.json

scripts/release.sh, scripts/update-website.py and the tests use this one list, so a file
name changes in one place only.
"""
import datetime
import json
import pathlib
import sys


def assets(version):
    """Every file a release publishes, besides the .sig files and latest.json."""
    return {
        "mac": f"Tokenkiln_{version}_universal.dmg",
        "mac-update": f"Tokenkiln_{version}_universal.app.tar.gz",
        "win": f"Tokenkiln_{version}_x64-setup.exe",
        "appimage": f"Tokenkiln_{version}_amd64.AppImage",
        "deb": f"Tokenkiln_{version}_amd64.deb",
        "appimage-arm": f"Tokenkiln_{version}_aarch64.AppImage",
        "deb-arm": f"Tokenkiln_{version}_arm64.deb",
    }


# Updater target -> file. The updater looks for "<os>-<arch>-<installer>" first and then
# "<os>-<arch>", so a .deb install updates with a .deb and an AppImage with an AppImage.
# The universal Mac app serves both Apple Silicon and Intel.
UPDATER = {
    "darwin-aarch64": "mac-update",
    "darwin-x86_64": "mac-update",
    "windows-x86_64": "win",
    "linux-x86_64": "appimage",
    "linux-x86_64-deb": "deb",
    "linux-aarch64": "appimage-arm",
    "linux-aarch64-deb": "deb-arm",
}

# The files that get an updater signature (.sig)
SIGNED = sorted(set(UPDATER.values()))


def latest_json(folder, version, repo, now=None):
    folder = pathlib.Path(folder)
    names = assets(version)
    url = lambda f: f"https://github.com/{repo}/releases/download/v{version}/{f}"
    notes_file = folder / "notes.md"
    notes = notes_file.read_text().strip() if notes_file.is_file() else ""
    now = now or datetime.datetime.now(datetime.timezone.utc)
    platforms = {}
    for target, key in UPDATER.items():
        f = names[key]
        platforms[target] = {"signature": (folder / (f + ".sig")).read_text().strip(), "url": url(f)}
    return {
        "version": version,
        "notes": notes or f"Tokenkiln {version}",
        "pub_date": now.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "platforms": platforms,
    }


def main(argv):
    if len(argv) == 2 and argv[0] == "names":
        for key, f in assets(argv[1]).items():
            print(key, f)
    elif len(argv) == 4 and argv[0] == "latest":
        folder, version, repo = argv[1:]
        data = latest_json(folder, version, repo)
        (pathlib.Path(folder) / "latest.json").write_text(json.dumps(data, indent=2) + "\n")
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:])

#!/usr/bin/env bash
# Builds, signs and publishes a Tokenkiln release on GitHub.
#
#   scripts/release.sh            # notes come from the matching CHANGELOG.md section
#
# Needs: the Tauri CLI, the GitHub CLI (logged in) and the updater signing key.
# The key path defaults to ~/.tauri/tokenkiln.key; override it with TAURI_SIGNING_PRIVATE_KEY.
set -euo pipefail
cd "$(dirname "$0")/.."

REPO="MitsuriKan255/tokenkiln"
ARCH="aarch64"
VERSION=$(python3 -c "import json; print(json.load(open('src-tauri/tauri.conf.json'))['version'])")
TAG="v$VERSION"
KEY="${TAURI_SIGNING_PRIVATE_KEY:-$HOME/.tauri/tokenkiln.key}"

[ -f "$KEY" ] || { echo "Signing key not found at $KEY" >&2; exit 1; }
if gh release view "$TAG" --repo "$REPO" >/dev/null 2>&1; then
  echo "Release $TAG already exists. Bump the version in tauri.conf.json and Cargo.toml first." >&2
  exit 1
fi

echo "Building Tokenkiln $VERSION…"
(cd src-tauri && CI=true TAURI_SIGNING_PRIVATE_KEY="$KEY" \
  TAURI_SIGNING_PRIVATE_KEY_PASSWORD="${TAURI_SIGNING_PRIVATE_KEY_PASSWORD:-}" cargo tauri build)

BUNDLE="src-tauri/target/release/bundle"
OUT="dist/$TAG"
rm -rf "$OUT" && mkdir -p "$OUT"
cp "$BUNDLE/dmg/Tokenkiln_${VERSION}_${ARCH}.dmg" "$OUT/"
cp "$BUNDLE/macos/Tokenkiln.app.tar.gz" "$OUT/Tokenkiln_${VERSION}_${ARCH}.app.tar.gz"
cp "$BUNDLE/macos/Tokenkiln.app.tar.gz.sig" "$OUT/Tokenkiln_${VERSION}_${ARCH}.app.tar.gz.sig"

# Release notes: the CHANGELOG section for this version
awk -v v="$VERSION" '$0 ~ "^## \\[" v "\\]" {on=1; next} /^## \[/ {on=0} on' CHANGELOG.md > "$OUT/notes.md"

# latest.json is what the in-app updater reads
python3 - "$OUT" "$VERSION" "$ARCH" "$REPO" "$TAG" <<'PY'
import json, sys, datetime, pathlib
out, version, arch, repo, tag = sys.argv[1:]
o = pathlib.Path(out)
asset = f"Tokenkiln_{version}_{arch}.app.tar.gz"
notes = (o / "notes.md").read_text().strip() or f"Tokenkiln {version}"
json.dump({
    "version": version,
    "notes": notes,
    "pub_date": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "platforms": {f"darwin-{arch}": {
        "signature": (o / (asset + ".sig")).read_text().strip(),
        "url": f"https://github.com/{repo}/releases/download/{tag}/{asset}",
    }},
}, open(o / "latest.json", "w"), indent=2)
PY

gh release create "$TAG" --repo "$REPO" --title "Tokenkiln $VERSION" --notes-file "$OUT/notes.md" \
  "$OUT/Tokenkiln_${VERSION}_${ARCH}.dmg" \
  "$OUT/Tokenkiln_${VERSION}_${ARCH}.app.tar.gz" \
  "$OUT/Tokenkiln_${VERSION}_${ARCH}.app.tar.gz.sig" \
  "$OUT/latest.json"
echo "Published $TAG"

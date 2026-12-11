#!/usr/bin/env bash
# Builds, signs and publishes a Tokenkiln release on GitHub for macOS, Windows and Linux.
#
#   scripts/release.sh                 # a normal release
#   PRERELEASE=1 scripts/release.sh    # a pre-release: the in-app updater does not see it
#
# Release notes come from the matching CHANGELOG.md section.
# Needs: the Tauri CLI (to sign), the GitHub CLI (logged in) and the updater signing key.
# The key path defaults to ~/.tauri/tokenkiln.key; override it with TAURI_SIGNING_PRIVATE_KEY.
# Every package is built by the "Release builds" workflow on GitHub (macOS universal, Windows,
# Linux x86_64 and ARM64) and signed here, so the key never leaves this machine.
set -euo pipefail
cd "$(dirname "$0")/.."

REPO="MitsuriKan255/tokenkiln"
VERSION=$(python3 -c "import json; print(json.load(open('src-tauri/tauri.conf.json'))['version'])")
TAG="v$VERSION"
KEY="${TAURI_SIGNING_PRIVATE_KEY:-$HOME/.tauri/tokenkiln.key}"
PW="${TAURI_SIGNING_PRIVATE_KEY_PASSWORD:-}"
# key → file name, from the one list in scripts/release_files.py
NAMES=$(python3 scripts/release_files.py names "$VERSION")
name() { awk -v k="$1" '$1 == k {print $2}' <<<"$NAMES"; }
SIGNED=$(python3 -c "import sys; sys.path.insert(0, 'scripts'); import release_files; print(' '.join(release_files.SIGNED))")

[ -f "$KEY" ] || { echo "Signing key not found at $KEY" >&2; exit 1; }
if gh release view "$TAG" --repo "$REPO" >/dev/null 2>&1; then
  echo "Release $TAG already exists. Bump the version in tauri.conf.json and Cargo.toml first." >&2
  exit 1
fi
# GitHub builds from main, so main must be exactly what we release
git fetch -q origin main
if [ -n "$(git status --porcelain)" ] || [ "$(git rev-parse HEAD)" != "$(git rev-parse origin/main)" ]; then
  echo "Commit and push everything to main first." >&2
  exit 1
fi
HEAD_SHA=$(git rev-parse HEAD)

echo "Starting the release builds on GitHub…"
gh workflow run builds.yml --repo "$REPO" --ref main
RUN=""
for _ in $(seq 30); do
  RUN=$(gh run list --repo "$REPO" --workflow builds.yml --event workflow_dispatch --limit 5 \
    --json databaseId,headSha --jq "map(select(.headSha == \"$HEAD_SHA\"))[0].databaseId // empty")
  [ -n "$RUN" ] && break
  sleep 4
done
[ -n "$RUN" ] || { echo "Could not find the release build run." >&2; exit 1; }

echo "Waiting for the builds (run $RUN, about 15 minutes)…"
gh run watch "$RUN" --repo "$REPO" --exit-status >/dev/null

OUT="dist/$TAG"
rm -rf "$OUT" && mkdir -p "$OUT/raw"
gh run download "$RUN" --repo "$REPO" --dir "$OUT/raw"
mv "$OUT/raw/tokenkiln-macos/Tokenkiln.app.tar.gz" "$OUT/$(name mac-update)"
for key in mac win appimage deb appimage-arm deb-arm; do
  f=$(name "$key")
  src=$(find "$OUT/raw" -type f -name "$f" | head -1)
  [ -n "$src" ] || { echo "The builds did not produce $f" >&2; exit 1; }
  mv "$src" "$OUT/$f"
done
rm -rf "$OUT/raw"
chmod +x "$OUT/$(name appimage)" "$OUT/$(name appimage-arm)"
for key in $SIGNED; do
  (cd src-tauri && cargo tauri signer sign -f "$KEY" -p "$PW" --app-version "$VERSION" "../$OUT/$(name "$key")" >/dev/null)
done

# Release notes: the CHANGELOG section for this version
awk -v v="$VERSION" '$0 ~ "^## \\[" v "\\]" {on=1; next} /^## \[/ {on=0} on' CHANGELOG.md > "$OUT/notes.md"

# latest.json is what the in-app updater reads
python3 scripts/release_files.py latest "$OUT" "$VERSION" "$REPO"

UPLOAD=()
while read -r key f; do
  UPLOAD+=("$OUT/$f")
  [ -f "$OUT/$f.sig" ] && UPLOAD+=("$OUT/$f.sig")
done <<<"$NAMES"
UPLOAD+=("$OUT/latest.json")

FLAGS=()
[ -n "${PRERELEASE:-}" ] && FLAGS+=(--prerelease)
gh release create "$TAG" --repo "$REPO" --title "Tokenkiln $VERSION" --notes-file "$OUT/notes.md" ${FLAGS[@]+"${FLAGS[@]}"} "${UPLOAD[@]}"
echo "Published $TAG"

# The website links to stable releases only
if [ -z "${PRERELEASE:-}" ]; then
  python3 scripts/update-website.py "$VERSION" "$OUT"
  echo "website/index.html now points at $VERSION: commit it and redeploy the site."
fi

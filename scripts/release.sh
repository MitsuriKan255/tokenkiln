#!/usr/bin/env bash
# Builds, signs and publishes a Tokenkiln release on GitHub for macOS, Windows and Linux.
#
#   scripts/release.sh                 # a normal release
#   PRERELEASE=1 scripts/release.sh    # a pre-release: the in-app updater does not see it
#
# Release notes come from the matching CHANGELOG.md section.
# Needs: the Tauri CLI, the GitHub CLI (logged in) and the updater signing key.
# The key path defaults to ~/.tauri/tokenkiln.key; override it with TAURI_SIGNING_PRIVATE_KEY.
# macOS is built on this Mac. Windows and Linux are built by the "Windows and Linux builds"
# workflow on GitHub and signed here, so the key never leaves this machine.
set -euo pipefail
cd "$(dirname "$0")/.."

REPO="MitsuriKan255/tokenkiln"
ARCH="aarch64"
VERSION=$(python3 -c "import json; print(json.load(open('src-tauri/tauri.conf.json'))['version'])")
TAG="v$VERSION"
KEY="${TAURI_SIGNING_PRIVATE_KEY:-$HOME/.tauri/tokenkiln.key}"
PW="${TAURI_SIGNING_PRIVATE_KEY_PASSWORD:-}"
WIN_EXE="Tokenkiln_${VERSION}_x64-setup.exe"
LIN_APPIMAGE="Tokenkiln_${VERSION}_amd64.AppImage"
LIN_DEB="Tokenkiln_${VERSION}_amd64.deb"

[ -f "$KEY" ] || { echo "Signing key not found at $KEY" >&2; exit 1; }
if gh release view "$TAG" --repo "$REPO" >/dev/null 2>&1; then
  echo "Release $TAG already exists. Bump the version in tauri.conf.json and Cargo.toml first." >&2
  exit 1
fi
# GitHub builds Windows and Linux from main, so main must be exactly what we release
git fetch -q origin main
if [ -n "$(git status --porcelain)" ] || [ "$(git rev-parse HEAD)" != "$(git rev-parse origin/main)" ]; then
  echo "Commit and push everything to main first." >&2
  exit 1
fi
HEAD_SHA=$(git rev-parse HEAD)

echo "Starting the Windows and Linux builds on GitHub…"
gh workflow run builds.yml --repo "$REPO" --ref main
RUN=""
for _ in $(seq 30); do
  RUN=$(gh run list --repo "$REPO" --workflow builds.yml --event workflow_dispatch --limit 5 \
    --json databaseId,headSha --jq "map(select(.headSha == \"$HEAD_SHA\"))[0].databaseId // empty")
  [ -n "$RUN" ] && break
  sleep 4
done
[ -n "$RUN" ] || { echo "Could not find the Windows and Linux build run." >&2; exit 1; }

echo "Building Tokenkiln $VERSION for macOS…"
(cd src-tauri && CI=true TAURI_SIGNING_PRIVATE_KEY="$KEY" TAURI_SIGNING_PRIVATE_KEY_PASSWORD="$PW" cargo tauri build)

BUNDLE="src-tauri/target/release/bundle"
OUT="dist/$TAG"
rm -rf "$OUT" && mkdir -p "$OUT"
cp "$BUNDLE/dmg/Tokenkiln_${VERSION}_${ARCH}.dmg" "$OUT/"
cp "$BUNDLE/macos/Tokenkiln.app.tar.gz" "$OUT/Tokenkiln_${VERSION}_${ARCH}.app.tar.gz"
cp "$BUNDLE/macos/Tokenkiln.app.tar.gz.sig" "$OUT/Tokenkiln_${VERSION}_${ARCH}.app.tar.gz.sig"

echo "Waiting for the Windows and Linux builds (run $RUN)…"
gh run watch "$RUN" --repo "$REPO" --exit-status >/dev/null
gh run download "$RUN" --repo "$REPO" --name tokenkiln-windows --dir "$OUT/win"
gh run download "$RUN" --repo "$REPO" --name tokenkiln-linux --dir "$OUT/linux"
mv "$OUT/win/$WIN_EXE" "$OUT/linux/$LIN_APPIMAGE" "$OUT/linux/$LIN_DEB" "$OUT/" && rm -rf "$OUT/win" "$OUT/linux"
chmod +x "$OUT/$LIN_APPIMAGE"
for f in "$WIN_EXE" "$LIN_APPIMAGE" "$LIN_DEB"; do
  (cd src-tauri && cargo tauri signer sign -f "$KEY" -p "$PW" --app-version "$VERSION" "../$OUT/$f" >/dev/null)
done

# Release notes: the CHANGELOG section for this version
awk -v v="$VERSION" '$0 ~ "^## \\[" v "\\]" {on=1; next} /^## \[/ {on=0} on' CHANGELOG.md > "$OUT/notes.md"

# latest.json is what the in-app updater reads
python3 - "$OUT" "$VERSION" "$ARCH" "$REPO" "$TAG" "$WIN_EXE" "$LIN_APPIMAGE" "$LIN_DEB" <<'PY'
import json, sys, datetime, pathlib
out, version, arch, repo, tag, win, appimage, deb = sys.argv[1:]
o = pathlib.Path(out)
mac = f"Tokenkiln_{version}_{arch}.app.tar.gz"
url = lambda f: f"https://github.com/{repo}/releases/download/{tag}/{f}"
sig = lambda f: (o / (f + ".sig")).read_text().strip()
notes = (o / "notes.md").read_text().strip() or f"Tokenkiln {version}"
json.dump({
    "version": version,
    "notes": notes,
    "pub_date": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "platforms": {
        f"darwin-{arch}": {"signature": sig(mac), "url": url(mac)},
        "windows-x86_64": {"signature": sig(win), "url": url(win)},
        # the updater looks for "<os>-<arch>-<installer>" first, so .deb installs update with a .deb
        "linux-x86_64": {"signature": sig(appimage), "url": url(appimage)},
        "linux-x86_64-deb": {"signature": sig(deb), "url": url(deb)},
    },
}, open(o / "latest.json", "w"), indent=2)
PY

FLAGS=()
[ -n "${PRERELEASE:-}" ] && FLAGS+=(--prerelease)
gh release create "$TAG" --repo "$REPO" --title "Tokenkiln $VERSION" --notes-file "$OUT/notes.md" ${FLAGS[@]+"${FLAGS[@]}"} \
  "$OUT/Tokenkiln_${VERSION}_${ARCH}.dmg" \
  "$OUT/Tokenkiln_${VERSION}_${ARCH}.app.tar.gz" \
  "$OUT/Tokenkiln_${VERSION}_${ARCH}.app.tar.gz.sig" \
  "$OUT/$WIN_EXE" \
  "$OUT/$WIN_EXE.sig" \
  "$OUT/$LIN_APPIMAGE" \
  "$OUT/$LIN_APPIMAGE.sig" \
  "$OUT/$LIN_DEB" \
  "$OUT/$LIN_DEB.sig" \
  "$OUT/latest.json"
echo "Published $TAG"

# The website links to stable releases only
if [ -z "${PRERELEASE:-}" ]; then
  python3 scripts/update-website.py "$VERSION" "$OUT"
  echo "website/index.html now points at $VERSION: commit it and redeploy the site."
fi

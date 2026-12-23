#!/usr/bin/env bash
# Redraws the app screenshots from invented data (demo-data.js), never real usage:
#   docs/screenshot-dark.png, docs/screenshot-light.png, docs/settings.png   (README, 2240×1520)
#   website/img/screenshot-dark.webp, screenshot-light.webp, settings.webp   (website, 1600 wide)
#   website/img/og.png                                                       (social preview, 1200×630)
# It renders the real app UI (ui/index.html) in WebKit, so it runs on macOS only.
# Needs swiftc (Xcode command line tools), python3, node and cwebp (brew install webp).
# usage: scripts/screenshots/make.sh
set -euo pipefail

ROOT=$(cd "$(dirname "$0")/../.." && pwd)
HERE="$ROOT/scripts/screenshots"
for tool in swiftc python3 node cwebp; do
  command -v "$tool" >/dev/null || { echo "Missing $tool"; exit 1; }
done
VERSION=$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["version"])' "$ROOT/src-tauri/tauri.conf.json")

TMP=$(mktemp -d)
SERVER=""
cleanup() {
  if [ -n "$SERVER" ]; then kill "$SERVER" 2>/dev/null; wait "$SERVER" 2>/dev/null || true; fi
  rm -rf "$TMP"
}
trap cleanup EXIT

# A copy of the app UI that loads the fixed clock and the capture settings first, with the invented data as its demo.
mkdir -p "$TMP/ui" "$TMP/dev" "$TMP/shots" "$TMP/og"
cp "$HERE/clock.js" "$HERE/harness.js" "$TMP/shots/"
cp "$ROOT/ui/logos.js" "$TMP/ui/"
cp "$HERE/demo-data.js" "$TMP/dev/demo.js"
python3 - "$ROOT/ui/index.html" "$TMP/ui/index.html" <<'PY'
import sys
src = open(sys.argv[1]).read()
i = src.index('<script>')
open(sys.argv[2], 'w').write(src[:i] + '<script src="../shots/clock.js"></script>\n<script src="../shots/harness.js"></script>\n' + src[i:])
PY

echo "Building the capture tool"
swiftc -O "$HERE/snap.swift" -o "$TMP/snap"

PORT=$(python3 -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')
python3 -m http.server "$PORT" --bind 127.0.0.1 --directory "$TMP" >/dev/null 2>&1 &
SERVER=$!
for _ in $(seq 50); do
  python3 -c 'import socket, sys; socket.create_connection(("127.0.0.1", int(sys.argv[1])), 1)' "$PORT" 2>/dev/null && break
  sleep 0.1
done
APP="http://127.0.0.1:$PORT/ui/index.html?ver=$VERSION"

# usage: shot <query> <out.png> <width> <height>; always drawn at 2x
shot() { "$TMP/snap" "$APP&$1" "$2" "$3" "$4" 2; }

# Keeps only the image data in a PNG: drops the EXIF and XMP that macOS adds.
strip_png() {
  python3 - "$@" <<'PY'
import struct, sys
keep = {b'IHDR', b'PLTE', b'IDAT', b'IEND', b'tRNS', b'sRGB', b'gAMA', b'cHRM'}
for f in sys.argv[1:]:
    d = open(f, 'rb').read(); out = [d[:8]]; i = 8
    while i < len(d):
        n, t = struct.unpack('>I4s', d[i:i + 8])
        if t in keep: out.append(d[i:i + 12 + n])
        i += 12 + n
    open(f, 'wb').write(b''.join(out))
PY
}

echo "README screenshots"
shot "theme=dark" "$ROOT/docs/screenshot-dark.png" 1120 760
shot "theme=light" "$ROOT/docs/screenshot-light.png" 1120 760
shot "theme=dark&settings=1" "$ROOT/docs/settings.png" 1120 760
strip_png "$ROOT/docs/screenshot-dark.png" "$ROOT/docs/screenshot-light.png" "$ROOT/docs/settings.png"

echo "Website screenshots"
shot "theme=dark" "$TMP/dark.png" 1180 800
shot "theme=light" "$TMP/light.png" 1180 800
shot "theme=dark&settings=1" "$TMP/settings.png" 1180 800
for n in dark light; do cwebp -quiet -q 80 -resize 1600 0 "$TMP/$n.png" -o "$ROOT/website/img/screenshot-$n.webp"; done
cwebp -quiet -q 80 -resize 1600 0 "$TMP/settings.png" -o "$ROOT/website/img/settings.webp"

echo "Social preview"
FIGURES=$(node "$HERE/figures.js" --json)
python3 - "$HERE/og.html" "$TMP/og/og.html" "$FIGURES" <<'PY'
import json, sys
f = json.loads(sys.argv[3]); money = lambda v: f'${v:,.2f}'
t = open(sys.argv[1]).read()
for k, v in {'claude': money(f['agents']['claude']['cost']), 'codex': money(f['agents']['codex']['cost']), 'total': money(f['total'])}.items():
    t = t.replace('{{%s}}' % k, v)
open(sys.argv[2], 'w').write(t)
PY
cp "$ROOT/website/fonts/archivo-var.woff2" "$ROOT/website/img/screenshot-dark.webp" "$TMP/og/"
"$TMP/snap" "$TMP/og/og.html" "$ROOT/website/img/og.png" 1200 630 1
strip_png "$ROOT/website/img/og.png"

echo
node "$HERE/figures.js"
echo "The website quotes these figures (website/index.html: ledger, total, usage history). Update it if they changed."

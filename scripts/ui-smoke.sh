#!/usr/bin/env bash
# Opens the interface with the demo data in headless Chrome and fails if it does not draw
# the dashboard or logs a JavaScript error. CI runs it on Ubuntu, where Chrome is installed.
#
#   scripts/ui-smoke.sh            # uses google-chrome, chromium or $CHROME
set -euo pipefail
cd "$(dirname "$0")/.."

CHROME="${CHROME:-$(command -v google-chrome || command -v chromium || command -v chromium-browser || true)}"
[ -n "$CHROME" ] || { echo "Chrome not found. Set CHROME to its path." >&2; exit 1; }
PORT=8123
python3 -m http.server "$PORT" --bind 127.0.0.1 >/dev/null 2>&1 &
SERVER=$!
TMP=$(mktemp -d)
trap 'kill $SERVER 2>/dev/null; rm -rf "$TMP"' EXIT
for _ in $(seq 50); do curl -fsS "http://127.0.0.1:$PORT/ui/index.html" >/dev/null 2>&1 && break; sleep 0.1; done

status=0
for size in 1120,760 900,620; do
  "$CHROME" --headless=new --no-sandbox --disable-gpu --user-data-dir="$TMP/profile" \
    --window-size="$size" --virtual-time-budget=8000 --enable-logging=stderr --v=0 \
    --dump-dom "http://127.0.0.1:$PORT/ui/index.html" >"$TMP/dom.html" 2>"$TMP/log.txt" || true
  # the page's own script holds the same markup as templates, so look for text only rendering adds
  if ! grep -qE 'id="heroLabel">Spent (in|today)' "$TMP/dom.html"; then
    echo "FAIL $size: the dashboard did not draw" >&2; status=1
  fi
  if grep -E 'CONSOLE.*(Uncaught|Error)' "$TMP/log.txt" >&2; then
    echo "FAIL $size: JavaScript errors above" >&2; status=1
  fi
  [ $status -eq 0 ] && echo "ok $size: dashboard drawn, no JavaScript errors"
done
exit $status

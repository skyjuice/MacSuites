#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
"$ROOT_DIR/scripts/bundle_app.sh"

SRC="$ROOT_DIR/target/bundle/MacSuites.app"
DEST="/Applications/MacSuites.app"

echo "==> Installing to ${DEST}..."
osascript -e 'tell application "MacSuites" to quit' >/dev/null 2>&1 || true
sleep 0.4
rm -rf "$DEST"
ditto "$SRC" "$DEST"
echo "==> Installed ${DEST}!"

#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP_NAME="MacSuites"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT_DIR/Cargo.toml" | head -n 1)"
ARCH="$(uname -m)"
if [[ "$ARCH" == "aarch64" ]]; then ARCH="arm64"; fi

BUNDLE_DIR="$ROOT_DIR/target/bundle/${APP_NAME}.app"
DMG_STAGING="$ROOT_DIR/target/bundle/dmg-staging"
DMG_NAME="${APP_NAME}-v${VERSION}-${ARCH}.dmg"
DMG_PATH="$ROOT_DIR/target/bundle/${DMG_NAME}"
SUMS_PATH="$ROOT_DIR/target/bundle/SHA256SUMS.txt"

"$ROOT_DIR/scripts/bundle_app.sh" "$@"

echo "==> Creating drag-to-Applications DMG (${DMG_NAME})..."
rm -rf "$DMG_STAGING" "$DMG_PATH" "$SUMS_PATH"
mkdir -p "$DMG_STAGING"
ditto "$BUNDLE_DIR" "$DMG_STAGING/${APP_NAME}.app"
ln -s /Applications "$DMG_STAGING/Applications"

hdiutil create \
  -volname "${APP_NAME} v${VERSION}" \
  -srcfolder "$DMG_STAGING" \
  -ov \
  -format UDZO \
  "$DMG_PATH" >/dev/null

rm -rf "$DMG_STAGING"

echo "==> Generating SHA256SUMS.txt..."
(cd "$ROOT_DIR/target/bundle" && shasum -a 256 "$DMG_NAME" > SHA256SUMS.txt)

cat "$SUMS_PATH"
echo "==> Packaged: ${DMG_PATH}"

#!/bin/sh
# VaousX installer (macOS, Intel + Apple Silicon)
#   curl -fsSL https://raw.githubusercontent.com/Vexylua/VaousX/main/install.sh | sh
set -eu

REPO="Vexylua/VaousX"
ZIP="VaousX-macos-universal.zip"
URL="https://github.com/$REPO/releases/latest/download/$ZIP"
APP="VaousX.app"

[ "$(uname -s)" = "Darwin" ] || { echo "VaousX only runs on macOS." >&2; exit 1; }

DEST="/Applications"
[ -w "$DEST" ] || { DEST="$HOME/Applications"; mkdir -p "$DEST"; }

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

echo "Downloading VaousX..."
curl -fL --progress-bar "$URL" -o "$TMP/$ZIP"
ditto -x -k "$TMP/$ZIP" "$TMP"
[ -d "$TMP/$APP" ] || { echo "Download did not contain $APP" >&2; exit 1; }

osascript -e 'quit app "VaousX"' >/dev/null 2>&1 || true
rm -rf "$DEST/$APP"
ditto "$TMP/$APP" "$DEST/$APP"

# The app isn't notarized: clear the download flag and re-sign locally so macOS will open it.
xattr -dr com.apple.quarantine "$DEST/$APP" 2>/dev/null || true
codesign --force --deep --sign - "$DEST/$APP" >/dev/null 2>&1 || true

echo "Installed to $DEST/$APP"
open "$DEST/$APP"

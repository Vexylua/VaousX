#!/bin/sh
# Build the universal (Intel + Apple Silicon) macOS app and publish it as a GitHub release.
# Needs the GitHub CLI: `brew install gh` then `gh auth login`.
# Bump "version" in src-tauri/tauri.conf.json before each new release.
set -eu
cd "$(dirname "$0")/.."

REPO="Vexylua/VaousX"
ZIP="VaousX-macos-universal.zip"
VERSION="$(node -p "require('./src-tauri/tauri.conf.json').version")"

rustup target add aarch64-apple-darwin x86_64-apple-darwin
npm install
npm run tauri build -- --target universal-apple-darwin --bundles app
mkdir -p release
rm -f "release/$ZIP"
ditto -c -k --keepParent "src-tauri/target/universal-apple-darwin/release/bundle/macos/VaousX.app" "release/$ZIP"

gh release create "v$VERSION" "release/$ZIP" --repo "$REPO" --title "VaousX v$VERSION" \
  --notes "Universal macOS build (Intel + Apple Silicon). Install: curl -fsSL https://raw.githubusercontent.com/$REPO/main/install.sh | sh"
echo "Released v$VERSION"

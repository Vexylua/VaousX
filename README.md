# VaousX

A sleek script executor interface for macOS, with a Monaco editor, a Script Hub (ScriptBlox) and customizable themes and accent colors.

## Install

Works on Intel and Apple Silicon Macs. Paste this into Terminal:

```sh
curl -fsSL https://raw.githubusercontent.com/Vexylua/VaousX/main/install.sh | sh
```

It downloads the latest release, installs **VaousX** into `/Applications` (or `~/Applications`) and opens it. Run the same command again to update.

## Development

```sh
npm install
npm run tauri dev
```

## Releasing

1. Bump `version` in `src-tauri/tauri.conf.json`.
2. Run `scripts/release.sh` (needs `gh auth login`). It builds the universal app and creates the GitHub release that the installer downloads.

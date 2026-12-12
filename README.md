# $\color{red}{\textbf{\textit{THIS WILL NOT WORK UNLESS YOU DOWNLOAD OPIUMWARE}}}$

_How to download Opiumware?_ - https://discord.gg/opiumware

# VaousX

![macOS](https://img.shields.io/badge/macOS-Intel%20%2B%20Apple%20Silicon-000000?style=for-the-badge&logo=apple&logoColor=white)
![Opiumware](https://img.shields.io/badge/Requires-Opiumware-red?style=for-the-badge)
![Tauri](https://img.shields.io/badge/Built%20with-Tauri-24C8DB?style=for-the-badge&logo=tauri&logoColor=white)

A minimalist script executor interface for macOS, with a Monaco editor, a built in Script Hub searcher and customizable themes and accent colors.

##  Features

**$\color{#a78bfa}{\textbf{Editor}}$**
- Monaco editor with Luau syntax highlighting
- Multiple tabs: add, rename and close them freely
- Open scripts from disk and save them back with native file dialogs

**$\color{#34d399}{\textbf{Execution}}$**
- One-click **Execute** and **Attach**, plus **Clear** and a **Port** selector
- Automatic port detection: if your chosen port is closed, VaousX scans 8390-8420 and switches to the one that answers
- **Roblox Output** panel on the Execution page that shows what your game prints, warns and errors, read live from Roblox's own log files ($\color{orange}{\textbf{warnings}}$ in yellow, $\color{red}{\textbf{errors}}$ in red, with a Clear button)

**$\color{#60a5fa}{\textbf{Script Hub}}$**
- Browse and search ScriptBlox with infinite scroll
- Run a script straight from its card
- Optional Rscripts support when you add your API key

**$\color{#f472b6}{\textbf{Design}}$**
- Liquid-glass interface in pure black and white, with blur, soft highlights and a sliding glass nav pill
- Themes: Glass, Frost, Dark, Onyx, Nyx, Nord, Mocha and Light
- Accent color presets, including Pearl and Ink, or pick your own
- Smooth animations throughout, with Reduce Motion respected

**$\color{#fbbf24}{\textbf{Config}}$**
- Always-on-top and semi-transparent window toggles
- Animation and editor options
- Your theme, accent and settings are remembered between launches

## ⚠️ Requirements

- macOS (Intel or Apple Silicon)
- $\color{red}{\textbf{Opiumware}}$ installed and running. VaousX is the interface only and sends scripts to Opiumware over a local connection, so it needs to be running and attached before Execute works.

## 📥 Install

Works on Intel and Apple Silicon Macs. Paste this into Terminal:

```sh
curl -fsSL https://raw.githubusercontent.com/Vexylua/VaousX/main/install.sh | sh
```

It downloads the latest release, installs **VaousX** into `/Applications` (or `~/Applications`) and opens it. Run the same command again to update.

## 🛠️ Development

```sh
npm install
npm run tauri dev
```

## 🚀 Releasing

1. Bump `version` in `src-tauri/tauri.conf.json`.
2. Run `scripts/release.sh` (needs `gh auth login`). It builds the universal app and creates the GitHub release that the installer downloads.

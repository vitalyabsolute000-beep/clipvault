# ClipVault

**Clipboard history that stays on this PC.**

A small Windows tray app that remembers everything you copy — text, code, links and images — and lets you find and paste it again with `Ctrl+Shift+V`. No account, no cloud, no telemetry. Your history lives in a local SQLite database.

Status: MVP prototype (v0.2.0). Built to be used daily and judged by whether it earns a permanent place in the tray.

## Screenshots

![ClipVault main window: clipboard history with image, link and text items, stats and settings on the right](docs/screenshots/main-window.png)

*Main window — full history with search, stats and settings. Everything stays
in the local database across shutdowns and reboots; nothing is uploaded
anywhere.*

![ClipVault quick-search panel opened with Ctrl+Shift+V, showing recent items with kind tags and timestamps](docs/screenshots/quick-search.png)

*Quick-search panel (`Ctrl+Shift+V`) — recent items with kind tags (image,
link, text) and timestamps. Arrow keys to navigate, `Enter` to copy, `Esc`
to close. Items copied before a reboot are still here after it.*

![ClipVault settings: history limit, autostart, sort of capture options, theme and interface language](docs/screenshots/settings.png)

*Settings — history limit or unlimited, start with Windows, capture options,
theme and interface language. Data folder can be opened straight from here.*

## What it does

- Watches the clipboard in the background and saves text and images locally
- `Ctrl+Shift+V` opens a quick-search panel in the center of the screen. Arrow keys, `Enter` to copy, `Esc` to close
- Main window with full-text search, pinning, deletion and stats
- Detects kinds for you: text, code, links, JSON, colors (with a live swatch), images
- Pause capture from the main window or the tray menu
- Copying an old item from ClipVault never creates a duplicate entry
- English and Russian interface, Auto/Light/Dark themes
- Settings: start with Windows, start directly to tray, optional image saving, history limit or unlimited (behind a confirmation dialog)
- Checks GitHub releases for updates on start and shows a What's New note after updating. You can also check manually in Settings

## What it does not do (on purpose)

- No cloud sync, no account, no analytics
- No reading of other applications' data — only the standard Windows clipboard
- Images stay as PNG files next to the database; nothing leaves the PC

## Requirements

- Windows 10/11 x64, WebView2 (already present on Windows 11)

## Run from source

Toolchain on the build machine lives on drive D:

```powershell
$env:RUSTUP_HOME = 'D:\Dev\rust\rustup'
$env:CARGO_HOME  = 'D:\Dev\rust\cargo'
$env:Path       += ';D:\Dev\rust\cargo\bin'
```

```powershell
cd clipvault
npm install
npm run tauri dev
```

First Rust build takes a few minutes. MSVC Build Tools are expected (same setup as the D2Mentor project).

To build a standalone `clipvault.exe` (the frontend is embedded, no dev server needed):

```powershell
npm run tauri build -- --no-bundle
```

The exe lands in `src-tauri\target\release\clipvault.exe`. Do not use plain `cargo build` for manual runs: a plain cargo binary starts in dev mode and tries to load the page from the Vite dev server address instead of the embedded frontend.

## Where data lives

- Database and images: `%LOCALAPPDATA%\ClipVault\` (`clipvault.db`, `settings.json`, `images\`)
- Open it from the main window: Data → Open data folder

## Stack

Rust + Tauri 2 on the backend (tray, global shortcut, clipboard watcher, SQLite via rusqlite), vanilla TypeScript + Vite on the frontend. No server anywhere.

## Documents

- [DESIGN.md](DESIGN.md) — interface direction, following the unslop skill
- [PLAN.md](PLAN.md) — roadmap and the decision gate for continuing

## Credits

Interface direction follows the unslop skill by Damir Sokolovsky (@heydamir), CC BY 4.0. Source: `docs/unslop-SKILL.md`.

Not affiliated with Microsoft. Windows is a trademark of the Microsoft group of companies.

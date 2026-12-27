# Plan

## Week 1 prototype (this build)

- Tray app with a settings/history main window and a center quick-search panel on `Ctrl+Shift+V`
- Clipboard watcher for text and images, local SQLite, search, pin, delete, pause
- Kind detection: code, link, JSON, color, image
- EN/RU interface, light/dark from the OS

## Decision gate

Use ClipVault as the only clipboard tool for two weeks. Continue only if it stays in the tray by habit, not by obligation. If it does not earn daily use, stop and take the next idea.

## After the gate

- Paste-through: choosing an item also simulates `Ctrl+V` in the foreground app
- File copies (Explorer file lists) and HTML/rich text formats
- Ignored-apps list seeded with password managers and banking apps
- Snippets with placeholders and text transforms (plain text, trim, case)
- Autostart toggle and installer build; GitHub release with screenshots and a GIF
- Pro tier as a one-time offline license (encrypted vault, folders and tags, image OCR search). No server: sha256-signed license file, sync through the user's own Syncthing/OneDrive folder of the data dir
- Packaging for GitHub: MIT for the core, topics, pinned repo, winget manifest after the first 1,000 downloads

## Risks

- Ditto is free, old and entrenched. The wedge is polish, privacy defaults and kind-aware previews, not feature count.
- The installer is unsigned, so SmartScreen will warn early adopters. Document the two-click path in the README.
- Clipboard formats on Windows are a swamp (HTML, RTF, file lists). MVP is text and images only.

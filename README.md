# MacSuites

**One native macOS Liquid Glass launcher and shared foundation for all MacSuites apps.**

Inspired by [ArtCraft Launcher](https://github.com/storytold/craft-launcher) and `craft-libs`, **MacSuites** brings together **MacMouse**, **MacKeys**, **MacTunes**, **MacSweep**, **MacBar**, and **MacFiles** under one clean Rust workspace:

> **A fresh foundation for the MacSuites apps**  
> We're rebuilding all MacSuites apps on a shared foundation, so they look and feel the same and get better together. It's a big job, and it has taken longer than we hoped. Thank you for your patience while we get there. Right now we're focused on making every app steady and reliable on the new foundation. If something seems off along the way, it's being worked on, and the next update should bring it closer.

<p align="center">
  <img src="docs/screenshots/macsuites-dark-grid.png" alt="MacSuites Launcher Dark Grid View" width="900">
</p>
<p align="center">
  <img src="docs/screenshots/macsuites-light-table.png" alt="MacSuites Launcher Light Table View" width="900">
</p>

## Features

- **One-Click Install & Update** — Monitors GitHub Releases for `MacMouse`, `MacKeys`, `MacTunes`, `MacSweep`, `MacBar`, and `MacFiles`, chooses the right macOS package for your Mac (`arm64-notarized.dmg` → `arm64.dmg` → `universal.dmg` → `.dmg`), verifies `SHA256SUMS.txt`, mounts the `.dmg`, validates `CFBundleIdentifier`, and installs atomically with rollback.
- **Live Bundle Detection** — Auto-detects installed `.app` bundles in `/Applications` and `~/Applications` via `Contents/Info.plist`, plus live running status.
- **Architectural Grid & Table Views** — Switch between a joined Swiss hairline card grid and a clean table view in Dark obsidian or Light editorial alabaster, over native macOS `NSVisualEffectView` Liquid / Frosted Glass.
- **Menu Bar Quick-Launcher** — Lives quietly in the macOS Menu Bar to launch any suite app in one click or check for updates.
- **Safe Uninstall** — Gracefully quits and moves `.app` bundles to the macOS Trash while preserving user settings.

## Workspace Layout

- **`crates/foundation` (`macsuites-foundation`)** — Shared native macOS Liquid Glass foundation designed for every MacSuites app:
  - `window`: `NSVisualEffectView` Liquid / Frosted Glass backdrop, transparent `WKWebView`, standard macOS menu bar, activation helpers
  - `theme`: Unified `AppearanceMode`, `SurfaceStyle`, `GlassTheme`, and `SHARED_GLASS_CSS` design tokens
  - `storage`: Crash-safe atomic JSON settings store (`JsonStore<T>`)
  - `single_instance`: Unix domain socket wake-on-relaunch guard
  - `autostart`: `SMAppService.mainApp` + LaunchAgent plist login-item helper
  - `tray`: Anti-aliased Retina `@2x` monochrome template menu-bar icon renderer
- **`crates/core` (`macsuites-core`)** — Pure catalog, lenient SemVer parser/comparison, GitHub Releases + `SHA256SUMS.txt` parser, smart macOS architecture asset matcher, and announcements model.
- **`crates/native` (`macsuites-native`)** — macOS bundle detector, GitHub Releases client, streaming downloader with progress & cancel, SHA-256 verification, `hdiutil` `.dmg` installer with atomic swap & rollback, and launcher engine.
- **`apps/macsuites`** — Native desktop & Menu Bar Launcher binary.

## Build & Package

```bash
# Run workspace tests
cargo test --workspace

# Run in development mode
cargo run -p macsuites

# Build & bundle target/bundle/MacSuites.app
./scripts/bundle_app.sh

# Build & install to /Applications/MacSuites.app
./scripts/install.sh

# Build release DMG + SHA256SUMS.txt
./scripts/package_dmg.sh
```

## License

MIT

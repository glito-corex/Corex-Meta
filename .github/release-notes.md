Unofficial Meta AI app for Windows, Linux, macOS and Android, built with Rust and Tauri 2. It opens meta.ai in its own window. This project is not affiliated with or endorsed by Meta.

## Downloads

| Platform | File |
|---|---|
| Windows 10/11 (x64) | `.exe` installer |
| Linux (x64) | `.AppImage` or `.deb` |
| macOS (Intel and Apple Silicon) | `.dmg` |
| Android (arm64) | `.apk` |

## Highlights

- Desktop downloads keep the file name suggested by Meta AI (for example `main.js`).
- The "Save As" dialog no longer blocks the app window.
- On Windows, memory usage target is lowered while the window is minimized.
- External links open in your default browser.
- The codebase is Rust only, with no local HTML.

## Good to know

- **Android:** first build. It is a debug-signed APK, saving downloaded files is not supported yet, and you may need to uninstall the previous version before updating.
- **macOS:** the app is not notarized. On first launch, allow it in System Settings > Privacy & Security.
- **Linux:** the Save As dialog requires `xdg-desktop-portal`, included with most desktop environments.
- Linux, macOS and Android builds have not been tested on real devices yet.
- An internet connection and a Meta account may be required.
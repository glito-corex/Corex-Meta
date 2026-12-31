# Meta AI Desktop

A lightweight Windows desktop application that provides access to Meta AI through a native desktop window.

Built with Tauri 2 and Rust, the application uses the system WebView2 runtime instead of bundling a separate browser.

## Features

- Open Meta AI in a dedicated desktop application window.
- Preserve the Meta AI session and cookies.
- Open external links in the system's default browser.
- Handle downloads with the native Windows **Save As** dialog.
- Use the same icon for the application and the NSIS installer.
- Generate a Windows installer for the current user.

## Technologies

- Rust
- Tauri 2
- WebView2
- NSIS

## Requirements

- Windows 10 or later
- WebView2 Runtime
- Rust toolchain

## Build

```bash
cargo install tauri-cli --version "^2" --locked
cargo tauri build
```

The NSIS installer is generated in `src-tauri/target/release/bundle/nsis/`.

## Notes

- An active internet connection is required.
- Meta AI is a third-party service. This application does not operate or provide the Meta AI service.
- Availability and features depend on Meta AI and its website.

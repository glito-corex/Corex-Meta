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
- JavaScript
- HTML
- NSIS

## Requirements

- Windows 10 or later
- WebView2 Runtime
- Node.js and npm
- Rust toolchain

## Development

Install the dependencies:

```bash
npm install
```

Start the application:

```bash
npm run dev
```

## Build

Build the Windows installer:

```bash
npm run build
```

The installer is generated using the NSIS target.

## Project Structure

```text
.
├── ressources/
│   └── meta.ico
├── src-tauri/
│   ├── src/
│   │   └── main.rs
│   ├── tauri.conf.json
│   └── Cargo.toml
├── web/
│   └── index.html
├── package.json
└── package-lock.json
```

## Notes

- An active internet connection is required.
- Meta AI is a third-party service. This application does not operate or provide the Meta AI service.
- Availability and features depend on Meta AI and its website.

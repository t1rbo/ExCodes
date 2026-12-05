# ExCodes Desktop

## Stack
- Tauri 2 desktop shell (Rust).
- Existing ExCodes HTML/CSS/JavaScript interface.
- ExCodes Core native library in portable C11, built with CMake.

Rust provides the desktop shell and platform integration. The application engine remains a separate C11 library.

## Prerequisites
Install Rust (stable), Node.js (LTS), and the native dependencies required by Tauri 2 for your operating system. Install CMake 3.20+ and a C11 compiler for the Core.

## Run in development
From this directory:

```sh
npm install
npm run dev
```

## Build installers
```sh
npm run build
```

Tauri packaging has not yet been verified on Windows, Linux, or macOS. Platform-specific system dependencies may be required.

## Current limitations
- The desktop window loads a snapshot of the existing HTML frontend.
- Native Core is not yet linked into the Tauri application.
- No native code execution commands are exposed.
- The snapshot must be synchronized with root `index.html` until an automated workflow is added.

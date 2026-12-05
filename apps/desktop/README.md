# ExCodes Desktop

## Stack
- Tauri 2 desktop shell (Rust).
- Existing ExCodes HTML/CSS/JavaScript interface, with a desktop-only native diagnostics panel.
- ExCodes Core native library in portable C11, compiled into the Tauri application by the Rust build script.

Rust provides the desktop shell and platform integration. The application engine remains a separate C11 library with a narrow FFI boundary.

## Prerequisites
Install:
- Rust stable toolchain.
- Node.js LTS and npm.
- A native C compiler and the platform dependencies required by Tauri 2.
- On Linux, install the WebKitGTK 4.1, GTK/AppIndicator, OpenSSL, librsvg and X11 development packages required by Tauri.

CMake 3.20+ is used for standalone Core development and tests; the desktop build compiles the C Core directly through the `cc` crate.

## Run in development
From this directory:

```sh
npm install
npm run dev
```

The desktop build script compiles `core/src/core.c`, `core/src/ai.c` and
`core/src/ai_hardware.c` into the application. The UI's **ПК** button opens
the native diagnostics panel and calls two Tauri commands:
- `core_status` — reports the initialized Core name and version.
- `hardware_probe` — reads CPU architecture, RAM and free storage for the
  application's data directory.

GPU VRAM remains explicitly unknown until a GPU adapter is implemented.

## Build installers

```sh
npm run build
```

The desktop CI workflow runs `cargo check` on Windows, Linux and macOS.
A successful check validates compilation, not a complete installer or
successful launch on every target device.

## Current limitations
- Native project-folder open/save and a disk-backed workspace are not yet connected; the existing editor's project data remains browser-style local state.
- GPU/VRAM discovery, local AI runtime management and model inference are not implemented.
- Native language execution, process supervision, cancellation and sandboxing are not implemented.
- The desktop frontend is currently a snapshot of the ExCodes UI. Keep root `index.html` and the original logo unchanged; synchronize the snapshot deliberately when the browser UI changes.
- Beta builds may contain bugs. Back up important projects before testing.

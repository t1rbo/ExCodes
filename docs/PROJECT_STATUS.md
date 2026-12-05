# ExCodes Desktop — Project Status

Last updated: 2026-12-05

## Goal

Evolve ExCodes from a single-file browser IDE into a cross-platform desktop development environment for Windows, Linux, and macOS.

## Decisions

- Preserve the existing `index.html` application as the initial UI source.
- Do not replace, redraw, stylize, or delete the original ExCodes logo. Its exact source location must be identified during the frontend audit.
- Native Core is written in portable C11 and built with CMake.
- Tauri 2 is the planned desktop shell; Rust is used for shell/platform integration, not as a replacement for the C Core.
- Keep language runtimes modular and load or start them only when requested.
- Never claim a language is executable until its toolchain detection, invocation, cancellation, diagnostics, and tests work.
- Never execute user code through shell-string interpolation. Use validated executable paths and argument arrays.
- A child process is not a security sandbox. Strong isolation requires platform-specific sandboxing.

## Repository baseline

The `main` branch contains `index.html`, `README.md`, and `LICENSE`. The current HTML app is preserved unchanged by this foundation branch.

## Implemented on this branch

- Root CMake project targeting C11.
- Static `excodes_core` library.
- Minimal allocation-free Core lifecycle API.
- Initial lifecycle test.
- Desktop shell boundary and project status documentation.

## Not implemented yet

- Tauri application scaffold.
- Frontend-to-native IPC.
- Runtime discovery and language adapters.
- Process supervisor, cancellation, timeouts, and resource limits.
- Plugin system and lazy module lifecycle.
- Installers and platform-specific packaging.
- Automated CI builds and cross-platform tests.

## Next milestones

1. Build and run the Core lifecycle test on the available development platform.
2. Audit the existing HTML UI and locate the original logo asset.
3. Generate the Tauri 2 desktop shell in `apps/desktop`.
4. Load the existing UI unchanged in the desktop window.
5. Define a versioned IPC protocol before exposing native operations.
6. Implement runtime discovery, then one language adapter end-to-end.
7. Add process supervision, cancellation, diagnostics, and platform-specific security controls.

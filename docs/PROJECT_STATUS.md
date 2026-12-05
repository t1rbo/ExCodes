# ExCodes Desktop — Project Status

Last updated: 2026-12-05

## Goal
Evolve ExCodes from a single-file browser IDE into a cross-platform desktop development environment for Windows, Linux, and macOS.

## Decisions
- Preserve root `index.html` as the browser edition.
- Desktop initially loads a snapshot at `apps/desktop/ui/index.html`.
- Never replace, redraw, stylize, or delete the original ExCodes logo.
- Native Core is portable C11 and built with CMake.
- Tauri 2 / Rust provides the desktop shell and platform integration.
- Keep language runtimes modular and load them only when requested.
- Never claim a language is executable until detection, invocation, cancellation, diagnostics, and tests work.
- Never execute user code through shell-string interpolation. Use validated executable paths and argument arrays.
- A child process is not a security sandbox; strong isolation requires platform-specific sandboxing.

## Implemented on branch `desktop/foundation`
- Root CMake project targeting C11.
- Static `excodes_core` library and minimal lifecycle API.
- Initial Core lifecycle test source.
- Tauri 2 application scaffold and minimal capability configuration.
- Desktop frontend snapshot copied from the root HTML file.
- Desktop setup documentation.

## Not implemented or verified yet
- Native build and CTest execution.
- Tauri dependency installation and desktop launch.
- C Core linkage into Tauri.
- Frontend-to-native IPC.
- Runtime discovery and language adapters.
- Process supervision, cancellation, timeouts, and resource limits.
- Plugin system and lazy module lifecycle.
- Installers and platform-specific packaging.
- Automated CI and cross-platform tests.

## Next milestones
1. Build the Core and run its lifecycle test.
2. Launch Tauri and verify the existing UI.
3. Add repeatable frontend synchronization.
4. Define versioned IPC before exposing native operations.
5. Link C Core through a narrow FFI boundary.
6. Implement runtime discovery and one language adapter end-to-end.
7. Add process supervision, diagnostics, and platform-specific security controls.

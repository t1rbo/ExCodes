# ExCodes Desktop — Project Status

Last updated: 2026-12-05

## Goal
Evolve ExCodes from a single-file browser IDE into a cross-platform desktop development environment for Windows, Linux, and macOS.

## Decisions
- Preserve root index.html as the browser edition.
- Desktop initially loads a snapshot at apps/desktop/ui/index.html.
- Never replace, redraw, stylize, or delete the original ExCodes logo.
- Native Core is portable C11 and built with CMake.
- Tauri 2 / Rust provides the desktop shell and platform integration.
- Keep language runtimes modular and load them only when requested.
- Never claim a language is executable until detection, invocation, cancellation, diagnostics, and tests work.
- Never execute user code through shell-string interpolation. Use validated executable paths and argument arrays.
- A child process is not a security sandbox; strong isolation requires platform-specific sandboxing.

## Implemented on branch feature/ai-hub-foundation
- Root CMake project targeting C11.
- Static excodes_core library and minimal lifecycle API.
- AI model compatibility assessment with explicit unknown-GPU state.
- Read-only CPU architecture, RAM and free-disk discovery code for Windows, macOS and Linux/POSIX.
- Tests for Core lifecycle, AI compatibility and hardware probing.
- Tauri 2 application scaffold with a build script that compiles the C11 Core into the desktop binary.
- Rust FFI and Tauri commands for Core status and read-only hardware probing.
- Desktop UI panel that requests native Core status and hardware information.
- Desktop-specific CSS/JS bridge; original root index.html and logo remain untouched.
- Desktop CI workflow added to run cargo check on Windows, Linux and macOS; results are pending.
- Beta version metadata, bug report template, QA policy and CI workflow.

## Not implemented or verified yet
- GPU/VRAM discovery adapters.
- Local runtime detection, model catalog, model downloads and inference.
- Full language execution and process supervision, cancellation, timeouts and resource limits.
- Installer and desktop startup validation on all target platforms.
- C Core CI build and CTest passed on Windows, macOS and Linux on 2026-12-05. This does not verify Tauri desktop packaging, native app startup or hardware behavior on every device.

## Next milestones
1. Verify Tauri + C Core cargo check on Windows, Linux and macOS.
2. Build and launch the desktop app on Windows; verify the native diagnostics panel.
3. Add a native project open/save workflow and a real workspace filesystem model.
4. Simplify the editor layout around Explorer, editor, terminal and diagnostics.
5. Implement safe process supervision and one real language adapter end-to-end.
6. Add GPU/VRAM discovery and local AI runtime detection.

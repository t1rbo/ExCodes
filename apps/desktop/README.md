# ExCodes Desktop

## Stack
- Tauri 2 provides the desktop shell and native folder picker.
- The Rust library in `excodes-core` handles workspace files, interpreter discovery and process execution.
- Existing ExCodes HTML/CSS/JavaScript interface.
- ExCodes Core: C++20 lifecycle/API plus C11 system and language modules.
- A narrow Rust FFI boundary connects desktop diagnostics and the language registry to the existing C++ and C components.

The installer workflow packages ExCodes for Windows, Linux and macOS.

## Prerequisites
Install:
- Rust stable toolchain.
- Node.js 22+ and npm.
- Visual Studio Build Tools with the C++ workload, or LLVM/Clang or MinGW-w64.
- Python 3 for running Python files (the Python Launcher `py -3` is preferred; `python` is the fallback).

C and C++ execution requires an available compiler in `PATH`. The app does not silently download or install language runtimes.

## Run in development
From this directory:

```powershell
npm install
npm run dev
```

## Test the Rust core

With Rust and Python 3 installed, run from this directory.

```sh
cargo test --manifest-path excodes-core/Cargo.toml
```

## Build the Windows installer

```powershell
npm run build -- --bundles nsis
```

The installer is produced by Tauri in the `src-tauri/target/release/bundle/nsis` directory.

## Current native features
- `core_status`: reports native Core name and version.
- `hardware_probe`: reads CPU architecture, RAM and free storage for the application's data directory.
- `language_catalog`: returns the built-in language metadata registry.
- `run_native`: writes the active source file into a unique temporary directory and launches it as a separate child process.

Native execution currently supports:
- Python: `.py`
- C: `.c`
- C++: `.cpp`, `.cc`, `.cxx`

JavaScript still runs in the existing Web Worker; HTML uses the built-in preview. Other languages currently receive static analysis only.

## Process limits in this alpha
- Source file limit: 1 MiB.
- Compile timeout: 30 seconds.
- Program timeout: 12 seconds.
- Captured output: up to 256 KiB combined across stdout and stderr.
- Standard input is closed; the process starts in a temporary working directory.
- On Windows, timeout cleanup attempts to terminate the process tree.

These are guardrails, **not a security sandbox**. Child programs run with the current Windows user's permissions and may access files, devices and network resources allowed to that account. Do not run untrusted code. OS-level memory limits, restricted filesystem/network access, interactive terminal input, cancellation UI and project-folder execution are future work.

## Current limitations
- In the desktop editor, open a project folder to work with files on disk.
- Python and compiler runtimes must be installed separately by the user.
- GPU/VRAM discovery, local AI runtime management and model inference are not implemented.
- The frontend is a snapshot of the browser ExCodes UI. Keep the root browser edition and original ExCodes logo unchanged; synchronize the desktop snapshot deliberately.
- Alpha builds are experimental. Back up important projects before testing.

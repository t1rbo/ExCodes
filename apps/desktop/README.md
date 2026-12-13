# ExCodes Desktop

## Stack
- Tauri 2 provides the desktop shell and native folder picker.
- The Rust library in `excodes-core` handles workspace files, interpreter discovery and process execution.
- Existing ExCodes HTML/CSS/JavaScript interface.
- ExCodes Core: C++20 lifecycle/API plus C11 system and language modules.
- A narrow Rust FFI boundary connects desktop diagnostics and the language registry to the existing C++ and C components.

The desktop beta ships as a Windows x64 installer (`.exe`), a Linux x64 AppImage, and a macOS Universal disk image (`.dmg`). The [Releases page](https://github.com/t1rbo/ExCodes/releases) lists the published downloads.

## First run

Open the editor with a local Vault phrase or a GitHub token. Use the Explorer's **Open Folder** button to work with a folder on disk, or create a file in the built-in workspace. Choose the file's language when creating it, and use **Settings → Lightweight mode** to reduce editor effects on older PCs.

Ollama is optional. Select an installed model for local chat. The agent's **Web Search** button uses an Ollama API key and sends the typed question to Ollama's search API. Search results are passed to the selected Ollama model. AI Hub also has a separate cloud panel for OpenAI, Anthropic Claude, and Google Gemini. Cloud queries require the corresponding provider's key.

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

## Process limits in this beta
- Source file limit: 1 MiB.
- Compile timeout: 30 seconds.
- Program timeout: 12 seconds.
- Captured output: up to 256 KiB combined across stdout and stderr.
- Standard input is closed; the process starts in a temporary working directory.
- On Windows, timeout cleanup attempts to terminate the process tree.

These are guardrails, **not a security sandbox**. Child programs run with the current Windows user's permissions and may access files, devices and network resources allowed to that account. Do not run untrusted code. OS-level memory limits, restricted filesystem/network access, interactive terminal input, cancellation UI and project-folder execution are future work.

## Desktop editor in 1.0.0-beta.3

- Open a folder to index paths. Text loads when opening a file, restoring tabs or performing a project operation such as search. The console lists files above 5 MiB that were skipped.
- Use Ctrl+Space or type two characters to suggest language keywords and names from nearby code. Accept with Tab or Enter, dismiss with Escape.
- The file bar shows the path, save state and History. Opening a folder with a pending recovery copy displays the disk version read-only until you choose whether to restore the draft or keep the disk version.
- Disk file edits create local, unencrypted recovery copies and periodic versions. The limit is 256,000 UTF-16 code units per file, ten versions per file and a shared storage budget. Some common credential filenames are excluded. Disable and clear local copies in settings before editing confidential material. Virtual project history is in memory. Keep separate backups.
- Ctrl+Backquote opens the command panel. Each command starts a fresh cmd.exe or /bin/sh in the selected folder after a native confirmation. Commands have your user permissions, including access outside the project. Only run commands you trust. Output appears on completion, capped at 64 KiB. The shell times out after 120 seconds and child processes may remain running. Interactive input and persistent shell state are unavailable. Reopen the folder to refresh external edits before editing affected files.

### Editor regression checks

With Playwright and Chromium installed, run `node tests/workspace-loading.cjs` and `node tests/editor-tools.cjs` in this directory. Optionally set `CHROME_PATH` to a Chromium executable. These tests use simulated Tauri commands. Run `cargo test --manifest-path src-tauri/Cargo.toml` for the Rust command runner.

## Current limitations
- In the desktop editor, open a project folder to work with files on disk.
- Python and compiler runtimes must be installed separately by the user.
- Hardware detection depends on the OS and available drivers. The local agent uses a separately installed Ollama service.
- The frontend is a snapshot of the browser ExCodes UI. Keep the root browser edition and original ExCodes logo unchanged; synchronize the desktop snapshot deliberately.
- Beta builds are experimental. Back up important projects before testing.

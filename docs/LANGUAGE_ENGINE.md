# ExCodes Language Engine

## First milestone: language metadata and file detection

The first implementation adds a small, allocation-free C11 registry for nine languages:

- Python
- C and C++
- JavaScript and TypeScript
- Java and C#
- Go and Rust

The registry exposes stable language IDs, display names, language identifiers, primary extensions, and case-insensitive file-path detection. It handles both slash styles in paths and returns `UNKNOWN` for unsupported or ambiguous filenames.

## What this milestone does not do

This is deliberately a foundation, not a claim of full language intelligence. It does not yet parse source code, provide diagnostics, autocomplete, call compilers/interpreters, install runtimes, or provide LSP integration. A filename extension is only a detection hint; it is not proof that a file contains valid source code.

## Planned architecture

1. **Registry and detection (this milestone):** stable language IDs and file metadata in portable C11.
2. **Document model:** versioned text snapshots and incremental change ranges.
3. **Diagnostics contract:** structured severity, code, message, and source ranges.
4. **Language services:** LSP adapters or native analyzers per language.
5. **Runtime adapters:** explicit executable discovery, argv-based invocation, working-directory control, cancellation, timeouts, and captured output.
6. **Editor integration:** diagnostics, completion, hover, go-to-definition, and run/debug actions.

## Safety and performance rules

- Never construct shell command strings from source paths or user input. Use executable paths and argument arrays.
- A child process is not a security sandbox. Resource limits and OS-level isolation must be treated separately.
- Keep registry queries allocation-free and deterministic.
- Use incremental analysis and bounded caches when language services are added.
- Do not report a language as executable until runtime detection, invocation, cancellation, diagnostics, and tests exist.

## Build and test

The registry is built into `excodes_core`. Run the normal CMake/CTest workflow:

```sh
cmake -S . -B build -DEXCODES_BUILD_TESTS=ON
cmake --build build --config Release
ctest --test-dir build -C Release --output-on-failure
```

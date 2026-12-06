# ExCodes Security Notes

This document describes the security properties that are currently implemented in the desktop alpha and the work that remains. It is not a security certification or a claim that ExCodes is safe for untrusted code.

## Current architecture

- The desktop shell uses Tauri 2 and Rust.
- The native core is mixed-language: `core/src/core.cpp` is compiled as C++20; `ai.c`, `ai_hardware.c`, and `language.c` are compiled as C11 and exposed to Rust through a C ABI.
- The desktop capability file currently grants `core:default`.
- The Tauri configuration currently has `security.csp: null`. A restrictive Content Security Policy has not yet been configured.
- The native process runner starts compilers and interpreters as child processes using the current user's permissions. It does not currently provide OS-level sandboxing, filesystem isolation, network isolation, CPU/memory quotas, or a complete process-tree containment mechanism.
- The native runner has source-size, output-size, and execution/compilation time limits. These limits are resource safeguards, not a security boundary.
- The native workspace validates relative paths, rejects parent traversal and absolute paths, checks canonical paths against the selected workspace root, skips symlinks while listing, and limits text file reads/writes to 5 MiB. This does not yet eliminate time-of-check/time-of-use races.
- The Vault implementation must be audited separately before claiming that all workspace files or application data are encrypted.

## User-facing execution warning

Before the desktop app launches a native program, it displays a warning that the program runs with the current user's permissions and is not isolated from system files or network resources. Only run code that you trust.

## Privacy principles

- Hardware diagnostics should remain local by default.
- Local model prompts and project source should not be sent to a remote service unless the user explicitly configures and chooses that service.
- Any future telemetry must be opt-in, documented, and avoid source code, secrets, and personal file contents.
- Network destinations and the data sent to them must be documented before release.

These are design requirements; each integration still needs a code-level audit and tests before the requirements can be advertised as guarantees.

## Release blockers / next security work

1. Configure and test a restrictive Tauri Content Security Policy. Inventory inline scripts/styles, fonts, Hugging Face catalog requests, GitHub API calls, and local Ollama endpoints first.
2. Design OS-level process isolation for Windows, macOS, and Linux. Do not label the runner a sandbox until isolation is enforced and tested on each OS.
3. Add process-tree termination and resource limits; current timeouts alone are insufficient.
4. Audit Vault key derivation, encryption boundaries, key storage, backups, and recovery.
5. Review every network request and make remote data sharing explicit.
6. Add tests for workspace path traversal, symlink handling, oversized files, save behavior, and failure cases.
7. Run platform-specific security and packaging checks before publishing installers.

## Claims we can make today

We can describe ExCodes as a Tauri/Rust desktop application with a mixed C11/C++20 native core, native workspace path validation, and bounded process output/time handling.

We must not yet claim:
- secure sandboxing of arbitrary code;
- complete encryption of all workspace files;
- zero network transmission in every feature;
- complete protection against data leakage;
- a security-audited or certified application.

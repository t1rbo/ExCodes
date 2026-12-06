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


## Source audit: desktop UI data and network flows (2026-12-06)

### Local persistence observed

The desktop UI currently stores a JSON state object under `excodes.unified.v3` in `localStorage`. The saved object includes configuration, profile metadata, the in-memory VFS, open tabs, views, project records, recent chat messages, and activity history.

The Vault uses Web Crypto PBKDF2-SHA-256 (310,000 iterations) to derive an AES-GCM key and AES-GCM to encrypt objects. The inspected save path does not encrypt the complete `localStorage` state object. Therefore source files in the VFS, chat history, profile metadata, and activity records may remain in plaintext in the local application storage. Do not describe all workspace data as encrypted. The separate encrypted-project flow needs a deeper audit of every create, save, export, and restore path.

### Outbound network destinations observed

- `https://huggingface.co/api/models`: retrieves public model catalogue metadata.
- `https://api.github.com/user`: validates a user-supplied GitHub personal access token and retrieves public profile fields.
- Configurable Ollama base URL (default `http://127.0.0.1:11434`): `/api/tags`, `/api/chat`, `/api/generate`, and `/api/pull`. Chat requests include the configured model and conversation messages; the IDE builds context from project files when context is enabled. If a user configures a non-local Ollama endpoint, prompts and included project context can leave the device.
- Font files are loaded from `cdn.jsdelivr.net` using CSS @font-face declarations.
- GitHub and Hugging Face links also open external websites when clicked.

No general-purpose analytics or telemetry call was found in the inspected desktop UI source. This is a scoped source inspection, not proof that no other bundled component or runtime dependency makes network requests.

### Immediate privacy requirements

1. Keep Ollama on loopback by default and clearly warn/require explicit confirmation before sending prompts or project context to a non-loopback endpoint.
2. Make context sharing visible before the first request and offer a way to disable project-file context.
3. Encrypt sensitive local state at rest or stop persisting sensitive fields in plaintext. Never persist the Vault passphrase or derived key.
4. Separate the encrypted Vault payload from ordinary preferences and non-sensitive UI state.
5. Provide an accurate network/privacy notice listing each destination, purpose, and data category.
6. Bundle fonts locally for an offline desktop release, or document the CDN request and provide a clear offline fallback.

### CSP readiness

A strict CSP cannot safely be switched on by setting a generic policy alone: the current UI contains a large inline style block and inline script, while also loading remote fonts and making configurable Ollama, GitHub, and Hugging Face requests. A release-grade policy needs a deliberate migration to nonce/hash-authorized scripts and styles (or external local assets), a narrow `connect-src`, and platform testing in Tauri on Windows, macOS, and Linux. Do not use a blanket permissive policy and call it hardened.


### Implemented after this audit

- Remote Ollama endpoints now require an explicit per-origin confirmation before the app connects for model discovery, sends chat messages/context, downloads a model, or runs a benchmark. The confirmation explains that prompts and enabled project context are sent to that server. Approval is not persisted across app restarts.
- This is a user-consent guard, not a network sandbox. It does not prevent malicious DNS/IP routing, compromised local services, or data sharing by a server the user approves.

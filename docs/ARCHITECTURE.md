# ExCodes architecture

## Product targets
- Windows, Linux and macOS.
- Preserve the existing ExCodes web IDE and visual identity.
- Desktop shell: Tauri 2 (Rust host, WebView UI).
- Native engine: portable C11 core.
- Language engines: separately packaged modules, loaded only when requested.
- Heavy runtimes: optional downloadable language packs / bridge services.

## Runtime layers
1. UI — existing ExCodes HTML/CSS/JS interface.
2. Desktop host — filesystem, process boundaries, update orchestration and OS integration.
3. ExCodes Core (C11) — module registry, ABI validation, lifecycle and runtime coordination.
4. Language modules — independently versioned adapters and runtimes.
5. Bridge — constrained IPC between UI, host and native language workers.

## Resource policy
- Do not start every language runtime at application launch.
- Load a language module on first use.
- Unload idle modules only when no job is executing.
- Keep runtime downloads optional and show disk/RAM requirements.
- Cache verified runtime packages.

## Module ABI
A native module exports `excodes_module_query()` returning `excodes_module_info` and may export `excodes_module_shutdown()` for orderly teardown. ABI must match `EXCODES_CORE_ABI`. Modules are loaded from an explicit path, never by executing arbitrary discovered files.

## Security boundaries
- Bridge uses a language allow-list and fixed executable mappings.
- Never pass user source through a shell command string.
- Use argument arrays, isolated temporary directories, timeouts and output limits.
- Verify checksums and signatures before installing downloaded packs.
- Never ship private signing keys in the repository or installer.

## Implementation status
`native/core` is the first C11 module lifecycle foundation. It is not yet a complete compiler/runtime collection. Desktop host, bridge protocol, language packs, installers and signed updater remain integration milestones.

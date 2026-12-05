# ExCodes AI Hub

## Goal

ExCodes AI Hub helps users choose and manage local language models for coding.
The initial design is local-first: prompts and source code stay on the user's
machine unless the user explicitly chooses a remote provider.

## Planned workflow

1. Hardware discovery — collect CPU architecture, memory, GPU/VRAM and free
   disk information using platform-specific, read-only adapters.
2. Compatibility assessment — compare the detected profile with versioned
   model metadata, including quantization, context size, runtime and memory
   requirements.
3. Recommendations — explain why a model is recommended, limited or
   incompatible. Estimates must be labeled as estimates, not guarantees.
4. Runtime management — detect supported local runtimes, show their versions
   and let the user explicitly install or configure one.
5. Model management — show model source, license, quantization, download
   size and integrity information; require consent before downloads.
6. Editor integration — expose an explicit local AI provider to coding
   features, with controls to stop generation and choose what context is sent.

## Initial implementation

The C Core exposes a deterministic compatibility-assessment API in the
excodes/ai.h public header. A separate read-only probe gathers CPU architecture,
physical and available RAM, and free space at a caller-selected storage path.

- Windows: GlobalMemoryStatusEx, GetNativeSystemInfo and GetDiskFreeSpaceExA.
- macOS: sysctlbyname, Mach VM statistics and statvfs.
- Linux/POSIX: sysconf and statvfs.

GPU VRAM is explicitly marked unknown until a platform GPU adapter exists.
When a model declares a VRAM requirement but VRAM has not been measured, the
assessment returns LIMITED with GPU_MEMORY_UNKNOWN; unknown is not treated as
zero or as measured incompatibility.

The discovery and assessment layers are separate so each can be tested
independently. The probe performs no network access, downloading, process
execution or inference.

## Compatibility rules

- Architecture mismatch is incompatible.
- Available RAM below the model's minimum is incompatible.
- Measured VRAM below a declared minimum is incompatible.
- Free disk below the required installation/runtime space is incompatible.
- Unknown VRAM where the model needs GPU memory is limited pending detection.
- Meeting minimum requirements but missing recommended resources is limited.
- Meeting declared recommended requirements is recommended.

Model metadata must be tied to the exact model revision and quantization. A
catalog entry must not imply that every quantization of a model has the same
resource requirements.

## Security and privacy requirements

- Never execute a shell command by interpolating user-controlled strings.
- Launch runtimes with validated executable paths and argument arrays.
- Treat a child process as a process to supervise, not as a security sandbox.
- Do not upload source code, prompts, telemetry or hardware inventory by
  default.
- Show the user which files or editor context will be sent to a model.
- Require explicit confirmation for model downloads and remote providers.
- Verify downloaded artifacts against trusted checksums where available.
- Keep model licenses and attribution visible.

## Milestones

- [x] Define a portable hardware profile and compatibility assessment API.
- [x] Add deterministic unit tests for core compatibility decisions.
- [x] Implement read-only CPU architecture, RAM and disk discovery code paths.
- [x] Add a hardware-probe test.
- [x] Pass the C Core CI build/test matrix on Windows, Linux and macOS (2026-12-05).
- [ ] Add GPU/VRAM adapters.
- [ ] Define a versioned model metadata/catalog format.
- [ ] Add local runtime detection and a provider interface.
- [ ] Implement consent-based model download and integrity verification.
- [x] Expose the Core hardware probe to the Tauri desktop UI (initial diagnostics panel).
- [ ] Verify Tauri + C Core build across Windows, Linux and macOS.
- [ ] Add GPU/VRAM adapters and local AI runtime detection.

## Non-goals for this milestone

The compatibility API does not benchmark tokens per second, guarantee that a
model will fit in memory, install drivers, modify system settings, or run a
model. Those require separate, explicit and testable features.

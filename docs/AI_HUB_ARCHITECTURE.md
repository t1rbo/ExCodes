# ExCodes AI Hub

## Goal

ExCodes AI Hub helps users choose and manage local language models for coding.
The initial design is local-first: after a model and its runtime are installed,
prompts and source code stay on the user's machine unless the user explicitly
chooses a remote provider.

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
excodes/ai.h public header. It accepts a hardware profile and model
requirements and returns a compatibility level plus a reason. It performs no
hardware probing, network access, downloading, process execution or inference.

The API deliberately separates detection from assessment. This makes the
decision logic testable and allows Windows, Linux and macOS discovery adapters
to be implemented independently.

## Compatibility rules

- Architecture mismatch is incompatible.
- Available RAM below the model's minimum is incompatible.
- Available VRAM below a declared minimum is incompatible.
- Free disk below the required installation/runtime space is incompatible.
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
- [ ] Build and run the C tests on Windows, Linux and macOS.
- [ ] Implement read-only hardware discovery adapters per OS.
- [ ] Define a versioned model metadata/catalog format.
- [ ] Add local runtime detection and a provider interface.
- [ ] Implement consent-based model download and integrity verification.
- [ ] Connect the AI Hub to the desktop UI and editor.

## Non-goals for the first milestone

The compatibility API does not benchmark tokens per second, guarantee that a
model will fit in memory, install drivers, modify system settings, or run a
model. Those require separate, explicit and testable features.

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
- [x] Add initial NVIDIA VRAM discovery through nvidia-smi and AMD Linux VRAM discovery through DRM sysfs.
- [ ] Add Windows AMD/Intel GPU adapters and richer Apple Silicon unified-memory estimates.
- [x] Add a first embedded coding-model candidate catalog with explicit approximate Q4 memory estimates.
- [x] Detect local Ollama models and read their actual installed size, parameter count and quantization from /api/tags.
- [x] Add consent-based Ollama model downloads with streamed progress and cancellation.
- [x] Expose hardware diagnostics and model recommendations in Desktop AI Hub and a limited browser AI Hub.
- [x] Measure a bounded sequential memory-copy workload and label it as a throughput indicator, not a DIMM specification.
- [ ] Add runtime-side generation benchmarks and measured tokens/second for each installed model.
- [ ] Add additional local providers (LM Studio, llama.cpp server and generic OpenAI-compatible endpoints).
- [ ] Verify model artifact integrity and license metadata before managed downloads.
- [ ] Verify Tauri + C Core and embedded JavaScript checks across Windows, Linux and macOS.

## AI Hub implementation notes (2026-12-06)

The first AI Hub interface is available in both desktop and browser IDEs.
Desktop diagnostics combine the C Core read-only RAM/disk/architecture probe with a Rust diagnostics module that reports CPU model, logical cores, a bounded sequential memory-copy throughput measurement, and best-effort GPU discovery:

- NVIDIA: `nvidia-smi` reports the GPU with the largest currently free VRAM.
- AMD on Linux: DRM sysfs reports the detected card with the largest free VRAM when the driver exposes those files.
- Apple platforms: the GPU name may be shown, but Apple unified memory is not mislabeled as discrete VRAM.
- Unsupported or unavailable GPU data remains unknown, never silently treated as zero.

The memory throughput number is a repeatable copy-workload indicator, not a hardware specification and not a direct tokens/second prediction. The browser build only uses browser-exposed coarse device memory and logical-core count; it cannot reliably inspect free RAM, VRAM, CPU model or memory bandwidth.

The initial coding-model candidates are Qwen 3.5 small-to-large tags and Qwen 3 Coder 30B. Memory figures are heuristic estimates for Q4-like weights plus runtime/context headroom, not official model requirements. Once a model is installed, AI Hub reads its exact local artifact size, parameter size and quantization from Ollama's local model listing. Model download is initiated only after confirmation and uses Ollama's local pull API with progress reporting and cancellation.

The current provider path is Ollama-compatible local API. The existing editor agent can select an installed model; broader LM Studio/llama.cpp provider support and per-model generation benchmarking remain follow-up milestones.

## Non-goals for this milestone

The compatibility API does not benchmark tokens per second, guarantee that a
model will fit in memory, install drivers, modify system settings, or run a
model. Those require separate, explicit and testable features.

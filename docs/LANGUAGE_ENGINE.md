# ExCodes Language Engine

## Language registry and on-demand Tool Manager

The portable C11 registry recognizes nine language toolchains: Python, C, C++, JavaScript, TypeScript, Java, C#, Go, and Rust. The Tauri desktop Tool Manager probes the host PATH, displays detected versions, and can request installation through the operating system package manager after the user explicitly clicks Install.

Package sources are platform-native:
- Windows: WinGet package IDs.
- macOS: Homebrew formulae.
- Linux: APT packages, with a graphical privilege prompt through pkexec.

The manager never downloads or executes a shell script assembled from project text. Package installation is an explicit user action. Availability of a package depends on the configured OS package repositories; a failed package install is reported rather than silently treated as success.

## Runtime adapters

Desktop execution currently has adapters for:
- Python
- C and C++
- JavaScript and TypeScript (Node.js and tsc)
- Java
- C#
- Go
- Rust

Each adapter uses executable arguments rather than shell command strings, writes source into a unique temporary directory, applies a time limit, captures stdout/stderr separately, and caps captured output. C# uses the .NET SDK project runner; Java expects a public or package-private `Main` class. Multi-file projects and dependency resolution are still a later milestone.

## Web runtime

The browser IDE has a separate browser-safe runtime manager:
- JavaScript runs in a Web Worker.
- TypeScript loads the compiler on demand and transpiles to browser JavaScript.
- Python loads Pyodide/WebAssembly on demand.
- C, C++, Java, C#, Go, and Rust are marked as Desktop/WASM-required; the browser cannot execute arbitrary host binaries.

The web build does not access local system compilers or install system packages. Browser runtimes are fetched from pinned CDN versions when the user requests them.

## Safety and limitations

A child process is not a security sandbox. The timeout and output limits protect the application from some accidental runaway programs but do not isolate untrusted code from the user's account. Do not execute code from unknown sources. OS package managers may require elevation and may install dependencies outside the ExCodes application directory.

## Future milestones

1. Per-language multi-file project support and dependency manifests.
2. Runtime checksum/signature verification and managed per-user toolchain downloads where official distribution metadata supports it.
3. Language Server Protocol integrations, diagnostics, completion, and debugging.
4. Dedicated WebAssembly toolchains for additional languages where licensing and browser support permit.

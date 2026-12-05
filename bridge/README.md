# ExCodes Bridge

ExCodes Bridge is the local companion service for the ExCodes IDE. The first milestone establishes a small, cross-platform C service and a loopback-only HTTP API. Language runtimes will be added as separately managed packs in later milestones.

## Supported platforms

- Windows 10/11
- Linux
- macOS

## Build

Requires CMake 3.20+ and a C11 compiler.

```sh
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release
cmake --build build --config Release
```

The executable is produced in the build directory (or its Release subdirectory on multi-configuration generators).

## Run

```sh
./excodes-bridge
```

The default API address is `http://127.0.0.1:47831`. An alternate port may be supplied as the first argument.

## API in milestone 0.1

- `GET /health` — service status and version.
- `GET /v1/runtimes` — runtime inventory placeholder.
- `POST /v1/run` — reserved for execution requests; returns HTTP 501 until the sandboxed runner is implemented.

## Security notes

- The service binds only to IPv4 loopback (`127.0.0.1`), never to a public interface.
- This milestone does not execute code or launch shell commands.
- The API is intentionally minimal. Before adding execution, requests must have strict size limits, validated runtime IDs, argument-vector process launching (no shell interpolation), execution time and memory limits, controlled working directories, and a clear network-access policy.
- Browser integration will require an explicit origin allowlist and request-origin validation. Do not broaden CORS to `*`.

## Architecture direction

The Bridge process will remain small. Runtime packs are installed on disk and started only when requested. Idle workers/processes can be stopped to release resources. Packs are managed through one Bridge UI/API rather than separate user-facing applications.

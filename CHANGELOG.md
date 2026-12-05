# Changelog

Notable changes to ExCodes are documented here.

## [1.0.0-beta.1] — Beta Test 1.0

This is a pre-release for testing, not a stable release.

- Added the initial C11 Core foundation.
- Added the first AI Hub hardware/model compatibility assessment API.
- Added read-only hardware discovery for CPU architecture, RAM and free disk space on Windows, macOS and Linux/POSIX.
- Added an explicit unknown-VRAM state and CPU-only compatibility coverage.
- Added deterministic compatibility and hardware probe tests.
- Added the Tauri 2 desktop application scaffold.
- Added beta testing, bug reporting and triage documentation.
- Added a Windows/Linux/macOS CI workflow for the C Core.

### Limitations

- Desktop packaging and startup are not yet verified across platforms.
- GPU VRAM adapters and local AI runtime integration are not implemented.
- Full language execution and process supervision are not implemented.
- Bugs and incomplete functionality are expected during beta testing.

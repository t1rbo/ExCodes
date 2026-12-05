# ExCodes desktop installers

The `Build ExCodes Installers` workflow builds platform-native packages from the same Tauri 2 desktop application and C11 Core:

- Windows 10/11 x64: NSIS `.exe` setup wizard.
- macOS: universal `.dmg` for Apple Silicon and Intel Macs.
- Linux x64: `.deb`, `.rpm`, and `.AppImage`.

Run the workflow manually from GitHub Actions to create downloadable workflow artifacts. Pushing a version tag (`v*`) also publishes the generated files as GitHub Release assets.

## Branding

`assets/branding/excodes-logo-original.png` is the original supplied logo and is stored unchanged. The square app icon is a proportionally scaled placement of the complete wordmark on a matching dark-purple canvas. The logo artwork is embedded unchanged in the SVG source; Tauri generates platform-specific PNG, `.ico`, and `.icns` variants from that source during CI.

## Build status

A workflow definition is not proof of a successful package. The first run must complete on all three operating systems, and the resulting installers must be tested on clean target machines before they are described as ready for general use. Windows code signing and Apple Developer ID notarization are not configured yet; unsigned beta builds may show platform security warnings.

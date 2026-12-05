# ExCodes Desktop

This directory is reserved for the cross-platform desktop shell.

## Planned stack

- Tauri 2 for the native desktop window and platform integration.
- Existing ExCodes HTML/CSS/JavaScript UI as the initial frontend.
- ExCodes Core (C11) as a separate native library.
- A narrow, versioned IPC boundary between the desktop shell and Core.

## Current status

The desktop shell has not been generated yet. This document records the intended boundary so the HTML application and native Core do not become tightly coupled.

The first integration milestone is a desktop window that loads the existing UI without changing its behavior. Native execution features will be added only after the IPC and process-management design has been reviewed.

# ExCodes signed update design

GitHub Releases is the distribution source for stable desktop builds. Each release publishes platform installers and the Tauri updater manifest (`latest.json`).

## Signing
The Tauri updater uses Ed25519 signatures. Generate the key pair locally with the Tauri CLI. Store the private key only in a local secret store and GitHub Actions secret `TAURI_SIGNING_PRIVATE_KEY`; store its password in `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. The public key belongs in desktop app configuration. Never commit private keys, passwords, access tokens or signing secrets. Do not accept unsigned update artifacts.

## Update flow
1. Check the configured stable endpoint.
2. Validate the updater signature before installation.
3. Show version, release notes and download size.
4. Download to a temporary location, verify, then install.
5. Restart only after successful installation.
6. Failed updates leave the currently installed version intact.

## Platform coverage
Windows, Linux and macOS builds must each publish their matching updater artifact. A release is complete only when required platform artifacts and manifest are present.

## Required repository configuration
- Add the Tauri updater plugin and public key to the desktop app.
- Configure the stable endpoint to the GitHub release manifest.
- Add the two signing secrets in GitHub repository settings.
- Add a release workflow that builds all three targets and uploads signed artifacts.
- Test upgrade, interrupted download, invalid signature and rollback on each OS.

## Browser limitation
A browser tab cannot overwrite its own installed application files. Automatic installation therefore belongs in the native desktop host / installer, not browser JavaScript.

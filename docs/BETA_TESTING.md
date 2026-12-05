# Beta Testing and Bug-Fix Policy

ExCodes Beta Test 1.0 is an early testing milestone, not a stable release.

## Bug lifecycle

1. **Report** — collect version, OS, reproduction steps and expected/actual behaviour.
2. **Triage** — classify severity and determine whether the issue is reproducible.
3. **Reproduce** — confirm the failure on a clean or documented environment.
4. **Fix** — make the smallest safe change and add a regression test where practical.
5. **Verify** — run focused tests, the full available test suite and platform checks.
6. **Document** — record the fix and any remaining limitations in release notes.

## Severity

- **Critical:** data loss, security vulnerability, repeated startup failure.
- **High:** core workflow unusable, frequent crash, serious corruption.
- **Medium:** feature broken with a workaround available.
- **Low:** cosmetic issue, minor inconvenience or documentation defect.

Critical and high-severity issues block a stable release.

## Beta quality gates

- C Core builds with warnings enabled.
- CTest passes on each supported CI operating system.
- Desktop app starts and closes cleanly on each claimed platform.
- Existing browser edition remains intact.
- No known data-loss or critical security issue remains open.
- Release notes disclose incomplete features and known issues.

A CI pass does not replace manual testing on real hardware. A platform is
supported only after its build and runtime behaviour have been verified.

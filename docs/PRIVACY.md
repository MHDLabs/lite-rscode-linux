# Privacy

Lite RSCode has **zero application-controlled telemetry**. This is removal, not a default-off setting:

- No telemetry client, usage reporting, analytics or automatic statistics.
- No crash-report uploads or remote diagnostics. Crash reporting in bundled runtimes is disabled (`DO_NOT_TRACK=1` for Bun processes).
- No tracking identifiers: the extension host receives empty machine/device IDs, no first-session date is stored, and legacy `telemetry.machineId` / `telemetry.devDeviceId` values found in `storage.json` are deleted. The session ID extensions see is ephemeral per window.
- The `@vscode/extension-telemetry` and `vscode-tas-client` modules are served as inert stubs by the extension host, so extension code importing them never loads network code. Telemetry events from extensions are dropped.
- No Microsoft account, Microsoft/GitHub authentication, Copilot, tunnel or remote-development services ship. Their built-in extensions are not in the allowlist and their product configuration is stripped from the packaged `product.json`.
- No self-updater and no background update check. Updates are Arch packages you install with pacman.

## What still uses the network

Only things you ask for, or that a feature you use inherently needs:

- Open VSX: searching, installing and updating extensions, and downloading extension files.
- Documentation and release-notes links you open.
- Git remotes, language servers, formatters, debuggers and other tools you configure.
- **Third-party extensions.** An extension you install runs with your user privileges and may make its own network requests, including its own telemetry. Lite RSCode does not add a mandatory network blocker, because that would break legitimate extensions; review what you install. The inert telemetry stubs above cover the common VS Code telemetry libraries, not arbitrary extension code.

There is no claim of absolute network isolation: with extensions installed, network behaviour is partly theirs. The claim is narrower and verifiable — Lite RSCode itself sends no telemetry and keeps no tracking identifiers. `port/tools/telemetry-source-check` and `port/tools/privacy-check` scan the shipped files and sources for telemetry endpoints and identifiers.

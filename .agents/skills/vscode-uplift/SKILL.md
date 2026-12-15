---
name: vscode-uplift
description: Plans Lite RSCode's move to a newer VS Code release. Use when a new VS Code version is out, or when asked what updating the pinned upstream takes.
---

# VS Code uplift plan

Lite RSCode pins one VS Code release in `upstream/` (currently 1.150.0) and diverges deliberately: Arch x86_64 only, OpenGL/GLES only, English UI, no telemetry, allowlisted built-ins, Open VSX, no self-updater. An uplift plan must preserve every one of those divergences. This skill plans only; it changes no code.

## 1. Versions

- Pinned release: `version` in `upstream/package.json`, the tag `upstream/` is checked out at.
- Newest upstream release: `git -C upstream ls-remote --tags origin 'refs/tags/1.*' | grep -v '\^{}' | sed 's|.*refs/tags/||' | sort -V | tail -1`.

Equal versions: report "Lite RSCode follows the newest release" and stop. Otherwise fetch the target tag into `upstream/` for diffing; do not move the checkout until the plan is approved.

## 2. Map and triage the diff

Group changed upstream files by area and give each change one verdict:

- **port**: user-visible behavior, API or look Lite RSCode must match. Name the setting, command, menu entry, default or pixel change in user terms.
- **skip**: anything in the divergence set — telemetry, Copilot/chat, Microsoft/GitHub auth, tunnels, remote development, UI localization/language packs, non-Arch platforms, self-update, marketplace changes away from Open VSX, new bundled extensions outside the allowlist.
- **n/a**: Electron, web, server or test-only code with no Lite RSCode counterpart.

Check specifically: new `product.json` keys that must be stripped in `port/tools/app-files.ts`, new built-in extension folders (allowlist decision in `exthost/src/scan.rs`), new `extensionEnabledApiProposals`, settings registry regeneration for `native/crates/config/core-settings.json`, and whether `port/patches/*.patch` still apply.

## 3. Write the plan

List the port work in dependency order with the narrowest check that proves each step (see `docs/TESTING.md`), the risks to the divergences above, and what stays NOT RUN until real Arch/GPU/Open VSX verification. Do not start the uplift, move `upstream/`, or publish anything from this skill.

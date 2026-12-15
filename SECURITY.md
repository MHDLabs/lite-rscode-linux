# Security policy

## Supported versions

Only the latest Lite RSCode Arch package release gets security fixes. Update with pacman from the newest [MHDLabs release](https://github.com/MHDLabs/lite-rscode-linux/releases) before you report.

## Report a vulnerability

Report it privately through GitHub: [Report a vulnerability](https://github.com/MHDLabs/lite-rscode-linux/security/advisories/new). Do not open a public issue, pull request or discussion about it.

Include:

- the Lite RSCode version (Help > About) and your Arch Linux setup (Wayland or X11, GPU/driver if graphics-related);
- what an attacker can do, and what they need first (a file or folder the user opens, an extension, a network position);
- the steps to reproduce it, with a minimal file, folder or extension if one is needed;
- the logs, if there are any. Lite RSCode uploads no crash reports, so nothing is sent automatically.

You get an answer in the advisory. A fix is published with the advisory after a release contains it.

## Scope

In scope: Lite RSCode's code in `native/` and `port/`, its patches to VS Code in `port/patches/`, the Arch package, and problems in the extension host that Lite RSCode's changes cause.

Out of scope: vulnerabilities in VS Code itself, which also affect VS Code 1.150.0. Report those to Microsoft: [VS Code security policy](https://github.com/microsoft/vscode/security/policy). Vulnerabilities in a third-party extension go to its author. Note that third-party extensions run with your user privileges and may make their own network requests; see [docs/PRIVACY.md](docs/PRIVACY.md).

# Lite RSCode

[فارسی](README-fa.md)

Lite RSCode is a lightweight, privacy-respecting, VS Code-like desktop editor for **Arch Linux x86_64**, maintained by [MHDLabs](https://github.com/MHDLabs). It is based on [RSCode](https://github.com/rokartur/rscode) (a native Rust/GPUI port of VS Code) and keeps the parts that make a real editor: explorer, multi-tab editing with syntax highlighting, search across files, integrated terminal, source control, settings and keyboard shortcuts, themes, workspaces, and the VS Code extension host with extensions from [Open VSX](https://open-vsx.org).

What is different, by design:

- **OpenGL/OpenGL ES rendering only.** The Linux renderer is forced to wgpu's GL backend over EGL. There is no Vulkan code path, fallback or dependency. See [docs/GRAPHICS.md](docs/GRAPHICS.md).
- **No application telemetry.** No usage reporting, analytics, crash uploads, tracking identifiers or Microsoft account/auth services. See [docs/PRIVACY.md](docs/PRIVACY.md).
- **English-only user interface.** Menus, commands, dialogs and settings are English. Programming-language support is unaffected. See [docs/EXTENSIONS.md](docs/EXTENSIONS.md).
- **A small built-in extension set.** Git, Markdown, JSON/JSONC, JavaScript/TypeScript, HTML/CSS/Emmet and essential themes/icons ship by default; everything else installs from Open VSX.
- **Arch packaging.** A native `PKGBUILD` produces `lite-rscode-<version>-<release>-x86_64.pkg.tar.zst`. Updates are Arch packages installed with `pacman`; there is no self-updater, AppImage, or other platform build.

## Install

Download the package from [MHDLabs GitHub Releases](https://github.com/MHDLabs/lite-rscode-linux/releases) and install it with pacman:

```sh
sudo pacman -U lite-rscode-*-x86_64.pkg.tar.zst
lite-rscode
```

User data lives in `~/.lite-rscode`. The desktop entry is `com.mhdlabs.lite-rscode` and the URL protocol is `lite-rscode://`.

## Build from source

See [docs/BUILD-ARCH.md](docs/BUILD-ARCH.md). In short: clone VS Code 1.150.0 into `upstream/`, install and compile it with pnpm, build the extension host, then build the Rust app and stage the package tree.

## Documentation

- [Building on Arch](docs/BUILD-ARCH.md)
- [Graphics (OpenGL/GLES, no Vulkan)](docs/GRAPHICS.md)
- [Extensions and Open VSX](docs/EXTENSIONS.md)
- [Privacy](docs/PRIVACY.md)
- [Performance](docs/PERFORMANCE.md)
- [Testing](docs/TESTING.md)
- [Upstream and attribution](docs/UPSTREAM.md)
- [Architecture](ARCHITECTURE.md)
- [Contributing](CONTRIBUTING.md)
- [Security](SECURITY.md)

## License

Lite RSCode is based on RSCode and VS Code; see [LICENSE.txt](LICENSE.txt), [NOTICE.txt](NOTICE.txt) and [docs/UPSTREAM.md](docs/UPSTREAM.md) for attribution and license terms.

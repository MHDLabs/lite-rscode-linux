# Upstream and attribution

Lite RSCode is based on [RSCode](https://github.com/rokartur/rscode) by Artur Rok, itself a native Rust/GPUI port of [VS Code](https://github.com/microsoft/vscode) 1.150.0. GPUI comes from the gpui-fast fork of Zed's GPUI. Full attribution and license texts are in [LICENSE.txt](../LICENSE.txt) and [NOTICE.txt](../NOTICE.txt); they are preserved as upstream wrote them and must not be renamed or removed.

## How upstream code is taken

- VS Code: a plain checkout of the `1.150.0` tag in `upstream/`, never edited. The few extension-host changes needed are `port/patches/*.patch`, applied to a build copy. Built-in extensions run as upstream ships them, filtered by the allowlist in `exthost/src/scan.rs::ALLOWED_BUILTINS`.
- RSCode: the `native/` and `port/` trees are the starting point. Lite RSCode diverges deliberately (Arch x86_64 only, OpenGL/GLES only, English UI, no telemetry, allowlisted built-ins, Arch packaging); historical RSCode material that remains, such as issue references in comments, still points at RSCode and is not relabelled as Lite RSCode results.
- GPUI: pinned by commit in `native/Cargo.toml`. Crates Lite RSCode changes are vendored in `native/vendor/gpui-fast`, including `gpui_renderer_wgpu`, which is vendored to remove Vulkan and force OpenGL/GLES. Syncing a newer gpui-fast must re-apply that change and re-verify the wgpu feature tree; see [GRAPHICS.md](GRAPHICS.md) and `native/vendor/README.md`.

## Versioning

The displayed version is the VS Code version plus the Lite RSCode release number from `port/product.json` (`1.150.0.1` is release 1 of the 1.150.0 base). Extensions see the VS Code version. Arch packages are published on [MHDLabs GitHub Releases](https://github.com/MHDLabs/lite-rscode-linux/releases).

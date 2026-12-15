# Building Lite RSCode on Arch Linux

Lite RSCode targets Arch Linux x86_64 only. The build produces the `lite-rscode` binary and, through `packaging/PKGBUILD`, the Arch package `lite-rscode-<version>-<release>-x86_64.pkg.tar.zst`.

## Toolchain

- Rust, the version pinned in `native/rust-toolchain.toml` (rustup reads it automatically).
- Bun (extension host build and packaging tools) and Node.js 24 (VS Code's own install and compile).
- Zig (libghostty-vt-sys builds libghostty-vt with it) and CMake (Wasmtime).
- For packaging: `makepkg` from pacman, plus `file` and `binutils` for the staging checks.

On Arch these are the `rustup` (or `rust`), `bun`, `nodejs`, `zig`, `cmake`, `file` and `binutils` packages, or the equivalents you already use.

## Build

```sh
git clone --branch 1.150.0 --depth 1 https://github.com/microsoft/vscode upstream
(cd upstream && npx -y pnpm@12.16.0 install --frozen-lockfile && npx -y pnpm@12.16.0 run compile)
bun port/tools/build-exthost
(cd native && cargo build --release --locked -p app)
native/target/release/lite-rscode
```

`upstream/` is the pinned VS Code 1.150.0 tree. It is read by the build and never edited; extension-host changes live in `port/patches/*.patch` and are applied to a build copy by `port/tools/build-exthost`. Run `port/tools/build-exthost` again after changing `port/patches/` or `port/product.json`.

The release build is generic x86_64: no `target-cpu=native` and no AVX/AVX2 requirement, so the binary runs on older x86_64 CPUs. `packaging/PKGBUILD` sets `RUSTFLAGS='-C target-cpu=x86-64'` explicitly.

## Package

```sh
cd packaging
makepkg -s
sudo pacman -U lite-rscode-*-x86_64.pkg.tar.zst
```

`makepkg` clones the repository, prepares `upstream/`, builds, and stages the package tree with `port/tools/package-arch` into `$pkgdir`:

- `usr/lib/lite-rscode/lite-rscode` — the binary, with `resources/app` beside it.
- `usr/lib/lite-rscode/bun` — the extension-host runtime.
- `usr/bin/lite-rscode` — symlink to the binary.
- `usr/share/applications/com.mhdlabs.lite-rscode.desktop`
- `usr/share/icons/hicolor/512x512/apps/lite-rscode.png`
- `usr/share/licenses/lite-rscode/LICENSE.txt` and `NOTICE.txt`

Runtime dependencies in the `PKGBUILD` cover the linked and dlopen'ed libraries (Mesa/EGL for OpenGL ES, Wayland/X11, fontconfig, D-Bus, libsecret) plus `git` and `ripgrep`. There is no Vulkan dependency. Validate a built package with `namcap` and, ideally, a clean-chroot build (`extra-x86_64-build` from devtools) before publishing it to MHDLabs GitHub Releases.

Updates are new Arch packages installed with `pacman -U`. Lite RSCode has no self-updater and makes no background update check.

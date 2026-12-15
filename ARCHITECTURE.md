# Architecture

This file is the map of Lite RSCode: what is where, why, and which rules hold everywhere. Read it before the first change. Module headers (`//!`) explain each module; [docs/](docs/README.md) covers building, graphics, extensions, privacy, performance, testing and upstream.

The file names code as a path plus a symbol, never a line number: `app/src/main.rs::main` is the word `main` in `native/crates/app/src/main.rs`. A path starts at the repo root or at a crate of `native/crates`. If a cited path or symbol is gone, `bun port/tools/docs-check.ts` fails.

## What the app is

Lite RSCode is MHDLabs' Arch Linux x86_64 build of RSCode: VS Code 1.150.0 with the Electron, DOM and TypeScript workbench replaced by one native Rust process that draws with GPUI. Extensions do not change: they run in VS Code's own extension host, a JavaScript process on Bun, and talk to the Rust side over upstream's RPC protocol.

Lite RSCode deliberately diverges from RSCode/VS Code where the product definition says so: OpenGL/OpenGL ES rendering only with no Vulkan path ([docs/GRAPHICS.md](docs/GRAPHICS.md)), English-only UI, no application telemetry ([docs/PRIVACY.md](docs/PRIVACY.md)), a strict allowlist of shipped built-in extensions with Open VSX for the rest ([docs/EXTENSIONS.md](docs/EXTENSIONS.md)), Arch packaging with pacman updates and no self-updater, and the Lite RSCode identity (`lite-rscode`, `.lite-rscode`, `com.mhdlabs.lite-rscode`) from `port/product.json`.

Upstream VS Code is a checkout of the `1.150.0` tag in `upstream/`. The build reads it and never edits it; extension-host changes are `port/patches/*.patch` applied to a build copy. The repository holds `native/` (Rust), `port/` (tools, patches, fixtures, product overlay), `packaging/` (Arch `PKGBUILD`, desktop entry) and the documents.

## Process model

One app process owns every window. `app/src/main.rs::main` is the entry point of the binary `lite-rscode`. The same binary also runs the CLI (`--install-extension` and friends) and the second-instance forwarder, which sends its arguments to the running instance and exits. There is no update helper: updates are Arch packages.

Each window has its own child processes:

- The extension host: one Bun process per window. A thread named `exthost-session` owns the connection (`app/src/extension_host_start.rs::run_extension_host`).
- Terminals: one shell per terminal behind a pty.
- Search: one ripgrep process per search (`search/src/ripgrep.rs::run`).
- Webviews: a native web view inside the app window.

Extensions start more processes (git, language servers). Those are children of the extension host, not of the app.

**Invariant:** the GPUI main thread never waits for another process. Every wait for the extension host, a pty, ripgrep or the disk is on a different thread or in an async task.

## Code map

### Crates

`native/` is one Cargo workspace (`native/Cargo.toml`) with the crates of `native/crates`. The dependencies point one way: `app` uses all, `exthost` uses `config`, `files`, `search` and `storage`, `search` uses `files`, `files` uses `config`.

| Crate | Owns |
|---|---|
| `app` | The binary: the workbench, the editor, the terminal, the webviews, the platform glue. |
| `exthost` | The parent side of the extension host: process start, framing, RPC, the session, the MainThread calls that need no window, extension scan, install and the Open VSX store, HTTP requests. |
| `config` | Settings: the registry, the layers and their merge, JSON with comments, JSON edits, variables, workspaces, URIs. |
| `files` | The file service over providers, the disk, text encodings, globs, the file watcher, file operations with undo. |
| `search` | File and text search over ripgrep, and the query builder. |
| `storage` | SQLite key-value storage, `storage.json` state, user data profiles. |
| `textmate` | TextMate grammars and tokenization on Oniguruma, token colors. |
| `treesitter` | VS Code's tree-sitter grammars on wasm, incremental parse trees, tree-sitter tokens and their token store. |
| `diff` | The line and character diff. |
| `ghostty_vt` | The terminal screen: libghostty-vt behind the types the terminal draws from. |
| `pixeldiff` | Screenshot comparison for the port's tools. |

**Invariant:** only `app` depends on GPUI. The other crates are plain data and I/O, so their tests need no window.

**Invariant:** `config`, `diff`, `files`, `ghostty_vt`, `pixeldiff`, `search`, `storage`, `textmate` and `treesitter` contain no `unsafe` code. See [docs/memory-safety.md](docs/memory-safety.md).

GPUI comes from gpui-fast, a Zed GPUI fork, pinned by commit in `native/Cargo.toml`. The GPUI crates Lite RSCode changes are copies in `native/vendor/gpui-fast` (`native/vendor/README.md`), including `gpui_renderer_wgpu`, vendored so the Linux renderer can drop Vulkan and force OpenGL/GLES. Do not edit `native/vendor` for a feature: a change there is a change to the framework. When syncing the renderer, never reintroduce a Vulkan feature or fallback.

### Layers inside `app`

- Models: the files directly in `app/src` and the folders beside them (`app/src/editor`, `app/src/terminal`). A model is plain data with functions; most do not import GPUI.
- The workbench: `app/src/workbench.rs` and `app/src/workbench`. `app/src/workbench.rs::Workbench` is one GPUI entity per window and owns every model of the window as a field. The files in `app/src/workbench` are `impl Workbench` blocks: one file per part, view or contribution.

### Packaging layout

`port/tools/package-arch` stages the makepkg package tree: the binary, `bun` and `resources/app` under `usr/lib/lite-rscode/`, a `usr/bin/lite-rscode` symlink, the desktop entry `packaging/com.mhdlabs.lite-rscode.desktop`, the icon and the licenses. `port/tools/app-files.ts` lists the app files a package ships; `port/tools/shipped-files.ts` derives the shipped built-in extensions from `exthost/src/scan.rs::ALLOWED_BUILTINS` so packaging cannot drift from the scanner.

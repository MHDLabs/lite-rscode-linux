# Contributing to Lite RSCode

Lite RSCode is MHDLabs' Arch Linux x86_64 build of RSCode, a native Rust/GPUI port of VS Code 1.150.0. It deliberately diverges from upstream RSCode: OpenGL/GLES-only rendering (no Vulkan), English-only UI, no application telemetry, a small allowlisted built-in extension set with Open VSX for the rest, and Arch packaging instead of multi-platform releases. [AGENTS.md](AGENTS.md) lists the rules that keep it that way; [ARCHITECTURE.md](ARCHITECTURE.md) is the code map.

## Setup (Arch Linux x86_64)

You need Rust (the toolchain pinned in `native/rust-toolchain.toml`), Bun, Node.js 24 (for VS Code's own install and compile), Zig (libghostty-vt-sys builds libghostty-vt with it) and CMake (Wasmtime). See [docs/BUILD-ARCH.md](docs/BUILD-ARCH.md) for the full build and packaging steps.

```sh
git clone --branch 1.150.0 --depth 1 https://github.com/microsoft/vscode upstream
(cd upstream && npx -y pnpm@12.16.0 install --frozen-lockfile && npx -y pnpm@12.16.0 run compile)
bun port/tools/build-exthost
(cd native && cargo build --release --locked -p app)
native/target/release/lite-rscode
```

Run `port/tools/build-exthost` again after a change to `port/patches/` or `port/product.json`.

## The bar for a change

- Keep the invariants in [AGENTS.md](AGENTS.md): Arch x86_64 only, OpenGL/GLES only, English UI, no telemetry, allowlisted built-ins, Open VSX only, no self-updater.
- A fix comes with a test where the area has tests. See [docs/TESTING.md](docs/TESTING.md).
- An `unsafe` block has a `// SAFETY:` comment and its file a row in [docs/memory-safety.md](docs/memory-safety.md).
- Commits follow Conventional Commits: `fix(titlebar): draw disabled Go Back in disabledForeground`.
- Markdown: one paragraph per source line, no hard wrapping. UI labels use title-style capitalization.
- Report only verified results: if a check was not run, say so and why.

## License

Contributions are licensed under the [Apache License 2.0](LICENSE.txt) of the project. Upstream attribution is in [NOTICE.txt](NOTICE.txt) and [docs/UPSTREAM.md](docs/UPSTREAM.md).

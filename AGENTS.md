# AGENTS.md

Lite RSCode is MHDLabs' Arch Linux x86_64, OpenGL/GLES-only, English-UI, telemetry-free build of RSCode (a native Rust/GPUI port of VS Code 1.150.0). Read [ARCHITECTURE.md](ARCHITECTURE.md) before the first change.

## Rules

- Target platform is Arch Linux x86_64 only. Do not add Windows, macOS, AppImage, Nix, deb/rpm/Flatpak/Snap or arm64 packaging or CI.
- Graphics: the Linux renderer must stay OpenGL/OpenGL ES through EGL. Never reintroduce a Vulkan feature, backend, fallback or dependency; `native/vendor/gpui-fast/crates/gpui_renderer_wgpu` is vendored for exactly this. See `docs/GRAPHICS.md`.
- Privacy: no application telemetry, analytics, crash uploads, tracking identifiers, Microsoft account/auth, Copilot or tunnel services. Extension-host telemetry modules stay inert. See `docs/PRIVACY.md`.
- UI language is English only. Do not add UI language packs or locale switching; programming-language support stays.
- Shipped built-in extensions are a strict allowlist (`exthost/src/scan.rs::ALLOWED_BUILTINS`); `port/tools/shipped-files.ts` reads it from the source. Optional extensions come from Open VSX, never the Microsoft marketplace.
- Identity: Lite RSCode / `lite-rscode` / `.lite-rscode` / `com.mhdlabs.lite-rscode`. `port/product.json` is the overlay; keep upstream attribution in `NOTICE.txt` and `LICENSE.txt` intact.
- Upstream VS Code is a plain checkout of the `1.150.0` tag in `upstream/` and is never edited. Extension-host changes are `port/patches/*.patch`, applied to a build copy.
- Updates are Arch packages via pacman from MHDLabs GitHub Releases. No self-updater.
- Generic x86_64 only: no `target-cpu=native`, no AVX/AVX2 requirement.
- This is a public repository: never commit secrets, tokens or personal data.
- Every `unsafe` block has a `// SAFETY:` comment and its file a row in `docs/memory-safety.md`.
- Docs cite code as path plus symbol (`app/src/main.rs::main`), never line numbers; `bun port/tools/docs-check.ts` checks the citations.
- Commits follow Conventional Commits. A fix comes with a test where the area has tests.
- Do not claim GPU, package or runtime behaviour that was not actually run; mark unrun checks as not run with the reason.

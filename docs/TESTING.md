# Testing

Run checks in an isolated build environment, not by installing test builds over a daily-driver setup. Report every check as PASS, FAIL or NOT RUN with the evidence and, for NOT RUN, the exact reason. Never report a failed or unrun check as successful, and never claim GPU or package behaviour that was not actually exercised.

## Source and Rust

```sh
cd native
cargo fmt --check
cargo check --locked -p app
cargo test --locked -p exthost
cargo tree -e features -i wgpu --target x86_64-unknown-linux-gnu --locked
cargo tree -i ash --target x86_64-unknown-linux-gnu --locked
```

The wgpu feature tree must show only `gles`, `std` and `wgsl`; the `ash` tree must be empty on Linux. Wider `cargo test --locked` runs need the `upstream/` checkout (build scripts read it) and may need a display for GPUI tests; say which subset actually ran.

## Repository and docs

```sh
bun port/tools/docs-check.ts
bun test port/tools
```

`docs-check` fails on dead paths, symbols or links cited in the documents and on `unsafe` inventory drift.

## Privacy and extensions

```sh
bun port/tools/telemetry-source-check
bun port/tools/privacy-check
```

These scan shipped files and sources for telemetry endpoints, identifiers and removed-service leftovers. Extension-host and Open VSX behaviour (search, install, update, remove) needs a real run against Open VSX; configuration presence alone is not verification.

## Graphics and packaging

- After a release build: `ldd` and `readelf -d` on the binary must show no `libvulkan.so`.
- Run on Wayland and X11, with a hardware Mesa driver and with llvmpipe, and check the failure diagnostic with EGL unavailable. Hardware that was not tested — including old Tesla-generation GPUs — is NOT RUN, not assumed working.
- Build the Arch package with `makepkg` (ideally a clean chroot), run `namcap` on the `PKGBUILD` and the package, install with `pacman -U`, and launch from the desktop entry. If `makepkg`/`namcap` are unavailable in the environment, packaging validation is NOT RUN with that reason.

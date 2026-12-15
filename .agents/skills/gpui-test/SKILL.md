---
name: gpui-test
description: >-
  Use when writing, debugging, or reproducing GPUI tests in Lite RSCode (native/),
  including gpui::test arguments, TestAppContext parameters, scheduler seeds and
  ITERATIONS/SEED reproduction.
---

# GPUI test debugging

Lite RSCode's GPUI is the vendored `native/vendor/gpui-fast/crates/gpui`. Tests run locally from `native/` with plain cargo; there is no remote build machine.

```sh
cd native
cargo test --locked -p app <test_name> -- --nocapture
SEED=3 cargo test --locked -p app <test_name> -- --nocapture
ITERATIONS=50 SEED=3 cargo test --locked -p app <test_name> -- --nocapture
```

- `#[gpui::test]` expands to a normal Rust `#[test]` wrapped in GPUI's deterministic test dispatcher/scheduler. The seed controls scheduler task interleavings and any injected `StdRng`; a failing seed reproduces the same interleaving.
- Supported arguments, recognized by type name: `&TestAppContext`, `&mut TestAppContext` and `StdRng` in sync and async tests; `BackgroundExecutor` in async tests only.
- A parking/pending-task failure means a task was spawned that never completes under the deterministic scheduler: find the spawn that is not driven to completion, do not raise iteration counts to hide it.
- Reproduce a flake by fixing `SEED` first, then widen with `ITERATIONS` only to check the fix. Report the seed and iteration count with any result.
- The renderer under test is OpenGL/GLES only. A test that needs a real adapter is NOT RUN in a headless environment without EGL; say so instead of treating a skip as a pass.

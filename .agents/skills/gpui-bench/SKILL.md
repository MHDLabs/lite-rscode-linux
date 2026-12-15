---
name: gpui-bench
description: >-
  Use when benchmarking Lite RSCode GPUI code, reproducing a UI hang or frame
  drop, or evaluating a performance fix with before/after evidence on Arch
  Linux with the OpenGL/GLES renderer.
---

# GPUI benchmarks

The goal is UI responsiveness on modest Arch hardware, not throughput. A change that finishes work faster while blocking input or frames is a regression.

## Rules

- State the user-visible problem, the production event that starts the work, and the frame budget (16.67 ms at 60 FPS) before measuring.
- Benchmark the production path: real window, real OpenGL/GLES renderer, realistic workspace and data sizes. Headless or llvmpipe numbers are labelled as such and never presented as hardware results.
- Compare baseline and candidate with the exact same benchmark code on the same machine, session (Wayland/X11) and GPU/driver. Record commit, machine, driver and commands with the numbers.
- Publish raw runs with any summary. No number enters README or docs without a reproducible run behind it (see `docs/PERFORMANCE.md`).
- Keep `test-support` features out of benchmark builds so the measured binary matches the shipped one.
- Generic x86_64 only: never benchmark with `target-cpu=native` and present it as the shipped performance.

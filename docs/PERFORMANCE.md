# Performance

Lite RSCode is meant to stay usable on modest hardware, but this document makes no benchmark claims. Numbers belong in a reproducible run, not in prose.

## What is kept light

- One native Rust process for the workbench instead of Electron; extensions run in one Bun process per window.
- OpenGL/GLES rendering with downlevel limits; no Vulkan stack is loaded.
- A small shipped built-in extension set (see [EXTENSIONS.md](EXTENSIONS.md)): no Copilot, no bundled language servers or debuggers for languages you may not use, no notebook or tunnel machinery by default. Optional weight is opt-in through Open VSX.
- No telemetry, update checks or other periodic background network work from the application.
- Generic x86_64 release builds: no `target-cpu=native`, no AVX/AVX2 requirement, so older CPUs are not excluded by instruction selection.

Known costs that remain: the extension host and TypeScript language features are real processes with real memory use; large workspaces still index and search with ripgrep; software GL (llvmpipe) is a compatibility fallback and can be slow. The settings registry (`native/crates/config/core-settings.json`) is large because it describes the full settings surface; it is data, not background work.

## Measuring reproducibly

Record the machine, GPU/driver, session (Wayland/X11), build commit, workspace and exact commands with every number. A minimal procedure:

```sh
# Cold start to first window, three runs, same workspace:
time lite-rscode --new-window /path/to/workspace
# Idle CPU/memory after startup settles:
ps -o pid,pcpu,rss,cmd -C lite-rscode
# Package and binary size:
du -sh /usr/lib/lite-rscode
ls -lh /usr/lib/lite-rscode/lite-rscode
```

Compare only runs on the same machine and workspace, and publish the raw runs with any summary. Do not describe Lite RSCode as faster or lighter than another editor without such a run behind the claim.

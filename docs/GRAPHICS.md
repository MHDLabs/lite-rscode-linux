# Graphics: OpenGL/OpenGL ES only

Lite RSCode renders with OpenGL/OpenGL ES through EGL on Wayland and X11. Vulkan is completely removed from the Linux renderer and build: it is not a fallback, not preferred, not optional and not a hidden dependency.

## How it is enforced

- `gpui_renderer_wgpu` is vendored in `native/vendor/gpui-fast/crates/gpui_renderer_wgpu` so Lite RSCode controls its wgpu features. On Linux it enables only wgpu's `std`, `gles` and `wgsl` features — no `vulkan`, `metal` or `webgpu`.
- The renderer creates its wgpu instance with `Backends::GL` only, enumerates adapters with `Backends::GL` only, and ranks GL adapters first. There is no Vulkan-first attempt, no all-backend enumeration and no Vulkan fallback in error handling.
- Verify the feature graph yourself:

```sh
cd native
cargo tree -e features -i wgpu --target x86_64-unknown-linux-gnu --locked
```

The wgpu features shown must be only `gles`, `std` and `wgsl`. `ash` (the Vulkan bindings crate) must not appear in the Linux dependency tree: `cargo tree -i ash --target x86_64-unknown-linux-gnu --locked` prints nothing.

- `port/tools/package-arch` refuses to stage a package whose binaries link `libvulkan`. After building, `ldd native/target/release/lite-rscode` and `readelf -d native/target/release/lite-rscode` must show no `libvulkan.so`.

Mesa's Zink driver is OpenGL implemented over Vulkan. Running on Zink does not make Lite RSCode a Vulkan application, and Lite RSCode does not claim a Vulkan-free *system* — only that the application itself contains no Vulkan code path or dependency. A native Mesa OpenGL/GLES driver (or llvmpipe) is the intended path.

## Requirements and failure behaviour

You need a working EGL/OpenGL ES stack, normally Mesa on Arch (`mesa` and `libglvnd`). The renderer requests wgpu's downlevel limits, so modest GLES hardware is the target; dual-source blending is used only when the adapter exposes it, otherwise subpixel antialiasing is disabled with a warning.

Very old GPUs are not guaranteed to work. In particular, compatibility with Tesla-generation hardware such as the NVIDIA GTS 250 (G92) has not been verified on that hardware; do not assume it. Software rendering through Mesa llvmpipe is a compatibility fallback, not a performance guarantee.

If no OpenGL/GLES adapter or surface can be created, startup fails with a diagnostic that names the EGL/OpenGL ES requirement and states that Vulkan is not a fallback. It never silently switches graphics APIs.

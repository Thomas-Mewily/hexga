# Draw performance: why the bunny mark was slow, and what changed

Measured on 2026-12-12 on an NVIDIA Quadro P2000 (Windows), with a bunny mark: one textured `Draw.quad` per bunny, a fixed number of bunnies, measured for 5 s after 2 s of warmup.

- **Per quad**: the time to record the frame (the `Draw.quad` loop), divided by the number of bunnies.
- **Submit**: `graphics/end_frame` in the profiler: the geometry is uploaded, the draw calls are encoded, and the frame is presented.

## Before and after

| Build | Bunnies | FPS | Per quad | Submit |
| --- | ---: | ---: | ---: | ---: |
| debug | 1 500 | 20 → 784 | 27 µs → 0.32 µs | 8.2 ms → 0.57 ms |
| release | 6 000 | 119 → 601 | 544 ns → 128 ns | 4.9 ms → 0.65 ms |
| release | 24 000 | 52 → 219 | 542 ns → 118 ns | 5.8 ms → 1.35 ms |

- **Before**: the GL backend (the only real one enabled), and `-O0` everywhere in debug.
- **After**: the default backend (Vulkan on this machine), the new build profiles, and the quads drawn in a `Draw.batch`. Without the batch, recording is 10 to 20% slower (one lock per quad): 724, 552 and 207 FPS.
- **After** is measured with vsync off. On this machine Vulkan presents with vsync by default, and the FPS is then capped by the screen (60 here), see [Vsync](#vsync).

### Debug, step by step (1 500 bunnies)

| Debug build | FPS | Per quad | Submit |
| --- | ---: | ---: | ---: |
| before | 20 | 27 µs | 8.2 ms |
| the code changes, hexga still at `-O0` (dependencies at `opt-level = 2`), without `Draw.batch` | 128 | 2.5 µs | 3.1 ms |
| + hexga at `opt-level = 1` | 724 to 784 | 0.36 to 0.32 µs | 0.6 ms |

### Backends (release, 24 000 bunnies)

| Backend | FPS | Submit |
| --- | ---: | ---: |
| Vulkan | 219 | 1.35 ms |
| DX12 | 199 | 1.9 ms |
| GL | 120 | 5.0 ms |

### Where the time of a quad goes now (release)

- About 4 ns: the `Rect2` of the bunny.
- About 43 ns: building and dropping the `DrawQuad`. `with_texture(&bunny)` clones the texture handle (an `Arc`), and the drop releases it: 2 atomic operations.
- About 80 ns: drawing it. Its textures are compared with the ones of the last draw call, then its 4 vertices of 60 bytes (4 uv slots) and 6 indices are added.
- 10 to 25 ns more without `Draw.batch`: the lock of `GRAPHICS`.

In debug, the same quad costs about 300 ns, most of it (about 260 ns) in the drawing.

## What changed

Numbered like the original plan. The API is used the same way: `Draw.quad(...)` works like before, and `Draw.batch` is new.

1. **Build profiles** (workspace `Cargo.toml`):
   - The dependencies are at `opt-level = 2` (`[profile.dev.package."*"]`): wgpu and naga validate and encode every frame.
   - The workspace crates are at `opt-level = 1` (`[profile.dev]`). Debug assertions and overflow checks stay on. The dev profile already kept only line tables (no variables). Stepping through optimized code is less precise.
   - Switching costs one rebuild of everything (the hexga crates alone took about 1 minute here), and builds from scratch are slower. Incremental builds are not: after a real edit in `hexga_engine_core`, the bunny mark rebuilds in about 6 s at both `opt-level = 0` and `1`.
   - `wasm-dev` inherits both. Uncomment its `opt-level = 0` to debug the web build without optimizations.
   - These profiles only apply inside this workspace. A game in its own workspace gets the same speed with:
     ```toml
     [profile.dev]
     opt-level = 1

     [profile.dev.package."*"]
     opt-level = 2
     ```
2. **Setters that don't clone** (`ImmediateRenderBuilder`): a setter compares the one field it changes, and changes it in place when it differs. Setting a parameter to its current value, or restoring it, keeps the current draw call.
3. **A dirty flag**: the setters mark the parameters as changed. While nothing changed, new geometry joins the last draw call without comparing or cloning the `DrawParam`, which is cloned once per draw call.
4. **One lock per draw**: `Draw.draw(&drawable)` locks `GRAPHICS` once, and `Draw.batch` locks it once for a whole loop:
   ```rust
   Draw.batch(|draw| {
       for bunny in &bunnies {
           draw.quad(DrawQuad::new(bunny.rect, bunny.color).with_texture(&texture));
       }
   });
   ```
   Every `Draw` call inside the closure uses the same lock, nested batches included. `examples/bunny_mark.rs` uses it.
5. **A quad path without save and restore**: `MeshExtendTextured::geometry_indexed_with_textures(textures, vertices, indices)` adds geometry drawn with its own textures. They are compared by reference with the textures of the last draw call (`Texture` equality checks the pointer first).
   - A `DrawQuad` is one call, and its vertices come from plain, non-generic code (`DrawQuad::vertices`): fast even without optimizations.
   - Ellipses and lines use it too, without texture.
6. **A compact vertex**: not done, to keep the 4 textures.
7. **Reused GPU memory**:
   - The uniforms of the draw calls are in one buffer, read with dynamic offsets through one bind group. They are written once per frame, and the bind group is recreated only when the buffer grows. Before, each draw call created a buffer and a bind group every frame.
   - `GVec::reset` (the upload of the vertices and indices) no longer copies the old content when it grows.
   - `BitPattern::ALWAYS_VALID` (`hexga_bit`): viewing the vertices as bytes no longer checks each byte. In debug, that check cost about 5 ms per frame at 6 000 bunnies.
8. **Faster backends**:
   - `gpu_backend_vulkan`, `gpu_backend_dx12` and `gpu_backend_metal` are enabled by default, next to `gpu_backend_gles`.
   - `GpuBackendFlags::default()` is `Primary | Secondary` in every build: Vulkan, DX12, Metal or WebGPU first, then GL as the fallback.
   - The surface uses an sRGB format on every backend, like the pipelines.
9. **Instanced sprites**: not done, because it is a new API. See [What could be next](#what-could-be-next).

## Vsync

On this machine, Vulkan presents with vsync by default (DX12 and GL didn't):

- the FPS can't go above the refresh rate of the screen: the bunny mark shows 60 FPS on a 60 Hz screen;
- `graphics/end_frame` includes the wait for the screen;
- the title of the bunny mark still shows the time to draw.

The old numbers could go above 60 FPS because GL wasn't capped. The present mode can't be chosen yet.

## What could be next

- **Instanced sprites** (step 9 of the plan): a `Draw.sprites(&[Sprite])` path, with one instance of about 32 bytes per sprite drawn on a shared quad. It is the biggest remaining gain for many similar sprites, as a new, optional API next to `Draw.quad`.
- **A compact vertex** (step 6): about 24 bytes instead of 60 for the draws with one texture, if the 4 texture slots can become optional.
- **Borrowed textures** in `DrawQuad` would remove the reference counting of each quad (part of the 43 ns of building it), at the cost of a lifetime in the type.
- **A vsync setting**: choosing the present mode.

## Why it was slow

- `Draw.quad` saved, changed and restored the textures around each quad. Per quad, even when nothing changed, that was about 3 clones of the whole `DrawParam`, 4 deep comparisons, 20 to 30 reference-count operations and 4 mutex locks.
- The generic hexga code is very slow without optimizations: the math types are built on traits and closures, so at `-O0` one `a + b * c` on vectors is dozens of function calls.
- The dependencies (wgpu, naga) were not optimized in debug, validation included.
- The submit created a uniform buffer and a bind group per draw call every frame, checked each byte of the vertices in debug, and ran on GL, the slowest backend on Windows.

## How to measure

- `Diagnostics.frame_stats()` gives the FPS and UPS, and the average time to draw and update, over the last second. The bunny mark shows it in the window title.
- `Control + Shift + F12` (or `Diagnostics.export_profiler()`) writes `diagnostics/profiler/<launch>/` (the launch time of the app in UTC, ex: `2026-12-12_14-03-22`, then `_1`, `_2`... for the next exports of the same run), with:
  - `timeline.html`: open it in a browser; zoom with the wheel, drag to move, and a summary of each zone;
  - `samples.tsv`: the raw samples.
- The engine profiles each event, plus `graphics/begin_frame` and `graphics/end_frame`. App code can add its own zones with `Profiler.scope_with(ZoneName::Borrowed("game/physics"), |_| ...)`.
- `WGPU_BACKEND=dx12` (or `vulkan`, `metal`, `gl`) chooses the backend without changing the code, to compare them.

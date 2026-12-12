# Why the bunny mark is slow, and how to make the engine faster

Measured on 2026-12-12 with a copy of `examples/bunny_mark.rs` and a fixed number of bunnies. The times come from `Diagnostics::frame_stats`, the profiler export, and `Instant` around the bunny loop. Machine: NVIDIA Quadro P2000, wgpu on its GL backend (the only real backend enabled by default: `gpu_backend_gles`).

## Measurements

Each frame has two parts:

- **Recording**: the app code, mostly the `Draw.quad` loop, profiled as `event/AppFlow/draw`.
- **Submit**: the geometry is uploaded, the draw calls are encoded, and the frame is presented, profiled as `graphics/end_frame`.

| Build | Bunnies | FPS | Per `Draw.quad` | Recording | Submit (`end_frame`) |
| --- | ---: | ---: | ---: | ---: | ---: |
| debug (`-O0` everywhere) | 1 500 | 14 | 39 µs | 58.6 ms | 46.6 ms |
| debug, dependencies at `opt-level = 2` | 1 500 | 24 | 23.6 µs | 35.4 ms | 9.2 ms |
| debug, dependencies at `2` + hexga crates at `opt-level = 1` | 1 500 | 192 | 0.9 µs | 1.4 ms | 4.2 ms |
| release | 6 000 | 132 | 0.5 µs | 3.0 ms | 4.7 ms |
| release | 24 000 | 59 | 0.5 µs | 12.0 ms | 6.1 ms |

Moving the bunnies costs 0.65 ms in debug for 1 500 bunnies, and 0.09 ms in release for 24 000. The profiler records about 30 zones per frame at roughly 0.25 µs each in release (about 1 µs in debug), so it is negligible here.

A lean sprite batcher spends roughly 10 to 30 ns per quad in release. Hexga spends 500 ns.

## Why it is slow

### 1. `Draw.quad` does far too much per quad (debug and release)

`DrawQuad::draw_in` (`hexga_engine_core/src/graphics/draw/common.rs`) calls the renderer 4 times:

1. **`textures()`** saves the current textures. It clones `SampledTextures`: 4 `Option<TextureSampled>`, with reference-count increments.
2. **`set_textures(...)`** binds the quad's textures. In `ImmediateRenderBuilder`, every setter goes through `map_draw_param`, which:
   - clones the whole `DrawParam` (camera matrix, viewport, scissor, the 4 textures, the shader `Arc`, the render target `Arc`, the shader params);
   - changes one field;
   - compares the whole `DrawParam` with `==`;
   - drops the old copy.
3. **`geometry_indexed(...)`** adds the vertices. `ensure_immediate_draw_call` clones the `DrawParam` again, only to compare it with the parameters of the last draw call.
4. **`set_textures(previous)`** restores the textures, with another full clone and comparison.

On top of that, each of these calls goes through the `Draw` singleton, which locks the `GRAPHICS` mutex: 4 lock/unlock per quad.

Per quad, that adds up to:

- about 3 full `DrawParam` clones;
- about 4 deep comparisons;
- about 20 to 30 atomic reference-count operations;
- 4 mutex locks;
- 4 vertices of 60 bytes, each with 4 uv slots that are computed even though the bunny uses one texture.

None of it is needed when nothing changes, which is the case for every bunny after the first.

### 2. The hexga code is very slow without optimizations (debug)

The math types are generic and built on traits and closures: `Vector` operations go through `Map`, array closures and conversion traits. At `-O0` nothing is inlined, so one `a + b * c` becomes dozens of function calls. The rendering code also leans on iterator chains and small trait methods.

Going from `-O0` to `opt-level = 1` makes `Draw.quad` 26 times faster (23.6 µs → 0.9 µs), and debug assertions and overflow checks stay on.

Engines like macroquad stay usable in debug partly because their hot path is plain, non-generic code (push 4 vertices into a `Vec`). Hexga's hot path pays for its abstractions at every call.

### 3. The dependencies are compiled without optimizations (debug)

`[profile.dev.package."*"]` has `opt-level` commented out, so wgpu, naga and wgpu-hal run unoptimized, validation included. Turning them on alone takes the submit from 46.6 ms to 9.2 ms.

### 4. The submit work grows with the quads (debug and release)

- **Upload:** all the geometry is uploaded every frame. That is 240 bytes per quad (60-byte vertices, because of 4 uv slots), about 5.8 MB per frame for 24 000 bunnies.
- **Uniforms:** each draw call creates a new uniform buffer and bind group every frame. This doesn't matter for the bunny mark (1 draw call), but it adds up with many state changes.
- **Backend:** GL through wgpu is the slowest path on Windows. DX12 and Vulkan are not enabled by default.

## Plan: faster without changing how the API is used

Ordered by gain for the effort. Steps 1 to 4 change no public API.

1. **Build profile (no code).**
   - In the workspace `Cargo.toml`, uncomment `opt-level = 2` under `[profile.dev.package."*"]`.
   - Optionally add `opt-level = 1` to `[profile.dev]`.

   Measured above: debug goes from 14 to 192 FPS at 1 500 bunnies, with assertions kept. The costs are a slower first build of the dependencies, and a debugger that steps less precisely through optimized code.
2. **Setters that don't clone (`ImmediateRenderBuilder`).**
   - Replace `map_draw_param` (clone, change, compare, replace) with "compare the one field, and if it differs, close the current draw call and change it in place".
   - Example: `set_textures` compares `params.last().textures` with the new value by reference. Nothing is cloned when it's equal.
3. **A "dirty" flag instead of comparing on each draw.**
   - The setters mark the parameters as changed.
   - `ensure_immediate_draw_call` appends to the last draw call while nothing changed: no clone, no comparison.
   - The `DrawParam` is cloned once per draw call, not per quad.
4. **One lock per draw instead of one per call.**
   - `Draw.draw(&drawable)` (and `Draw.quad`) locks `GRAPHICS` once and runs `draw_in` on the locked `Graphics`, instead of each inner call locking again.
   - Add a scope for loops: `Draw.batch(|draw| for b in &bunnies { draw.quad(...) })`.
   - Alternative: drawing is single-threaded, so `GRAPHICS` could be a thread-local `RefCell`. Borrowing a `RefCell` costs about 1 ns, against about 20 ns for a mutex lock.
5. **A quad path without save and restore.** `DrawQuad::draw_in` could call a renderer method that adds geometry with its textures (for example `geometry_with_textures(&textures, &vertices, &indices)`). The renderer then only switches the draw call when the textures differ. This removes the 2 extra `set_textures` per quad.
6. **A compact vertex for single-texture draws.** For example: position, color as `u8x4`, and one uv, about 24 bytes instead of 60. That is 2.5 times less to write and upload, and the uv loop over 4 slots disappears.
7. **Reused GPU memory.**
   - Keep the vertex, index and uniform buffers between frames and grow them only when needed (`queue.write_buffer`).
   - Pool the per-draw-call uniform bind groups.
8. **Faster backends.** Enable `gpu_backend_dx12` (Windows) and `gpu_backend_vulkan` by default, keeping GL as the fallback.
9. **Instanced sprites (new, optional API).**
   - Add a `Draw.sprites(&[Sprite])` or `SpriteBatch` path. Each sprite is one instance of about 32 bytes (rect, uv rect, color), drawn on a shared unit quad.
   - The CPU only copies the slice: 24 000 sprites are 768 KB per frame, and 100 000+ sprites become reachable.
   - `Draw.quad` stays as the simple immediate-mode API, and this becomes the fast path for many similar sprites.

Expected result after steps 2 to 5: `Draw.quad` should go from about 500 ns to tens of ns in release, so 24 000 bunnies would take a few ms of recording instead of 12 ms. Debug improves by the same factor. Step 1 is the biggest debug gain, and it is available now.

## How to measure

- `Diagnostics.frame_stats()` gives the FPS and UPS, and the average time to draw and update, over the last second. The bunny mark shows it in the window title.
- `Control + Shift + F12` (or `Diagnostics.export_profiler()`) writes `diagnostics/profiler/<launch>/` (the launch time of the app in UTC, ex: `2026-12-12_14-03-22`, then `_1`, `_2`... for the next exports of the same run), with:
  - `timeline.html`: open it in a browser; zoom with the wheel, drag to move, and a summary of each zone;
  - `samples.tsv`: the raw samples.
- The engine profiles each event, plus `graphics/begin_frame` and `graphics/end_frame`. App code can add its own zones with `Profiler.scope_with(ZoneName::Borrowed("game/physics"), |_| ...)`.

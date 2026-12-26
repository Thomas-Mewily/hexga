🚧 **Warning: Experimental Crate!** 🚧

This crate is currently in **beta** and **experimental**.
It is subject to **breaking changes** in future releases.
Use it at your own risk, and keep in mind that the API may change in future versions.

## HexGa Engine

The multi media hexga engine for making game and application.
Definitely not usable right now.
It's still very experimental/not finished, expect significant (breaking) changes.

## Platforms

- Windows, Linux and macOS: `cargo run`.
- The web: [how to compile for the web](how_to_compile_for_web_wasm.md).
- Android: [how to compile for Android](how_to_compile_for_android.md).

## Touch screens

- `Input.touchs()`: each finger. The mouse is one of them while its left button is down.
- `Input.gestures()`: what the fingers do together during the frame, to move a camera: `scroll`, `zoom` and `rotate`. See the
  example `gestures`. `CameraControl2D` and `CameraControl3D` already use it.
- Each one is also an event: `AppEventAction::Touch` and `AppEventAction::Gesture`.
- The ui takes the fingers over it (see `hexga_ui`).
- `CurrentWindow.safe_area()`: the part of the screen without the bar of the phone nor its keyboard, to draw the ui in it.

## Gamepads on Linux

The `gamepad` feature is enabled by default and needs the `libudev` development files on Linux. On Ubuntu or Debian, install them with:

```bash
sudo apt-get install libudev-dev
```

If you do not need gamepad input, disable the `gamepad` feature.

## Diagnostics

`Profiler.frame_stats()` gives the FPS, the UPS and the average time to draw and update over the
last second, displayed like `60 FPS (draw 1.20 ms) | 60 UPS (update 0.30 ms)`, and what was
allocated during that second: in memory (`memory`), on the gpu (`gpu`) and sent to the gpu
(`gpu_transfers`).

The allocations are counted like the ones of the memory (`Memory`, with the global allocator
`AllocDebug`, set by the feature `cpu_track_alloc`, enabled by default: disable it to use your own): both are an `AllocationTracker` (`cumulative_bytes()`, `active_bytes()`,
`peak_active_bytes()`...). `Gpu.active_bytes()` counts the buffers and the textures on the gpu,
`GpuMemory::Textures.active_bytes()` only the textures, and `Gpu.transfer_stats()` what was sent
to the gpu and read back from it. `AllocationStats::since` gives what was allocated between two
moments.

`Control + Shift + F12` sends a `ProfilerEvent` for each profiler (`ProfilerEvent::ALL`). Each run of
the app has its directory in `diagnostics`, named after its launch (in UTC, ex: `2026-12-12_14-03-22`),
in the app's working directory, with a directory for each kind of export inside. Every export of a run
goes there, even when the exports take a few seconds; exporting again gives `profiler_1`,
`alloc_1`... Open the `.html` pages in a browser:

- `diagnostics/<launch>/profiler/`: the zones, separators and logs of the profiler, `timeline.html`,
  and the raw `samples.tsv`.
- `diagnostics/<launch>/alloc/`: the counts of the allocations of the memory and of the gpu, and what was
  sent to the gpu, `summary.txt`.
- `diagnostics/<launch>/file_system/`: what the file system has under its current directory,
  `file_system.html` (with the content of the small files) and `file_system.json`.
- `diagnostics/<launch>/texture_packer/`: the textures on the gpu and how they are packed,
  `texture_packer.html`, `texture_packer.json`, and the pixels of each page, `page_<id>.png`.

The app can also send a `ProfilerEvent` itself, to export only a part: the timeline between
two times (the recorded ones: `ProfilerExport::time_range`), the files of one directory, or
one page of the texture packer (the valid ones: `TexturePacker.page_ids()`).
The shortcut can be changed through `WithAppShortcut`.

On the website, the examples have the same views live: the **Profiler**, **Files** and
**Textures** buttons. The Profiler shows the allocations of the cpu (memory) and of the gpu
under its title: active, per second and per frame.

The default native logger writes messages to `diagnostics/<launch>/logs/app.log` in the
same directory (`Path::log_path()`, see `PathDiagnostics` in `hexga_io`).
Its usual level and target filters still apply.

## Main Hexga crate

Check `hexga` : <https://crates.io/crates/hexga> if you are interested in a quick start, it regroup multiple hexga crates.

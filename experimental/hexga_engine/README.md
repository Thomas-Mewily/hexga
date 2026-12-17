🚧 **Warning: Experimental Crate!** 🚧

This crate is currently in **beta** and **experimental**.
It is subject to **breaking changes** in future releases.
Use it at your own risk, and keep in mind that the API may change in future versions.

## HexGa Engine

The multi media hexga engine for making game and application.
Definitely not usable right now.
It's still very experimental/not finished, expect significant (breaking) changes.

## Gamepads on Linux

The `gamepad` feature is enabled by default and needs the `libudev` development files on Linux. On Ubuntu or Debian, install them with:

```bash
sudo apt-get install libudev-dev
```

If you do not need gamepad input, disable the `gamepad` feature.

## Diagnostics

`Profiler.frame_stats()` gives the FPS, the UPS and the average time to draw and update over the
last second, displayed like `60 FPS (draw 1.20 ms) | 60 UPS (update 0.30 ms)`.

`Control + Shift + F12` sends a `ProfilerEvent` for each profiler (`ProfilerEvent::ALL`), and
each is exported in a new directory named after the time (in UTC, ex: `2026-12-12_14-03-22`),
in the app's working directory. Open the `.html` pages in a browser:

- `diagnostics/profiler/`: the zones, separators and logs of the profiler, `timeline.html`,
  and the raw `samples.tsv`.
- `diagnostics/alloc/`: the counts of the allocations, `summary.txt`.
- `diagnostics/file_system/`: what the file system has under its current directory,
  `file_system.html` (with the content of the small files) and `file_system.json`.
- `diagnostics/texture_packer/`: the textures on the gpu and how they are packed,
  `texture_packer.html`, `texture_packer.json`, and the pixels of each page, `page_<id>.png`.

The app can also send a `ProfilerEvent` itself, to export only a part: the timeline between
two times (the recorded ones: `ProfilerExport::time_range`), the files of one directory, or
one page of the texture packer (the valid ones: `TexturePacker.page_ids()`).
The shortcut can be changed through `WithAppShortcut`.

On the website, the examples have the same views live: the **Profiler**, **Files** and
**Textures** buttons.

The default native logger writes messages to `diagnostics/logs/<launch>.log` in the
same directory (`Path::log_path()`, see `PathDiagnostics` in `hexga_io`).
Its usual level and target filters still apply.

## Main Hexga crate

Check `hexga` : <https://crates.io/crates/hexga> if you are interested in a quick start, it regroup multiple hexga crates.

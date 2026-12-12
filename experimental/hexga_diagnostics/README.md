🚧 **Warning: Experimental Crate!** 🚧

This crate is currently in **beta** and **experimental**.
It is subject to **breaking changes** in future releases.
Use it at your own risk, and keep in mind that the API may change in future versions.

## HexGa Diagnostics

The diagnostics of an app, independent of the engine, through the `Diagnostics` singleton:

- **Frame rate**: `Diagnostics.frame_stats()` gives the FPS, the UPS and the average time to draw and update over the
  last second (displayed like `60 FPS (draw 1.20 ms) | 60 UPS (update 0.30 ms)`). The frames are measured with
  `Diagnostics.scope_with(FrameKind::Draw, |_| ...)`.
- **Profiler export**: `Diagnostics.export_profiler()` writes what the `hexga_profiler` singleton recorded in
  `diagnostics/profiler/<launch>/`: `timeline.html` (open it in a browser) and the raw `samples.tsv`.
  `Diagnostics.init_if_needed()` makes the profiler keep the last 10 seconds for it.
- **Log file**: `Diagnostics.log_path()` is `diagnostics/logs/<launch>.log`.

The files are named after the launch of the app, in UTC (ex: `2026-12-12_14-03-22`), with an increment if it already exists.

## Main Hexga crate

Check `hexga` : <https://crates.io/crates/hexga> if you are interested in a quick start, it regroup multiple hexga crates.

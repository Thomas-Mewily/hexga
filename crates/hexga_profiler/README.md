🚧 **Warning: Experimental Crate!** 🚧

This crate is currently in **beta** and **experimental**.
It is subject to **breaking changes** in future releases.
Use it at your own risk, and keep in mind that the API may change in future versions.

## HexGa Profiler

Profiling primitives for the HexGa ecosystem.

What was recorded can be exported as text with `ProfilerExport`, from the `Profiler` singleton or a `ProfilerZones`:
`to_timeline_html()` is a timeline to open in a browser, `to_tsv()` and `to_csv()` are the raw samples.

`separator("frame")` marks a named boundary without nesting the next zones. The timeline groups zones between boundaries
of the same name and can show log and allocation events on the same clock. `examples/timeline_events.rs` exports a sample
timeline; `examples/alloc.rs` shows allocation stacktraces. To track allocations, install `AllocTrackBytes` or `AllocDebug`
as the process global allocator. `Memory` reports allocation counts, byte totals, and live stacktraces when enabled.

Run `cargo run -p hexga_profiler --example console` in a terminal to enter `run 8`, `stats`, `stop`, or `help`.
On the website, the same example accepts commands in its console, records one frame per tick, and supports Pause,
Restart, and the Profiler timeline.

## Main Hexga crate

Check `hexga` : <https://crates.io/crates/hexga> if you are interested in a quick start, it regroup multiple hexga crates.

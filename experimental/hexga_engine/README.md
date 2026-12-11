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

`Control + Shift + F12` sends `ActionEvent::ExportProfiler` and writes the current
profiler histories as TSV under `diagnostics/profiler` in the app's working
directory. The shortcut can be changed through `WithAppShortcut`.

The default native logger appends messages to `diagnostics/logs/app.log` in the
same directory. Its usual level and target filters still apply.

## Main Hexga crate

Check `hexga` : <https://crates.io/crates/hexga> if you are interested in a quick start, it regroup multiple hexga crates.

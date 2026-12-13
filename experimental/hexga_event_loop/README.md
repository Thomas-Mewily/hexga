🚧 **Warning: Experimental Crate!** 🚧

This crate is currently in **beta** and **experimental**.
It is subject to **breaking changes** in future releases.
Use it at your own risk, and keep in mind that the API may change in future versions.

## HexGa Event Loop

The multi media hexga event loop for making game and application.
HexGa Event Loop is minimal, it know nothings about graphics/rendering for example.

## Gamepads on Linux

The `gamepad` feature is enabled by default and needs the `libudev` development files on Linux. On Ubuntu or Debian, install them with:

```bash
sudo apt-get install libudev-dev
```

If you do not need gamepad input, disable the `gamepad` feature.

## Third-party assets

The cursors the system doesn't have are the ones of Chromium: the `Pan*` ones everywhere, and on Windows also grab, zoom,
copy... Copyright 2015 The Chromium Authors, BSD 3-Clause license. See [`assets/cursors`](assets/cursors/README.md). A program distributed with them has to
reproduce this notice and [the license](assets/cursors/LICENSE).

## Main Hexga crate

Check `hexga` : <https://crates.io/crates/hexga> if you are interested in a quick start, it regroup multiple hexga crates.

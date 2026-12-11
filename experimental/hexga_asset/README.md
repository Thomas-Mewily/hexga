🚧 **Warning: Experimental Crate!** 🚧

This crate is currently in **beta** and **experimental**.
It is subject to **breaking changes** in future releases.
Use it at your own risk, and keep in mind that the API may change in future versions.

## HexGa Asset

A crossplatform way to load file, and factorize them into asset, and hot reload them.

### File, Asset

All of them have a path in a file system, and are saved when they are dropped if they changed (see [`Persistent`]).

- [`File`]: a value and the path of its file. It is not shared: two `File` can use the same file.
- [`Asset`]: a value shared by path (the same file is always the same asset), behind a lock, managed by [`Assets`]: it can be
  hot reloaded, auto saved, and has a lifetime.
<!-- AssetCow was disabled because it is currently unused:
- [`AssetCow`]: a `File` shared like an `Arc`, copied when edited. It is not shared by path, reading it doesn't lock, and it can't be hot reloaded.
-->

## Main Hexga crate

Check `hexga` : <https://crates.io/crates/hexga> if you are interested in a quick start, it regroup multiple hexga crates.

🚧 **Warning: Experimental Crate!** 🚧

This crate is currently in **beta** and **experimental**.
It is subject to **breaking changes** in future releases.
Use it at your own risk, and keep in mind that the API may change in future versions.

# HexGa IO Macro

Proc macros for `hexga_io`, to embed files in the binary. Use them from `hexga_io` (or `hexga_asset`, `hexga`):

- `map_on_file!("path", my_macro)`: calls `my_macro!("path", include_bytes!(...))`.
- `map_on_dir!("dir", my_macro)`: the same for every file of the directory, recursively.
- `include_file_for_wasm!("path")` / `include_dir_for_wasm!("dir")`: on the web, interns them in the current file system
  (in memory there). Elsewhere, nothing is embedded.

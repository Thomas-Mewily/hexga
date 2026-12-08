🚧 **Warning: Experimental Crate!** 🚧

This crate is currently in **beta** and **experimental**.
It is subject to **breaking changes** in future releases.

## HexGa Engine Core

The part of `hexga_engine` that holds no singleton.

Everything a singleton needs (`Draw`, `Input`, `CurrentWindow`, the main loop...) lives in `hexga_engine`, which depends on this crate and re-exports what it moved here.

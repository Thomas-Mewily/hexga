# TODO don't work yet


# Compile `engine_test` for the web

`engine_test` is a binary (`fn main()`), so it is built with [Trunk](https://trunkrs.dev), not `wasm-pack` (which is for libraries exporting functions to JavaScript).

## Setup (once)

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
```

Trunk downloads the `wasm-bindgen` CLI matching the version in `Cargo.lock` by itself.

Don't change the default host (`rustup set default-host ...`): the target is given per build, Trunk passes `--target wasm32-unknown-unknown` itself.

## Run in the browser

From `tmp/engine_test`:

```sh
trunk serve web/index.html --open
```

It builds in debug, serves the app on <http://127.0.0.1:8080> and rebuilds when a file changes.

## Build the files to host

From `tmp/engine_test`:

```sh
trunk build web/index.html --release
```

The site is written to `tmp/engine_test/dist/` (`index.html`, the `.wasm` and its JavaScript glue).
Serve this folder with any static http server: opening `dist/index.html` directly from the disk (`file://`) doesn't work, the browser only loads wasm over http.

## How it works

- [`index.html`](index.html) tells Trunk what to build:
  `<link data-trunk rel="rust" href="../Cargo.toml" data-bin="engine_test" />`.
  `href` is needed because `index.html` is in `web/`: without it, Trunk looks for `web/Cargo.toml`.
- Trunk compiles the binary for `wasm32-unknown-unknown`, runs `wasm-bindgen`, and generates the JavaScript that loads the wasm and calls `main`.
- The engine adds its canvas at the end of `<body>` (winit `with_append(true)`), so the page needs nothing else.
- The browser must support WebGPU or WebGL2 (recent Chrome, Edge or Firefox).

## Current status (2026-12-01)

The wasm build doesn't compile yet: `hexga_io` fails before the engine is reached.

```text
error[E0277]: `(dyn file_system::FileSystemDyn + 'static)` cannot be shared between threads safely
   --> experimental\hexga_io\src\fs\current.rs:16:16
```

`static GLOBAL: LazyLock<FsCwd>` needs `Sync`, but `FileSystemDyn` only requires `Async`, which doesn't include `Sync` on wasm.
The crates depending on `hexga_io` (`hexga_asset`, `hexga`, the engine...) were not compiled for wasm yet, so they may have more errors once it is fixed.

To check the wasm build without Trunk:

```sh
cargo build -p engine_test --target wasm32-unknown-unknown
```

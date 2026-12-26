# How to compile for the web

Run the commands from the root of the repository. They build the bunny mark, shown by [`examples/web/index.html`](examples/web/index.html).

## Setup (once)

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked wasm-bindgen-cli --version 0.2.125
```

`wasm-bindgen-cli` must have the same version as `wasm-bindgen` in `Cargo.lock`.

## 1. Compile to `.wasm`

```sh
cargo build -p hexga_engine --example crab_mark --target wasm32-unknown-unknown --release
wasm-bindgen --target web --no-typescript --out-dir experimental/hexga_engine/examples/web target/wasm32-unknown-unknown/release/examples/crab_mark.wasm
```

This writes two files in `examples/web/`:

- `crab_mark_bg.wasm`: your program.
- `crab_mark.js`: the JavaScript that loads it and connects it to the browser.

## 2. Load the `.wasm`

The smallest page that runs it:

```html
<!DOCTYPE html>
<style>body { margin: 0 } canvas { display: block; width: 100vw; height: 100vh }</style>
<body>
  <script type="module">
    import init from "./crab_mark.js";
    init(); // Loads crab_mark_bg.wasm and runs `main`.
  </script>
</body>
```

The engine adds its own `<canvas>` to `<body>`.

## 3. Run it

A browser doesn't load `.wasm` from `file://`, so serve the folder over HTTP:

```sh
npx serve experimental/hexga_engine/examples/web
```

## Export

Upload `index.html`, `crab_mark.js` and `crab_mark_bg.wasm` to any web host.

## Your own game

- Build with `-p my_game` instead of `-p hexga_engine --example crab_mark`. The `.wasm` is then `target/wasm32-unknown-unknown/release/my_game.wasm`, and the page imports `./my_game.js`.
- The browser has no disk: the file system (`Fs`) is in memory, and starts empty. Embed your assets in it at the start of `main` with `wasm_embbed_dir!` (preferred), then load them like on desktop:

  ```rust
  #[hexga_engine::main]
  async fn main() {
      wasm_embbed_dir!("asset"); // every file of `asset/`, recursively
      let hero = Texture::load("asset/hero").expect("failed to read the hero");
      // ...
  }
  ```

  - The first path is relative to the folder of your crate (its `Cargo.toml`). A second one gives where to write them in `Fs`, if your code reads them from another path: `wasm_embbed_dir!("asset", "experimental/hexga_engine/asset")` in the examples of `hexga_engine`, run from the root of the repository.
  - Only on the web and on Android: elsewhere it is not compiled, nothing is embedded, and the files are read from the disk.
  - `wasm_embbed_file!("asset/hero.png")` does the same for one file. `embbed_dir!` and `embbed_file!` do it on every platform, and return an `IoResult` instead of panicking.
  - The bytes stay in the binary: they are not copied in memory.
  - Without the file system, you can still use the bytes directly: `Texture::load_from_bytes_with_extension(include_bytes!("hero.png"), Some("png"))`.

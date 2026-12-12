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
cargo build -p hexga_engine --example bunny_mark --target wasm32-unknown-unknown --release
wasm-bindgen --target web --no-typescript --out-dir experimental/hexga_engine/examples/web target/wasm32-unknown-unknown/release/examples/bunny_mark.wasm
```

This writes two files in `examples/web/`:

- `bunny_mark_bg.wasm`: your program.
- `bunny_mark.js`: the JavaScript that loads it and connects it to the browser.

## 2. Load the `.wasm`

The smallest page that runs it:

```html
<!DOCTYPE html>
<style>body { margin: 0 } canvas { display: block; width: 100vw; height: 100vh }</style>
<body>
  <script type="module">
    import init from "./bunny_mark.js";
    init(); // Loads bunny_mark_bg.wasm and runs `main`.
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

Upload `index.html`, `bunny_mark.js` and `bunny_mark_bg.wasm` to any web host.

## Your own game

- Build with `-p my_game` instead of `-p hexga_engine --example bunny_mark`. The `.wasm` is then `target/wasm32-unknown-unknown/release/my_game.wasm`, and the page imports `./my_game.js`.
- The browser has no disk, so `Texture::load` panics. Embed your files instead:

  ```rust
  let texture = Texture::load_from_bytes_with_extension(include_bytes!("hero.png"), Some("png"))
      .expect("bad image");
  ```

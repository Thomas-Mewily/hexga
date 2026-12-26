> [!IMPORTANT]  
> This was 100% written by an LLM, same for the code for the hexga_website_generator crate.

# Hexga website generator

Generates the website of the Hexga crates in `docs/`, and publishes it on GitHub Pages: https://thomas-mewily.github.io/hexga/

It has a home page with every example of every crate (a gallery, filtered by kind or name), a page per crate (readme, examples, dependencies), a page per example (its source, and the example running in the
browser, its screenshot or its output; the console ones run in a terminal), a search, and a dark / light theme.

## Commands

```bash
# Local. Generate everything: builds and runs every edited example (screenshots, browser builds)
cargo run -p hexga_website_generator --release -- --edited --background

# Publish: Generate everything, then publish it on GitHub Pages (pushes the `gh-pages` branch)
cargo run -p hexga_website_generator --release -- --publish --background
cargo run -p hexga_website_generator --release -- --edited --publish --background

# To test locally the website, use a local dev server, like
npx serve 

# other:

# Only rewrite the pages, without running anything (after editing a readme or the style)
cargo run -p hexga_website_generator --release -- --no-run

# Only run the examples of some crates (the others keep their last capture)
cargo run -p hexga_website_generator --release -- hexga_engine hexga_io

# Only rebuild and run one example (even if its file was not edited), the others keep their last capture
cargo run -p hexga_website_generator --release -- --example crab_mark

# Only rebuild and run the examples edited since their last run (or never run), the others keep their last capture
cargo run -p hexga_website_generator --release -- --edited

# Faster: don't build the examples for the browser
cargo run -p hexga_website_generator --release -- --no-wasm

# Faster, and without opening any window: don't run the visual examples to take their screenshot (they keep the old one)
cargo run -p hexga_website_generator --release -- --edited --no-thumbnail

# Publish the pages again, with what was captured before
cargo run -p hexga_website_generator --release -- --no-run --publish

# Publish even if the `gh-pages` branch holds something else than the website (it is lost)
cargo run -p hexga_website_generator --release -- --publish --force

# Keep using the computer (ex: playing) meanwhile: the windows of the examples open behind, without the focus
cargo run -p hexga_website_generator --release -- --publish --background
```

| Option | |
|---|---|
| `CRATE...` | Only runs the examples of these crates, the others keep what was captured before. |
| `--no-run` | Runs nothing: only writes the pages again (after changing a readme or the style). |
| `--no-wasm` | Doesn't build the examples for the browser (faster). |
| `--no-thumbnail` | Doesn't run the visual examples to take their screenshot: only builds them for the browser. They keep the screenshot they had, and the next `--edited` without this option takes the new one. A new example has no screenshot until then. The console examples still run, to show their output. |
| `--edited` | Only rebuilds and runs the examples whose file is newer than their last capture (or that were never run). Only the example's own file counts: after changing a crate it uses, run it without `--edited`. Combines with `CRATE...`. |
| `--example NAME` | Only rebuilds and runs the examples with this name, edited or not. Can be repeated, and combines with `CRATE...`. |
| `--out DIR` | Writes the website elsewhere than `docs/`. |
| `--publish` | Then pushes it to the `gh-pages` branch of GitHub, replacing it (see below). |
| `--force` | With `--publish`: replaces the branch even if it is not a website published by the generator. |
| `--background` | Opens the windows of the visual examples behind the other ones, without taking the focus: to keep using the computer meanwhile. A game in exclusive fullscreen may still be minimized when they open (borderless is fine), and it can stutter while the examples build and run. |

Building for the browser needs `wasm32-unknown-unknown` and `wasm-bindgen-cli` (see
[`how_to_compile_for_web_wasm.md`](../experimental/hexga_engine/how_to_compile_for_web_wasm.md)). Without them, the
visual examples cannot be built. Install both before generating the site, or use `--no-wasm` to generate screenshot-only pages.

## Console examples in the browser

They need another target, `rustup target add wasm32-wasip1` (without it, the website only shows their output). The same program
runs, without any change: `println!` (with the ANSI colors, `\r`...), `stdin`, `thread::sleep` / `Time::sleep`, the clocks and
the files work. It can be paused at its next call to one of them (its clock stops too), and restarted.

- It runs in a worker, with the part of WASI that `std` needs: [`src/console-worker.js`](src/console-worker.js).
- To block it (`sleep`, `stdin`, pause), it sends a synchronous request that a service worker answers later:
  [`src/console-sw.js`](src/console-sw.js). It needs `https` or `localhost`, and doesn't work in the private windows of Firefox.
- The terminal is [`src/console.js`](src/console.js).
- Its disk is in memory, with the files of the `examples` folder of the crate. It is empty again after a restart.
- No threads, no process. An example that doesn't build for WASI only shows its output.

## Publishing

- `docs/` is not committed (about 120 MB). `--publish` pushes it to the `gh-pages` branch instead, as a single commit that
  replaces the previous one, so the repository doesn't grow. Your working tree and branches are not touched.
- It refuses to replace a `gh-pages` branch it didn't publish itself, unless `--force` is given.
- The branch gets a `README.md` with the url of the website, from [`gh-pages-README.md`](gh-pages-README.md).
- Once, on GitHub: Settings > Pages > Deploy from a branch > `gh-pages`, `/ (root)`.

## Configure

Everything is in [`src/config.rs`](src/config.rs): the crates shown, the screenshot size and delay, the output folder,
the branch the source links point to (`main`), the publish branch and remote, the url of the website...

## Screenshots of the engine

Any `hexga_engine` app can take a screenshot of itself and exit:

| Variable | |
|---|---|
| `HEXGA_SCREENSHOT` | The path of the png to write. |
| `HEXGA_SCREENSHOT_DELAY` | Seconds to wait after the first frame (default `1`). |
| `HEXGA_SCREENSHOT_SIZE` | The window size, like `960x540` (default: the app's size). |
| `HEXGA_SCREENSHOT_BACKGROUND` | Set (and not `0`) to open the window behind the other ones, without taking the focus (what `--background` does). |

# Hexga website generator

Generates the static website of the Hexga crates in `docs/`:

- a page for each crate: its `README.md`, its `website.md` (if there is one), links to crates.io, docs.rs and GitHub, and its examples;
- a page for each example, opened over the page of its crate at `<crate>/#example=<name>` (close it with ✕, Escape, or Back): its source on the left, and on the right:
  - a visual example running in the browser, with its window title. Pause, Restart, Log (its console), Profiler (the timeline of the engine), Fullscreen. Drag the bar between the source and the example to resize it;
  - or its screenshot, if it doesn't build for the web;
  - or the output of a console example.
- on every page: a search of the crates, examples, mods, traits, types and functions (`/` or `Ctrl+K`, each kind can be unticked, the items open on docs.rs); and a dark / light theme button.

## Generate

From anywhere in the workspace:

```sh
cargo run -p hexga_website_generator
```

It builds and runs every example: a visual one opens its window, is captured after 1 second, and closes.

| Option | |
|---|---|
| `CRATE...` | Only runs the examples of these crates, the others keep what was captured before. |
| `--no-run` | Runs nothing: only writes the pages again (after changing a readme or the style). |
| `--no-wasm` | Doesn't build the visual examples for the browser (faster). |
| `--out DIR` | Writes the website elsewhere than `docs/`. |

Building for the browser needs the setup of [`how_to_compile_for_web.md`](../experimental/hexga_engine/how_to_compile_for_web.md) (`wasm32-unknown-unknown` and `wasm-bindgen-cli`).
Without it, the visual examples only show their screenshot.

## Configure

Everything is in [`src/config.rs`](src/config.rs): the crates shown (`hexga` and `hexga_...`, without `publish = false` and `tmp/`), the size of the screenshots (960 x 540), the delay before the screenshot, the output folder...

## Publish with GitHub Pages

`docs/` is ignored by git: it weighs about 120 MB (mostly the examples built for the browser), and committing it at each
generation would make the repository grow forever. Publish it to a branch without history instead (not set up yet).

## Screenshots of the engine

Any app of `hexga_engine` can take a screenshot of itself and exit, with environment variables:

| Variable | |
|---|---|
| `HEXGA_SCREENSHOT` | The path of the png to write. |
| `HEXGA_SCREENSHOT_DELAY` | Seconds to wait after the first frame (default `1`). |
| `HEXGA_SCREENSHOT_SIZE` | The size of the window, like `960x540` (default: the size of the app). |

> [!IMPORTANT]  
> This was 100% written by an LLM, same for the hexga_website_generator

# Hexga website generator

Generates the static website of the Hexga crates in `docs/`:

- a page for each crate: its `README.md`, its `website.md` (if there is one), links to crates.io, docs.rs and GitHub, and its examples;
- a page for each example, opened over the page of its crate at `<crate>/#example=<name>` (close it with ✕, Escape, or Back): its source on the left, and on the right:
  - a visual example running in the browser, with its window title. Pause, Restart, Log (its console), Profiler (the timeline of the engine), Fullscreen. Drag the bar between the source and the example to resize it;
  - or its screenshot, if it doesn't build for the web;
  - or the output of a console example.
- on the home page: how the crates relate (the graph of their dependencies: point at a crate to see what it uses and what uses it); on a crate page, the crates it uses and the ones that use it;
- on every page: a search of the crates, examples, mods, traits, types and functions (`/` or `Ctrl+K`, each kind can be unticked, the items open on docs.rs); and a dark / light theme button; a footer with the license, the date and the commit the website was built from; and the tags of the link previews (Open Graph), with a screenshot when there is one.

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
| `--publish` | Then pushes it to the branch `gh-pages` of GitHub, replacing it (see below). |
| `--force` | With `--publish`: replaces the branch even if it is not a website published by the generator. |

Building for the browser needs the setup of [`how_to_compile_for_web_wasm.md`](../experimental/hexga_engine/how_to_compile_for_web_wasm.md) (`wasm32-unknown-unknown` and `wasm-bindgen-cli`). The examples are built with `--release`.
Without it, the visual examples only show their screenshot.

## Configure

Everything is in [`src/config.rs`](src/config.rs): the crates shown (`hexga` and `hexga_...`, without `publish = false` and `tmp/`), the size of the screenshots (960 x 540), the delay before the screenshot, the output folder...

## Publish with GitHub Pages

`docs/` is ignored by git: it weighs about 120 MB (mostly the examples built for the browser), and committing it at each
generation would make the repository grow forever. Instead, `--publish` pushes it to its own branch:

```sh
cargo run -p hexga_website_generator -- --publish            # generates everything, then publishes
cargo run -p hexga_website_generator -- --no-run --publish   # publishes the pages again, with what was captured before
```

- The branch `gh-pages` of `origin` is replaced each time by a single commit without parent, holding only the website: its
  old versions are not kept, so the repository doesn't grow. Your working tree, index and local branches are not touched
  (the commit is made with a temporary index).
- The branch is only replaced if it doesn't exist yet or holds a website published like this: if it has other commits
  (like code pushed to it by mistake), `--publish` stops instead of losing them. `--force` replaces it anyway.
- The links to the source code still point to the branch `main` (`BRANCH` in `src/config.rs`), even if a file is not there yet.
- Once, on GitHub: Settings > Pages > Build and deployment > Deploy from a branch > `gh-pages`, `/ (root)`. The website is then
  at https://thomas-mewily.github.io/hexga/ (`SITE_URL` in `src/config.rs` if it moves: the link previews need it).
- The branch gets a `README.md` with the url of the website, from [`gh-pages-README.md`](gh-pages-README.md) (`{title}`, `{url}`, `{repository}` and `{generator}` are replaced).
- The branch and the remote are `PUBLISH_BRANCH` and `PUBLISH_REMOTE` in `src/config.rs`.

## Screenshots of the engine

Any app of `hexga_engine` can take a screenshot of itself and exit, with environment variables:

| Variable | |
|---|---|
| `HEXGA_SCREENSHOT` | The path of the png to write. |
| `HEXGA_SCREENSHOT_DELAY` | Seconds to wait after the first frame (default `1`). |
| `HEXGA_SCREENSHOT_SIZE` | The size of the window, like `960x540` (default: the size of the app). |

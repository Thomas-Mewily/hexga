# How to hot reload code

With hot reload, you edit the code of a running app, save, and the app picks up the new code without restarting and without losing its state (windows, assets, game state...).

## Quick start

1. Install the Dioxus CLI (`dx`), at a version matching `dioxus-devtools` / `subsecond` (`0.7`):

   ```sh
   cargo install dioxus-cli
   ```

2. Run your app with `dx` instead of `cargo run`:

   ```sh
   dx serve --hotpatch
   ```

   For an example of this crate: `dx serve --hotpatch --package engine_test`.

3. Edit the event handler code (an `update`, a `draw`, the code they call...) and save: the next event runs the new code.

## How it works

The `hot_reload` feature is enabled by default in `hexga_engine`, which forwards it to `hexga_event_loop`. It uses two crates:

- [`subsecond`](https://crates.io/crates/subsecond): the hot patching runtime. `subsecond::call(f)` calls `f` through a jump table, so `f` and every function it calls run their newest patched version.
- [`dioxus-devtools`](https://crates.io/crates/dioxus-devtools): `dioxus_devtools::connect_subsecond()` connects the app to `dx`. `dx` gets the patches from it and applies them.

The event loop does both for you:

- When the event loop starts, it calls `dioxus_devtools::connect_subsecond()`.
- Every event goes to your event handler through `subsecond::call(...)`.

`dx serve --hotpatch` watches the sources. When you save, it compiles only the changed functions into a small patch library and sends it to the running app. The next call through `subsecond::call` jumps to the new code.

Run without `dx` (a plain `cargo run`), the connection does nothing and `subsecond::call` simply calls the function. The cost is tiny, but you can disable the feature for release builds:

```toml
hexga_engine = { version = "...", default-features = false, features = [ ... ] } # everything but "hot_reload"
```

The same idea, written by hand (here with macroquad):

```rust
async fn main() {
    dioxus_devtools::connect_subsecond();
    loop {
        subsecond::call(frame); // `frame` and what it calls are hot reloaded
        next_frame().await
    }
}
```

## Limitations

- **No `rust-lld` without a flavor (Windows).** `dx serve --hotpatch` puts itself in as the linker (to keep the object files for the patches), then calls the configured one. With `linker = "rust-lld.exe"` in `.cargo/config.toml` (the workspace sets it for faster links), `rust-lld` gets no flavor and fails with `lld is a generic driver ... Invoke ... lld-link (Windows)`. A project without this setting (using the default MSVC `link.exe`) works. While hot reloading, comment out that `linker` line, or give the flavor: `rustflags = ["-C", "linker-flavor=lld-link"]` (untested).

- **Code only, not data layout.** Changing a function body works. Changing a struct's fields, an enum's variants, or the size or alignment of a type kept alive between calls doesn't: the running app still holds the old layout. Restart for those changes (`dx` rebuilds the whole app when it can't patch).
- **Only code reached through `subsecond::call`.** Here that means your event handler and everything it calls. The code that runs once before the event loop (the `main` setup, the init closure) isn't re-run.
- **Statics and thread locals** keep their old value and aren't re-initialised.
- `main` itself, and code inside the `hexga_*` crates you didn't edit, are patched only if `dx` sees them change.
- Platforms: desktop (Windows, Linux, macOS), Android, iOS and WASM as supported by `subsecond`. It is still an alpha.

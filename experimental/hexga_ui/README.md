🚧 **Warning: Experimental Crate!** 🚧

This crate is currently in **beta** and **experimental**.
It is subject to **breaking changes** in future releases.
Use it at your own risk, and keep in mind that the API may change in future versions.

## HexGa Ui

An immediate mode user interface for any `Drawer` of `hexga_draw`, without any rendering api.

- **Units that depend on the screen**: a `UiFloat` is made of pixels, of units of the world, and of parts of the monitor, the window
  and the viewport. Ex: a text as big on every screen whatever the size of the window, a margin of 8 pixels, a panel of a third of the
  window. `UiVec` and `UiRect` are the same in two dimensions. They are converted with a `UiResolution` (`GetUiResolution`).
- **`UiDrawer`**: a drawer that lays out the ui (ex: `Draw` in `hexga_engine`). The elements of a container follow each other
  along its axis (`UiSeparatorAxis`), or are placed by hand with `ui_set_next`. It also knows the input (`UiInput`).
- **Elements** (`UiElement`): `UiButton`, `UiCheckbox`, `UiRadio`, `UiProgressBar`, `UiSeparator`, `UiMargin` (`with_margin`),
  `UiList` (elements of any size) and `UiFixedList` (elements of a fixed size: only the visible ones are drawn). Each one gives a
  `UiOutput`.

```ignore
let ui = &mut Draw;
let mut panel = ui.ui_panel(UiVec::new(UiFloat::monitor_min(0.3), UiFloat::ZERO), UiSeparatorAxis::Y);
if panel.ui_button().value.is_clicked() {
    clicks += 1;
}
panel.ui_checkbox(&mut sound);
panel.ui_add(UiProgressBar::new(0.7));
```

See the `widgets` example: `cargo run -p hexga_ui --example widgets`.

```rust
use hexga_ui::prelude::*;
use hexga_math::prelude::*;

// 10% of the height of a 1920x1080 monitor, minus 8 pixels.
let height = UiFloat::monitor_min(0.1) - UiFloat::pixel(8.);
let scale = UiResolution { monitor: vec2(1920., 1080.), window: vec2(800., 600.), viewport: vec2(400., 600.), pixel_per_unit: vec2(50., 50.) };
assert_eq!(height.to_pixel_in(&scale), 100);
```

🚧 **Warning: Experimental Crate!** 🚧

This crate is currently in **beta** and **experimental**.
It is subject to **breaking changes** in future releases.
Use it at your own risk, and keep in mind that the API may change in future versions.

## HexGa Ui

The units of a user interface that depend on the screen, for any `Drawer` of `hexga_draw`, without any rendering api:

- `UiNumber`: a length made of pixels, of units of the world, and of parts of the monitor, the window and the viewport.
- `VecUi` and `RectUi`: the same in two dimensions.
- `UiScale`: what they are converted with, given by `GetUiScale` (ex: `Draw.ui_scale()` in `hexga_engine`).

They are defined in `hexga_draw`, and re-exported here.

```rust
use hexga_ui::prelude::*;
use hexga_math::prelude::*;

// 10% of the height of a 1920x1080 monitor, minus 8 pixels.
let height = UiNumber::monitor_min(0.1) - UiNumber::pixel(8.);
let scale = UiScale { monitor: vec2(1920., 1080.), window: vec2(800., 600.), viewport: vec2(400., 600.), pixel_per_unit: vec2(50., 50.) };
assert_eq!(height.to_pixel_in(&scale), 100);
```

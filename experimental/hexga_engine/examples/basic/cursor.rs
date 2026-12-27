//! All the mouse cursors: a grid with one cell per [`CursorIcon`].
//!
//! Hover a cell to get its cursor: its name is in the window title. The cells in blue are the `Pan*` ones, shown by web
//! browsers while scrolling with the middle button: hold the middle button anywhere and move the mouse to see them in
//! action.
//!
//! Each cell also shows a default image of its cursor, bundled with the engine (see [`CursorIcon::to_image`]): for the cursors the system draws itself, it is what they look like, not exactly what the
//! system draws.
//!
//! Some cursors look the same, or fall back to the default one, depending on the platform.
//!
//! **Up / Down** change the size of the cursors, **R** goes back to the size of the system. On Windows every cursor
//! changes, elsewhere only the bundled ones (of Chromium): the system draws its own at its size.
//!
//! **S** switches to the cursor drawn by the engine (see [`CurrentCursor::set_software`]): the circle under the mouse then
//! stays on its tip, instead of being a frame behind the cursor of the system.
//!
//! The controls are also in the window title.
//!
//! Run with `cargo run -p hexga_engine --example cursor`
use hexga_engine::event_loop::window::{CursorIcon, WindowableNative};
use hexga_engine::prelude::*;

const COLUMNS: usize = 8;
/// In pixels: closer than this to where the scroll started, it doesn't scroll.
const DEAD_ZONE: float = 16.0;
/// How much the size changes each time.
const SIZE_STEP: float = 0.25;
const CONTROLS: &str = "Hover: cursor | Middle drag: pan | Up/Down: size | R: system size | S: software cursor";

/// The cursor while scrolling with the middle button, the mouse being `offset` pixels away from where it started (y goes
/// down).
fn pan_cursor(offset: Vec2) -> CursorIcon {
    if offset.length() < DEAD_ZONE {
        return CursorIcon::PanMiddle;
    }
    CursorIcon::pan_towards(offset)
}

#[hexga_engine::main]
async fn main() {
    let mut title = String::new();

    let rows = CursorIcon::ALL.len().div_ceil(COLUMNS);
    // The window is 2 units wide and 2 units high.
    let cell_size = vec2(2.0 / COLUMNS as float, 2.0 / rows as float);
    let margin = vec2(0.01, 0.01);
    let mut cursor = CursorIcon::Default;
    // Where the scroll with the middle button started, in pixels.
    let mut scroll_start = None;
    // The image of each cursor (all of them are bundled)
    let sprites: Vec<Option<Texture>> = CursorIcon::ALL.into_iter().map(|icon| icon.to_image().map(|cursor| Texture::from(&cursor.image))).collect();

    loop {
        AppLoop.next_frame().await;

        let window = CurrentWindow.size().to_float();
        let mouse = Input.mouse_pos();
        // From the top left, like the grid.
        let column = (mouse.x / window.x.max(1.0) * COLUMNS as float) as usize;
        let row = (mouse.y / window.y.max(1.0) * rows as float) as usize;
        let index = Some(row * COLUMNS + column).filter(|&index| column < COLUMNS && index < CursorIcon::ALL.len());

        if Input.is_pressed(MouseButton::Middle) {
            scroll_start = Some(mouse);
        }
        if !Input.is_down(MouseButton::Middle) {
            scroll_start = None;
        }
        // While scrolling, the cells are not hovered.
        let hovered = index.filter(|_| scroll_start.is_none());
        let icon = match scroll_start {
            Some(start) => pan_cursor(mouse - start),
            None => hovered.map_or(CursorIcon::Default, |index| CursorIcon::ALL[index]),
        };

        if icon != cursor {
            cursor = icon;
            CurrentWindow.set_cursor(icon);
        }

        if Input.is_pressed(KeyCode::Up) {
            CurrentCursor.set_scale(CurrentCursor.scale() + SIZE_STEP);
        }
        if Input.is_pressed(KeyCode::Down) {
            CurrentCursor.set_scale(CurrentCursor.scale() - SIZE_STEP);
        }
        if Input.is_pressed(KeyCode::R) {
            CurrentCursor.reset_scale();
        }
        if Input.is_pressed(KeyCode::S) {
            let software = !CurrentCursor.is_software();
            CurrentCursor.set_software(software);
        }

        let drawn_by = if CurrentCursor.is_software() { "engine" } else { "system" };
        let new_title = format!("{} x{:.2} (system x{:.2}, drawn by the {drawn_by}) | {CONTROLS}", cursor.name(), CurrentCursor.scale(), CurrentCursor.system_scale());
        if new_title != title {
            title = new_title;
            CurrentWindow.set_title(title.clone());
        }

        Draw.set_sampler(Sampler::NEAREST);
        for (i, icon) in CursorIcon::ALL.into_iter().enumerate() {
            let top_left = vec2(-1.0 + (i % COLUMNS) as float * cell_size.x, 1.0 - (i / COLUMNS) as float * cell_size.y);
            let bottom_left = top_left - vec2(0.0, cell_size.y);
            let color = if hovered == Some(i) {
                Color::ORANGE
            } else if icon.name().starts_with("pan-") {
                Color::rgb(0.15, 0.22, 0.4)
            } else {
                Color::rgb(0.2, 0.2, 0.2)
            };
            Draw.quad().pos(bottom_left + margin).size(cell_size - margin * 2.0).color(color);

            // Its image, centered, at the size of the cursors (in pixels, like the system draws them)
            if let Some(sprite) = &sprites[i] {
                let size = sprite.size().to_float() * CurrentCursor.scale() * 2.0 / window.max(Vec2::ONE);
                let center = bottom_left + cell_size / 2.0;
                Draw.quad().pos(center - size / 2.0).size(size).texture(sprite);
            }
        }

        // A dot where the scroll started.
        if let Some(start) = scroll_start {
            let center = vec2(start.x / window.x.max(1.0) * 2.0 - 1.0, 1.0 - start.y / window.y.max(1.0) * 2.0);
            let radius = vec2(10.0 / window.x.max(1.0), 10.0 / window.y.max(1.0));
            Draw.ellipse().center(center).radius(radius);
        }

        // Under the mouse: on the tip of the cursor drawn by the engine, a frame behind the one of the system.
        //let _red = Draw.scope_color(Color::RED);
        //Draw.ellipse().center(Input.mouse_pos_world()).radius(vec2(16.0 / window.x.max(1.0), 16.0 / window.y.max(1.0)));
    }
}

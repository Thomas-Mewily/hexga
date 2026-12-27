//! A viewport in `hexga_ui`: a part of the screen that shows a world through a camera.
//!
//! - Drag the viewport to move its camera, the wheel zooms at the cursor.
//! - On a touch screen: a finger moves it, two fingers zoom and rotate it.
//!
//! Run with `cargo run -p hexga_ui --example viewport`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: viewport".to_string());
    // Set at the first frame, from the size of the screen.
    let mut camera = None;
    // Where, and their color.
    let things = [
        (vec2(-3., 0.), Color::rgba(0.4, 0.8, 0.4, 1.)),
        (vec2(-1., 2.), Color::rgba(0.5, 0.4, 0.7, 1.)),
        (vec2(2., -1.), Color::rgba(0.85, 0.3, 0.2, 1.)),
        (vec2(4., 3.), Color::rgba(0.9, 0.7, 0.25, 1.)),
    ];

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        // 12 cells in the height of the screen.
        let unit = ui.ui_root().size.y;
        let camera = camera.get_or_insert(UiCamera::new().with_zoom(unit / 12.).with_rotation(Angle::ZERO));

        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Viewport");
        panel.ui_add(UiText::caption(ui_format!("Camera {:.1}, {:.1}, zoom {:.1}", camera.pos.x, camera.pos.y, camera.zoom)));
        let mut world = panel.ui_viewport(UiVec::ZERO, camera);
        for x in -12..12 {
            for y in -8..8 {
                let color = if (x + y) % 2 == 0 { Color::rgba(0.12, 0.16, 0.22, 1.) } else { Color::rgba(0.16, 0.2, 0.28, 1.) };
                world.ui_fill(&Rect2::new(vec2(x as float, y as float), Vec2::ONE), color);
            }
        }
        for (pos, color) in things {
            world.ui_fill(&Rect2::new(pos, Vec2::splat(0.8)), color);
        }
    }
}

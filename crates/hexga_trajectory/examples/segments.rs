//! How many segments a curve is drawn with ([`SegmentPrecision`]): chosen from its size on the screen, or a fixed number.
//!
//! - Top: circles with [`SegmentPrecision::AUTO`]: a small one has few segments, a big one many, and their segments aren't visible.
//! - Middle: the same circles with 12 segments each: too many for the small ones, too few for the big ones.
//! - Bottom: the outline of a curve, and a texture bent along it ([`DrawAlong`]), with `Auto` too: more segments where
//!   it turns. Over them, the same with [`SegmentSpacing::Even`]: segments of the same length.
//! - Their triangles are drawn over them ([`DrawWireframe`]).
//! - The detail ([`Drawer::detail`]) follows the mouse, from `0.1` on the left of the window to `2` on its right. Without the
//!   mouse in the window, the engine chooses it: `1`, lowered while the frames take more than 80% of their time.
//!
//! Run with `cargo run -p hexga_trajectory --example segments`
use hexga_engine::graphics::drawable::prelude::*;
use hexga_engine::prelude::*;
use std::fmt::Write;

/// What is shown: from -1 to 1 on `y`, as wide as a 16:9 window on `x`.
const WORLD: Rect2 = rect2(-16. / 9., -1., 32. / 9., 2.);
const RADII: [float; 6] = [0.02, 0.04, 0.08, 0.13, 0.19, 0.26];

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("../../experimental/hexga_engine/asset", "experimental/hexga_engine/asset");
    let rock = Texture::load("experimental/hexga_engine/asset/rock").expect("failed to read the rock");
    let wave = Trajectory::from_points([vec2(-1.6, -0.7), vec2(-1.1, -0.45), vec2(-0.6, -0.8), vec2(-0.1, -0.5)]).with_interpolation(TrajectoryInterpolation::CatmullRom);
    let mut text = String::new();

    loop {
        AppLoop.next_frame().await;
        Draw.clear_target(Color::rgb(0.06, 0.07, 0.1));
        let _focus = Draw.focus(WORLD);

        if Input.is_mouse_inside() {
            let t = ((Input.mouse_pos_world().x - WORLD.pos.x) / WORLD.size.x).clamp(0., 1.);
            Draw.set_detail(Some((0.1 as float).lerp(2., t)));
        } else {
            Draw.set_detail(None);
        }

        let mut x = WORLD.pos.x + 0.1;
        for radius in RADII {
            x += radius;
            for (y, segments) in [(0.5, SegmentPrecision::AUTO), (-0.08, SegmentPrecision::exactly(12))] {
                let circle = DrawCircle::new(vec2(x, y), radius).with_segments(segments);
                Draw.shape(circle).color(Color::rgb(0.25, 0.4, 0.8));
                Draw.wireframe(circle).triangles(true);
            }
            x += radius + 0.1;
        }

        for (y, segments) in [(-0.12, SegmentPrecision::AUTO), (0.13, SegmentPrecision::from(SegmentSpacing::Even))] {
            Draw.push_mul(Mat4::from_translation(vec4(0., y, 0., 0.)));
            let curve = DrawOutline::new(Curve::new(&wave)).with_segments(segments).with_thickness(0.05).with_color(Color::rgb(0.3, 0.7, 0.4));
            Draw.shape(curve);
            Draw.wireframe(curve).triangles(true);
            let bent = DrawAlong::new(&wave, wave.lap_length() / 2., vec2(1.2, 0.14)).with_splits(segments).with_texture(&rock);
            Draw.push_mul(Mat4::from_translation(vec4(1.6, 0., 0., 0.)));
            Draw.shape(&bent);
            Draw.wireframe(bent).triangles(true);
            Draw.pop_matrix();
            Draw.pop_matrix();
        }

        text.clear();
        let _ = write!(text, "detail: {:.2} ({})\ntop: auto, middle: 12 segments", Draw.detail(), if Input.is_mouse_inside() { "the mouse, left and right" } else { "chosen by the engine" });
        Draw.text(text.as_str()).pos(vec2(WORLD.pos.x + 0.08, 0.92)).size(0.045).color(Color::GRAY);
    }
}

//! A pipe along a curve: the 3 parts of `asset/pipe.png` (its start, its middle, its end, 32 x 32 pixels each) bent along it
//! with [`DrawAlong`].
//!
//! - The start and the end are drawn once, always as long as high. The middle is drawn as many times as it fits between them: only
//!   it is stretched a bit, so they join. It isn't visible, its pixels are the same all along it.
//! - Drag the white points with the mouse to change the curve (a Catmull-Rom curve through them).
//! - Its parts are cut where the curve turns ([`SegmentPrecision::AUTO`], the default one): "Triangles" shows them, or segments of the
//!   same length everywhere ([`SegmentSpacing::Even`]).
//! - Below, the same pipe with one deformed quad for each part (`exactly(0)` cut): straight parts, the joins on the curve.
//!
//! Run with `cargo run -p hexga_trajectory --example pipe`
use hexga_engine::graphics::drawable::prelude::*;
use hexga_engine::prelude::*;

/// What is shown: from -1 to 1 on `y`, as wide as a 16:9 window on `x`.
const WORLD: Rect2 = rect2(-16. / 9., -1., 32. / 9., 2.);
/// The height of the pipe: each part is as long as high (its pixels are square).
const THICKNESS: float = 0.16;

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("../../experimental/hexga_engine/asset", "experimental/hexga_engine/asset");
    let pipe = Texture::load("experimental/hexga_engine/asset/pipe").expect("failed to read the pipe");
    let part = |i: float| TextureRegion::new(pipe.clone_handle(), Rect2::new(vec2(i * 32., 0.), vec2(32., 32.)));
    let parts = [part(0.), part(1.), part(2.)];
    let mut curve = Trajectory::from_points([vec2(-1.5, 0.1), vec2(-0.9, 0.7), vec2(-0.1, 0.2), vec2(0.6, 0.75), vec2(1.4, 0.3)]).with_interpolation(TrajectoryInterpolation::CatmullRom);
    let mut low = Trajectory::from_points(curve.points().iter().map(|p| p.pos - vec2(0., 1.))).with_interpolation(TrajectoryInterpolation::CatmullRom);
    let mut dragged: Option<usize> = None;
    let (mut triangles, mut even) = (false, false);

    loop {
        AppLoop.next_frame().await;
        Draw.clear_target(Color::rgb(0.06, 0.07, 0.1));
        let _focus = Draw.focus(WORLD);

        // Dragging the closest point.
        let mouse = Input.mouse_pos_world();
        if Input.is_pressed(MouseButton::Left) {
            dragged = curve.points().iter().position(|p| (p.pos - mouse).length() < 0.08);
        }
        if !Input.is_down(MouseButton::Left) {
            dragged = None;
        }
        if let Some(i) = dragged {
            curve.points_mut()[i].pos = mouse;
            low.points_mut()[i].pos = mouse - vec2(0., 1.);
        }

        for (trajectory, splits) in [(&curve, if even { SegmentPrecision::from(SegmentSpacing::Even) } else { SegmentPrecision::AUTO }), (&low, SegmentPrecision::exactly(0))] {
            // The start, the middles, the end: their lengths. The ones of the ends don't change when a point moves, else they are seen
            // stretching.
            let length = trajectory.lap_length();
            let end = float::min(THICKNESS, length / 2.);
            let between = length - 2. * end;
            let middles = (between / THICKNESS).ceil() as usize;
            for i in 0..middles + 2 {
                let (region, middle, long) = if i == 0 {
                    (&parts[0], end / 2., end)
                } else if i == middles + 1 {
                    (&parts[2], length - end / 2., end)
                } else {
                    let long = between / middles as float;
                    (&parts[1], end + long * (i as float - 0.5), long)
                };
                let part = DrawAlong::new(trajectory, middle, vec2(long, THICKNESS)).with_splits(splits);
                Draw.shape(part.with_texture(region)).with(Sampler::NEAREST);
                if triangles {
                    Draw.wireframe(part).triangles(true);
                }
            }
            Draw.outline(Curve::new(trajectory)).thickness(0.004).color(Color::rgba(1., 1., 1., 0.4));
        }
        for (i, p) in curve.points().iter().enumerate() {
            Draw.circle().center(p.pos).radius(0.025).color(if dragged == Some(i) { Color::YELLOW } else { Color::WHITE });
        }
        // On the right, at the top.
        {
            let ui = &mut Draw;
            ui.ui_place_next(Rect2::new(vec2(WORLD.pos.x + WORLD.size.x - 0.95, 0.8), vec2(0.9, 0.18)));
            let mut options = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::Y);
            options.ui_checkbox(&mut triangles, "Triangles");
            options.ui_checkbox(&mut even, "Even spacing");
        }
        Draw.text("drag the white points").pos(vec2(WORLD.pos.x + 0.08, 0.9)).size(0.045).color(Color::GRAY);
    }
}

//! Texts along trajectories ([`DrawTextAlong`]) and in a rectangle ([`DrawTextInRect`]).
//!
//! - Around a turning circle: outside it (its normal is outside, `align.y = 1`), and inside it (`align.y = -1`).
//! - Along a wave (a Catmull-Rom curve), moving along it: the chars past its ends aren't drawn.
//! - Upright chars on the same wave (`turn = 0`): they follow it without turning.
//! - In a rectangle: its lines are a trajectory too ([`RectLines`]), with a jump at the end of each line. A word that doesn't
//!   fit goes to the next line. Its width follows the mouse.
//!
//! With the `font_sdf` feature, the font is drawn from signed distance fields: sharp, even turned.
//!
//! Run with `cargo run -p hexga_trajectory --example text_along` (and `--features font_sdf`)
use hexga_engine::prelude::*;

/// What is shown: from -1 to 1 on `y`, as wide as a 16:9 window on `x`.
const WORLD: Rect2 = rect2(-16. / 9., -1., 32. / 9., 2.);

const STORY: &str = "A trajectory is anything that gives a point for a distance: a circle, a curve, the lines of a rectangle... \
                     A text follows it char by char, and goes on after its jumps.";

#[hexga_engine::main]
async fn main() {
    #[cfg(feature = "font_sdf")]
    let font = Font::hexga_pixel().with_settings(FontSettings::SMOOTH.with_render(FontRender::Sdf));
    #[cfg(not(feature = "font_sdf"))]
    let font = Font::hexga_pixel().with_settings(FontSettings::SMOOTH);
    let wave = Trajectory::from_points((0..=5).map(|i| vec2(-1.65 + i as float * 0.36, -0.5 + if i % 2 == 0 { 0.08 } else { -0.08 }))).with_interpolation(TrajectoryInterpolation::CatmullRom);
    let mut time: float = 0.;

    loop {
        let frame = AppLoop.next_frame().await;
        time += frame.dt.secs();
        Draw.clear_target(Color::rgb(0.06, 0.07, 0.1));
        let _focus = Draw.focus(WORLD);
        Draw.push_font(font.clone_handle());

        // Around a circle, turning: a circle starts at its top, and goes clockwise.
        let circle = Circle::new(vec2(-0.9, 0.35), 0.4);
        Draw.outline(circle).thickness(0.01).color(Color::rgb(0.3, 0.4, 0.6));
        let turn = time * 0.3;
        Draw.text_along("Around a circle, outside it", circle).size(0.1).distance(turn).align(vec2(1., 1.)).color(Color::YELLOW);
        Draw.text_along("and inside it", circle).size(0.08).distance(-turn).align(vec2(0., -1.)).color(Color::CYAN);

        // Along a wave, moving.
        Draw.outline(Curve::new(&wave)).thickness(0.006).color(Color::rgb(0.3, 0.4, 0.6));
        let length = wave.lap_length();
        let scroll = (time * 0.3).rem_euclid(length + 1.) - 1.;
        Draw.text_along("Along a curve, moving along it ~", &wave).size(0.09).distance(scroll).align(vec2(1., 1.)).color(Color::WHITE);
        Draw.text_along("upright chars, under it", &wave).size(0.07).distance(length / 2.).align(vec2(0., -1.)).turn(0.).color(Color::ORANGE);

        // In a rectangle, its width following the mouse.
        let right = Input.mouse_pos_world().x.clamp(0.4, WORLD.pos.x + WORLD.size.x - 0.05);
        let rect = Rect2::new(vec2(0.2, -0.85), vec2(right - 0.2, 1.7));
        Draw.outline(rect).thickness(0.008).align(1.).color(Color::rgb(0.3, 0.4, 0.6));
        Draw.text_in_rect(STORY).rect(rect).size(0.075).color(Color::WHITE);

        Draw.pop_font();
    }
}

//! The time of the day with a `ColorMix`: the landscape is always drawn in the colors of the day.
//!
//! - The night: a blue tint, darker, less saturated and with less contrast.
//! - The sunset, between them: an orange tint, more saturated.
//! - Hold the left mouse button for a lightning: more white.
//!
//! The windows of the house and the moon are lights: they are drawn without any mix.
//!
//! Run with `cargo run -p hexga_engine --example color_mix_day_night`
use hexga_engine::prelude::*;

const DAY_SECS: float = 12.;

/// `sun`: from `-1` (midnight) to `1` (noon).
fn color_mix_of_the_day(sun: float) -> ColorMix {
    let night = (0.5 - 1.5 * sun).clamp(0., 1.);
    let sunset = (1. - 2. * sun.abs()).max(0.);
    let lerp = |from: float, to: float, t: float| from + (to - from) * t;

    let tint = Color::rgb(
        lerp(1., 0.25, night),
        lerp(1., 0.35, night) * lerp(1., 0.6, sunset),
        lerp(1., 0.75, night) * lerp(1., 0.4, sunset),
    );
    ColorMix::tint(tint)
        .with_saturation(lerp(1., 0.6, night) + 0.3 * sunset)
        .with_contrast(lerp(1., 0.8, night))
        .with_brightness(lerp(0., -0.15, night))
}

/// In the colors of the day.
fn draw_landscape() {
    rect2(0., 0., 16., 9.).with_color(Color::rgb(0.25, 0.55, 0.95)).draw();
    for (x, y) in [(3., 7.4), (8.2, 6.6), (13., 7.7)] {
        DrawEllipse::new(vec2(x, y), vec2(1.3, 0.4)).with_color(Color::WHITE).draw();
        DrawEllipse::new(vec2(x + 0.3, y + 0.3), vec2(0.7, 0.4)).with_color(Color::WHITE).draw();
    }
    DrawEllipse::new(vec2(12., 1.), vec2(7., 3.2)).with_color(Color::rgb(0.1, 0.35, 0.12)).draw();
    DrawEllipse::new(vec2(3., 0.), vec2(9., 3.2)).with_color(Color::rgb(0.15, 0.5, 0.1)).draw();
    for (x, y) in [(1.5, 2.6), (3., 2.9), (12., 3.6), (13.8, 3.5)] {
        rect2(x - 0.12, y, 0.24, 0.8).with_color(Color::rgb(0.25, 0.1, 0.04)).draw();
        DrawCircle::new(vec2(x, y + 1.2), 0.65).with_color(Color::rgb(0.05, 0.3, 0.05)).draw();
    }
    rect2(6., 2.2, 3., 1.8).with_color(Color::rgb(0.75, 0.55, 0.35)).draw();
    DrawTriangle::new(vec2(5.6, 4.), vec2(9.4, 4.), vec2(7.5, 5.4)).with_color(Color::rgb(0.6, 0.08, 0.05)).draw();
}

/// `night`: how bright they are.
fn draw_lights(night: float) {
    for x in [6.5, 7.9] {
        rect2(x, 2.8, 0.6, 0.6).with_color(Color::rgb(1., 0.75, 0.2)).with_opacity(night).draw();
    }
    DrawCircle::new(vec2(10.7, 8.2), 0.45).with_color(Color::rgb(0.9, 0.9, 0.75)).with_opacity(night).draw();
}

#[hexga_engine::main]
async fn main() {
    let mut time: float = 0.0;

    loop {
        let frame = AppLoop.next_frame().await;
        time += frame.dt.secs();
        Draw.clear_target(Color::BLACK);
        let _focus = Draw.focus(Rect2::ASPECT_16_9);

        let sun = (time / DAY_SECS).turn().cos();
        let lightning = if Input.is_down(MouseButton::Left) { 0.6 } else { 0. };
        {
            let _day = Draw.scope_color_mix(color_mix_of_the_day(sun));
            let _lightning = Draw.scope_white(lightning);
            draw_landscape();
        }
        draw_lights((-2. * sun).clamp(0., 1.));
    }
}

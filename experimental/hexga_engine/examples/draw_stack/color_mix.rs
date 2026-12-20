//! Changes the colors of everything drawn, without changing what draws it: `ColorMix`.
//!
//! The same shapes in each column, and from left to right:
//! - nothing changed;
//! - the opacity;
//! - a tint;
//! - the hue, shifted;
//! - the saturation;
//! - the contrast;
//! - the brightness;
//! - more white;
//! - more black.
//!
//! A mix is on a stack, and is added to the previous one: everything also fades in and out when the mouse button is down.
//! The disks in the background use the stack of the blend mode: they add their light.
//!
//! Run with `cargo run -p hexga_engine --example color_mix`
use hexga_engine::prelude::*;

/// Doesn't know how its colors are changed.
fn shapes(x: float) {
    for (i, color) in [Color::RED, Color::GREEN, Color::BLUE, Color::GRAY].into_iter().enumerate() {
        DrawCircle::new(vec2(x, 1.5 + 2. * i as float), 0.8).with_color(color).draw();
    }
}

#[hexga_engine::main]
async fn main() {
    let mut time: float = 0.0;

    loop {
        let frame = AppLoop.next_frame().await;
        time += frame.dt.secs();
        Draw.clear_target(Color::BLACK);

        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let wave = time.sin() * 0.5 + 0.5;

        {
            let _light = Draw.scope_blend_mode(BlendMode::ADDITIVE);
            for x in [5., 8., 11.] {
                DrawCircle::new(vec2(x, 4.5), 2.5).with_color(Color::rgba(0.2, 0.2, 0.3, 1.)).draw();
            }
        }

        let fade = if Input.is_down(MouseButton::Left) { wave } else { 1. };
        let _fade = Draw.scope_opacity(fade);

        let mixes = [
            ColorMix::IDENTITY,
            ColorMix::opacity(wave),
            ColorMix::tint(Color::rgb(1., wave, wave)),
            ColorMix::hue((time * 0.2).turn()),
            ColorMix::saturation(wave),
            ColorMix::contrast(2. * wave),
            ColorMix::brightness(2. * wave - 1.),
            ColorMix::white(wave),
            ColorMix::black(wave),
        ];
        for (i, mix) in mixes.into_iter().enumerate() {
            let _mix = Draw.scope_color_mix(mix);
            shapes(1.2 + 1.7 * i as float);
        }
    }
}

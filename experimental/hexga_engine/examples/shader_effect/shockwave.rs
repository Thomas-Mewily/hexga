//! [`Shockwave`]: a ring that bends the scene, like the wave of an explosion. Its radius grows, its strength fades.
//!
//! - Left click: a wave at the mouse, click again for more. Without click, one starts at the center every 2.5 seconds.
//! - Hold Space: without the effect.
//!
//! One shader draws one wave: each wave bends what the previous ones gave, drawn on a [`RenderTarget`] then the next, in turn.
//!
//! Run with `cargo run -p hexga_engine --example shockwave`.
use hexga_engine::prelude::*;

/// A checkerboard and circles: the ring bends their lines.
fn draw_scene(guard: &Texture) {
    let world = rect2(0., 0., 16., 9.);
    let _focus = Draw.focus(world);
    for x in 0..32 {
        for y in 0..18 {
            let color = if (x + y) % 2 == 0 { Color::rgb(0.02, 0.05, 0.12) } else { Color::rgb(0.08, 0.12, 0.25) };
            DrawQuad::new(rect2(x as float / 2., y as float / 2., 0.5, 0.5), color).draw();
        }
    }
    for i in 1..6 {
        DrawOutline::new(Circle::new(vec2(8., 4.5), i as float * 1.5)).with_color(Color::rgb(0.6, 0.3, 0.)).with_thickness(0.08).draw();
    }
    let size = guard.size().to_float();
    DrawQuad::new(Rect2::new_centered(vec2(8., 4.5), vec2(4. * size.x / size.y, 4.)), Color::WHITE).with_texture(guard).draw();
}

/// How long a wave lasts, in seconds.
const WAVE_DURATION: float = 1.5;
/// The most waves at the same time: each one is drawn on the whole scene.
const MAX_WAVES: usize = 8;

/// A wave, from where and when it started.
struct Wave {
    center: Vec2,
    start: float,
}
impl Wave {
    /// Its radius grows, its strength fades.
    fn effect(&self, time: float) -> Shockwave {
        let age = time - self.start;
        Shockwave { center: self.center, radius: age * 0.8, width: 0.08 + age * 0.06, strength: 0.06 * (1. - age / WAVE_DURATION).max(0.), exponent: 2. }
    }
}

fn start_wave(waves: &mut Vec<Wave>, center: Vec2, time: float, source: &str) {
    let wave = Wave { center, start: time };
    info!("New shockwave ({source}): {:?}", wave.effect(time));
    waves.push(wave);
}

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    let guard = Texture::load("experimental/hexga_engine/asset/guard").expect("failed to read the guard");
    let scene = RenderTarget::new(vec2i(960, 540));
    Draw.with_render_target(scene.clone_handle(), |pen| {
        pen.clear_target(Color::BLACK);
        draw_scene(&guard);
    });
    // The waves follow each other through these two targets.
    let targets = [RenderTarget::new(vec2i(960, 540)), RenderTarget::new(vec2i(960, 540))];
    let mut waves: Vec<Wave> = Vec::new();
    let (mut clicked, mut last_auto) = (false, -WAVE_DURATION);

    loop {
        AppLoop.next_frame().await;
        let time = TimeOf::<f64>::since_launch().secs() as float;

        let focused = Draw.focus(rect2(0., 0., 16., 9.));
        DrawQuad::new(focused.got, Color::BLACK).draw();
        let rect = focused.expected;
        let mouse = (focused.pixel_to_world(Input.mouse_pos()) - rect.pos) / rect.size;
        if Input.is_pressed(MouseButton::Left) {
            start_wave(&mut waves, vec2(mouse.x, 1. - mouse.y), time, "mouse");
            clicked = true;
        } else if !clicked && time - last_auto > 2.5 {
            start_wave(&mut waves, vec2(0.5, 0.5), time, "automatic");
            last_auto = time;
        }
        waves.retain(|wave| time - wave.start < WAVE_DURATION);
        if waves.len() > MAX_WAVES {
            waves.drain(..waves.len() - MAX_WAVES);
        }

        // The texture with the waves so far: the scene, then the target of the last wave.
        let mut bent = Texture::from(&scene);
        if !Input.is_down(KeyCode::Space) {
            for (wave, target) in waves.iter().zip(targets.iter().cycle()) {
                Draw.with_render_target(target.clone_handle(), |pen| {
                    pen.clear_target(Color::BLACK);
                    // The world of the scene: 16 by 9, like the target, so it fills it.
                    let world = rect2(0., 0., 16., 9.);
                    let _focus = Draw.focus(world);
                    Draw.shader_fn(wave.effect(time), || DrawQuad::new(world, Color::WHITE).with_texture(bent).draw());
                });
                bent = Texture::from(target);
            }
        }
        DrawQuad::new(rect, Color::WHITE).with_texture(bent).draw();
        CurrentWindow.set_title(format!("Shockwave: {} waves | click: a wave, Space: without", waves.len()));
    }
}

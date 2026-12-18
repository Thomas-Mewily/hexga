//! [`EffectStack`]: several effects one after the other, each one on what the previous ones gave.
//!
//! The scene is drawn on a [`RenderTarget`], then its texture with the stack: an underwater wobble, a chromatic aberration,
//! sepia, film grain and a vignette, like an old film seen through water.
//! - Keys 1 to 5: each effect on or off.
//! - Hold Space: without the effects.
//!
//! Run with `cargo run -p hexga_engine --example effect_stack`.
use hexga_engine::prelude::*;

fn draw_scene(rock: &Texture, guard: &Texture, time: float) {
    let world = rect2(0., 0., 16., 9.);
    let _focus = Draw.focus(world);
    DrawQuad::new(world, Color::WHITE).with_texture(rock).draw();
    for i in 0..12 {
        let turn = i as float / 12.;
        let pos = vec2(8., 4.5) + (turn + time * 0.05).turn().to_vec2(3.2);
        DrawCircle::new(pos, 0.6, hsla(turn, 1., 0.5, 1.).to_rgba_of::<float>()).draw();
    }
    let size = guard.size().to_float();
    DrawQuad::new(Rect2::new_centered(vec2(8., 4.5), vec2(4. * size.x / size.y, 4.)), Color::WHITE).with_texture(guard).draw();
}

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    let rock = Texture::load("experimental/hexga_engine/asset/rock").expect("failed to read the rock");
    let guard = Texture::load("experimental/hexga_engine/asset/guard").expect("failed to read the guard");
    let scene = RenderTarget::new(vec2i(960, 540));
    // Kept between the frames: it keeps its render targets.
    let mut effects = EffectStack::default();
    let names = ["wobble", "aberration", "sepia", "grain", "vignette"];
    let keys = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5];
    let mut on = [true; 5];

    loop {
        AppLoop.next_frame().await;
        let time = TimeOf::<f64>::since_launch().secs() as float;
        Draw.with_render_target(scene.clone_handle(), |pen| {
            pen.clear_target(Color::BLACK);
            draw_scene(&rock, &guard, time);
        });
        for (on, key) in on.iter_mut().zip(keys) {
            if Input.is_pressed(key) {
                *on = !*on;
            }
        }

        // In order: each effect changes what the previous ones gave.
        effects.clear();
        if !Input.is_down(KeyCode::Space) {
            if on[0] {
                effects.push(Wobble { amplitude: 0.006, frequency: 3., ..___() });
            }
            if on[1] {
                effects.push(ChromaticAberration { strength: 0.012, ..___() });
            }
            if on[2] {
                effects.push(ColorGrade { sepia: 0.8, contrast: 1.15, ..___() });
            }
            if on[3] {
                effects.push(FilmGrain { strength: 0.2, ..___() });
            }
            if on[4] {
                effects.push(Vignette { strength: 1., ..___() });
            }
        }

        let focused = Draw.focus(rect2(0., 0., 16., 9.));
        DrawQuad::new(focused.got, Color::BLACK).draw();
        effects.draw(&Texture::from(&scene), focused.expected);

        let state: Vec<String> = names.iter().zip(on).enumerate().map(|(i, (name, on))| format!("{} {name} {}", i + 1, if on { "on" } else { "off" })).collect();
        CurrentWindow.set_title(format!("Effect stack: {} effects | {} | Space: without", effects.effects().len(), state.join(", ")));
    }
}

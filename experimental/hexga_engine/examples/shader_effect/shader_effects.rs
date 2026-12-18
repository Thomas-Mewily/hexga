//! The effects already in the engine: [`ColorShift`], [`Fisheye`], [`Pixelate`] and [`Blur`], alone or together in a [`ShaderEffect`].
//!
//! The scene is drawn once on a [`RenderTarget`], then its texture six times, each with an effect. From the top left:
//! - The scene as it is: a default effect changes nothing, and has no shader.
//! - The hue turns, and the saturation changes.
//! - More white, more black, then inverted.
//! - A fisheye: move the mouse over it.
//! - Big pixels, of 2 to 16 pixels of the window.
//! - A blur of the source texture.
//! - All of them, in one draw.
//!
//! Run with `cargo run -p hexga_engine --example shader_effects`.
use hexga_engine::prelude::*;

/// What the effects read: a texture, a grid (bent by the fisheye), and colors (changed by the color effects).
fn draw_scene(rock: &Texture, time: float) {
    let world = rect2(0., 0., 16., 9.);
    let _focus = Draw.focus(world);
    DrawQuad::new(world, Color::WHITE).with_texture(rock).draw();

    Draw.set_color(Color::rgb(0.01, 0.01, 0.02)).set_thickness(0.06);
    for x in 1..16 {
        Segment2::new(vec2(x as float, 0.), vec2(x as float, 9.)).draw();
    }
    for y in 1..9 {
        Segment2::new(vec2(0., y as float), vec2(16., y as float)).draw();
    }

    // A wheel of hues, and a gray scale from black to white.
    for i in 0..12 {
        let turn = i as float / 12.;
        let pos = vec2(8., 5.) + (turn + time * 0.05).turn().to_vec2(2.6);
        DrawCircle::new(pos, 0.55, hsla(turn, 1., 0.5, 1.).to_rgba_of::<float>()).draw();
    }
    for i in 0..8 {
        let gray = (i as float / 7.).powi(2);
        DrawQuad::new(rect2(4. + i as float, 0.6, 1., 1.), Color::rgb(gray, gray, gray)).draw();
    }
}

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    CurrentWindow.set_title("Shader effects".to_string());
    let rock = Texture::load("experimental/hexga_engine/asset/rock").expect("failed to read the rock");
    let scene = RenderTarget::new(vec2i(960, 540));

    loop {
        AppLoop.next_frame().await;
        let time = TimeOf::<f64>::since_launch().secs() as float;
        Draw.with_render_target(scene.clone(), |pen| {
            pen.clear_target(Color::BLACK);
            draw_scene(&rock, time);
        });

        let wave = time.sin();
        let colors = ColorShift { hue: (time * 45.).degree(), saturation: 1. + (time * 0.7).sin(), ..___() };
        let tints = ColorShift { white: (wave * 0.7).max(0.), black: (-wave * 0.7).max(0.), invert: ((time * 0.4).sin() * 2.).clamp(0., 1.), ..___() };
        let pixels = Pixelate::new(2. + 14. * (0.5 + 0.5 * (time * 0.8).sin()));
        // A circle of 2.5 units of the scene (16 by 9), in its uv.
        let lens = |center: Vec2| Fisheye { center, radius: vec2(2.5 / 16., 2.5 / 9.), strength: 0.7 };

        let mut panels = Vec::new();
        for row in Draw.viewport().split_y(2.) {
            panels.extend(row.split_x(4.));
        }
        for (i, viewport) in panels.into_iter().enumerate() {
            let focused = Draw.focus_in(viewport, rect2(0., 0., 16., 9.));
            DrawQuad::new(focused.got, Color::rgb(0.02, 0.02, 0.03)).draw();

            // The mouse in the uv of the scene (0 at the top), else a circle around its center.
            let rect = focused.expected.expand(-0.15);
            let mouse = (focused.pixel_to_world(Input.mouse_pos()) - rect.pos) / rect.size;
            let mouse = vec2(mouse.x, 1. - mouse.y);
            let inside = Input.is_mouse_inside() && (0. ..=1.).contains(&mouse.x) && (0. ..=1.).contains(&mouse.y);
            let center = if inside { mouse } else { vec2(0.5, 0.5) + (time * 0.2).turn().to_vec2(0.25) };

            let effect = match i {
                0 => ShaderEffect::default(),
                1 => colors.into(),
                2 => tints.into(),
                3 => lens(center).into(),
                4 => pixels.into(),
                5 => Blur::new(2. + 2. * (0.5 + 0.5 * wave)).into(),
                _ => ShaderEffect { color: ColorShift { hue: colors.hue, ..___() }, fisheye: lens(center), pixelate: Pixelate::new(5.), blur: Blur::new(2.) },
            };
            let quad = DrawQuad::new(rect, Color::WHITE).with_texture(Texture::from(&scene));
            let _effect = Draw.shader_scope(effect);
            quad.draw();
        }
    }
}

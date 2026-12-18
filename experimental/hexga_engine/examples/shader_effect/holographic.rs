//! [`Holographic`]: a shiny foil on cards, like rare trading cards, that moves with the light.
//!
//! Each card is drawn on its own [`RenderTarget`], then its texture with the effect, the light at the mouse.
//! - Move the mouse over the cards: their rainbow shifts, and the glint follows it. Outside of the window, the light moves alone.
//! - Scroll: how many bands of rainbow.
//! - Hold Space: without the effect.
//!
//! Run with `cargo run -p hexga_engine --example holographic`.
use hexga_engine::prelude::*;

/// The size of a card, in the units of its render target.
const CARD_SIZE: Vec2 = Vec2::new(32., 44.);

/// Draws the card `index` on the current render target.
fn draw_card(index: usize, ferris: &Texture, guard: &Texture) {
    let _focus = Draw.focus(rect2(0., 0., CARD_SIZE.x, CARD_SIZE.y));
    let colors = [Color::rgb(0.35, 0.04, 0.08), Color::rgb(0.04, 0.1, 0.35), Color::rgb(0.05, 0.25, 0.1)];
    let paper = Color::rgb(0.9, 0.87, 0.8);
    let gold = Color::rgb(1., 0.75, 0.2);

    DrawQuad::new(rect2(0., 0., CARD_SIZE.x, CARD_SIZE.y), paper).draw();
    DrawQuad::new(rect2(1.5, 1.5, CARD_SIZE.x - 3., CARD_SIZE.y - 3.), colors[index]).draw();
    // The picture, at the top.
    let picture = rect2(4., 18., 24., 20.);
    DrawQuad::new(picture.with_pos(picture.pos - vec2(0.5, 0.5)).with_size(picture.size + vec2(1., 1.)), gold).draw();
    DrawQuad::new(picture, Color::rgb(0.75, 0.85, 0.95)).draw();
    match index {
        0 => {
            let size = ferris.size().to_float();
            DrawQuad::new(Rect2::new_centered(picture.center(), vec2(20., 20. * size.y / size.x)), Color::WHITE).with_texture(ferris).draw();
        }
        1 => {
            let size = guard.size().to_float();
            DrawQuad::new(Rect2::new_centered(picture.center(), vec2(16. * size.x / size.y, 16.)), Color::WHITE).with_texture(guard).draw();
        }
        _ => {
            // A sun.
            for ray in 0..12 {
                let direction = (ray as float / 12.).turn().to_vec2(1.);
                Draw.set_color(gold).set_thickness(1.);
                Segment2::new(picture.center() + direction * 5., picture.center() + direction * 8.5).draw();
            }
            DrawCircle::new(picture.center(), 4.5, gold).draw();
        }
    }
    // The text, below.
    for line in 0..3 {
        let line = line as float;
        DrawQuad::new(rect2(5., 12. - line * 3.5, 22. - line * 5., 1.4), paper).draw();
    }
    // The corners.
    DrawCircle::new(vec2(5., CARD_SIZE.y - 5.), 1.6, gold).draw();
    DrawCircle::new(vec2(CARD_SIZE.x - 5., 5.), 1.6, gold).draw();
}

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    let ferris = Texture::load("experimental/hexga_engine/asset/ferris").expect("failed to read ferris");
    let guard = Texture::load("experimental/hexga_engine/asset/guard").expect("failed to read the guard");
    let cards: Vec<RenderTarget> = (0..3).map(|_| RenderTarget::new(vec2i(320, 440))).collect();
    let mut scale: float = 2.;

    loop {
        AppLoop.next_frame().await;
        let time = TimeOf::<f64>::since_launch().secs() as float;
        for (index, card) in cards.iter().enumerate() {
            Draw.with_render_target(card.clone_handle(), |pen| {
                pen.clear_target(Color::rgba(0., 0., 0., 0.));
                draw_card(index, &ferris, &guard);
            });
        }
        scale = (scale + Input.mouse_wheel().y * 0.25).clamp(0.25, 8.);

        let focused = Draw.focus(rect2(0., 0., 16., 9.));
        DrawQuad::new(focused.got, Color::rgb(0.03, 0.08, 0.06)).draw();
        let mouse = focused.pixel_to_world(Input.mouse_pos());
        // Without the mouse, the light moves alone, over all the cards.
        let light = match Input.is_mouse_inside() {
            true => mouse,
            false => vec2(8. + 6. * (time * 0.6).sin(), 4.5 + 2. * (time * 0.4).cos()),
        };

        let size = CARD_SIZE / 9.;
        for (index, card) in cards.iter().enumerate() {
            let mut rect = Rect2::new_centered(vec2(4. + 4. * index as float, 4.5), size);
            let hovered = Input.is_mouse_inside() && rect.is_inside(mouse);
            if hovered {
                rect = Rect2::new_centered(rect.center() + vec2(0., 0.2), size * 1.08);
            }
            DrawQuad::new(rect.with_pos(rect.pos + vec2(0.15, -0.2)), Color::rgba(0., 0., 0., 0.5)).draw();

            // The light in the uv of the card (`y` going down).
            let uv = (light - rect.pos) / rect.size;
            let foil = match Input.is_down(KeyCode::Space) {
                true => Holographic::default(),
                false => Holographic { strength: 1., light: vec2(uv.x, 1. - uv.y), scale, ..___() },
            };
            Draw.shader_fn(foil, || DrawQuad::new(rect, Color::WHITE).with_texture(Texture::from(card)).draw());
        }
        CurrentWindow.set_title(format!("Holographic: {scale} bands | mouse: the light, scroll: the bands, Space: without"));
    }
}

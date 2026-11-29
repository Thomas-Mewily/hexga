//! A single async main configured macroquad style: a custom app name and an icon.
//!
//! `cargo run -p hexga_engine --example single_main_param`
#![recursion_limit = "256"]
use hexga_engine::prelude::*;

/// The app configuration, like the `window_conf` function of macroquad.
fn app_param() -> AppParam {
    AppParam::default()
        .with_title("Hexga single main".to_owned())
        .with_icon(icon())
}

/// A 32x32 icon generated in code: a disc with a red, green and blue gradient.
fn icon() -> Image {
    Image::from_fn_ndc([32, 32], |centered: Vec2| {
        if centered.length() > 1.0 {
            // Transparent outside the disc.
            return rgba(0, 0, 0, 0);
        }
        rgb(centered.x, centered.y, 1.0 - centered.x).to_rgba_u8()
    })
}

#[hexga_engine::main(app_param)]
async fn main() {
    loop {
        AppLoop.next_frame().await;

        let triangle = [
            Vertex::new().with_position(vec3(0.0, 0.75, 0.0)).with_color(Color::RED),
            Vertex::new().with_position(vec3(-0.9, -0.75, 0.0)).with_color(Color::GREEN),
            Vertex::new().with_position(vec3(0.9, -0.75, 0.0)).with_color(Color::BLUE),
        ];
        Pen.geometry(&triangle, &[0, 1, 2]);
    }
}

//! Two basic shaders, written in WGSL: the color of each pixel is computed from its uv and from the parameters of the draw call
//! (the time, the mouse).
//!
//! - On the left, a plasma computed from nothing but the uv: move the mouse over it.
//! - On the right, a texture read with a moving uv: it waves.
//!
//! For the shaders already in the engine (colors, fisheye, big pixels), see the `shader_effects` example.
//!
//! Run with `cargo run -p hexga_engine --example shader`.
use hexga_engine::prelude::*;

/// `param(0).x` is the time, `param(1).xy` the mouse, in the uv of the quad.
const PLASMA_WGSL: &str = "
fn fragment(in: Fragment) -> vec4<f32> {
    let time = param(0).x;
    let uv = in.uv0 * 6.0;
    let mouse = param(1).xy * 6.0;
    let wave = sin(uv.x + time) + sin(uv.y * 1.3 - time * 0.7) + sin(length(uv - mouse) * 2.5 - time * 3.0);
    let color = 0.5 + 0.5 * cos(vec3<f32>(0.0, 2.1, 4.2) + wave * 1.6);
    // The window is in sRGB: the colors computed here are linear.
    return vec4<f32>(color * color, 1.0) * in.color;
}";

/// `param(0).x` is the time.
const WAVE_WGSL: &str = "
fn fragment(in: Fragment) -> vec4<f32> {
    let time = param(0).x;
    let offset = vec2<f32>(sin(in.uv0.y * 14.0 + time * 3.0), cos(in.uv0.x * 11.0 + time * 2.0)) * 0.015;
    return sample_0(in.uv0 + offset) * in.color;
}";

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    CurrentWindow.set_title("Shader".to_string());
    let ferris = Texture::load("experimental/hexga_engine/asset/ferris").expect("failed to read ferris");
    let plasma = Shader::wgsl(PLASMA_WGSL).unwrap_or_else(|err| panic!("{err}"));
    let wave = Shader::wgsl(WAVE_WGSL).unwrap_or_else(|err| panic!("{err}"));

    loop {
        AppLoop.next_frame().await;
        let time = TimeOf::<f64>::since_launch().secs() as Gfloat;
        let focused = Draw.focus(rect2(0., 0., 16., 9.));
        DrawQuad::new(focused.got, Color::rgb(0.004, 0.005, 0.01)).draw();

        // The uv of the quad goes from 0 (its top left corner) to 1: so does the mouse.
        let left = rect2(0.5, 0.5, 7., 8.);
        let mouse = (focused.pixel_to_world(Input.mouse_pos()) - left.pos) / left.size;
        let params = [gvec4(time, 0., 0., 0.), gvec4(mouse.x as Gfloat, 1. - mouse.y as Gfloat, 0., 0.), GVec4::ZERO, GVec4::ZERO];
        Draw.with_shader(plasma.clone(), params, |pen| pen.quad(DrawQuad::new(left, Color::WHITE)));

        // The same with the shader stack: pushed before the quad, popped after it.
        let size = ferris.size().to_float();
        let width = 7.;
        let right = Rect2::new(vec2(8.5, 4.5 - width * size.y / size.x / 2.), vec2(width, width * size.y / size.x));
        let shader = ShaderState { shader: Some(wave.clone()), params: [gvec4(time, 0., 0., 0.), GVec4::ZERO, GVec4::ZERO, GVec4::ZERO] };
        DrawWith::new(shader, DrawQuad::new(right, Color::WHITE).with_texture(&ferris)).draw();
    }
}

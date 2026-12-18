//! Write a small fragment shader with Rust syntax and Hexga GPU math type names.
//! Run with `cargo run -p hexga_engine --example rust_wgsl`.
use hexga_engine::prelude::*;

#[wgsl_shader]
fn fragment(input: Fragment) -> GVec4 {
    let uv: GVec2 = input.uv0;
    let wave: Gfloat = (uv.x * 18.0 + time() * 2.0).pow_sin(2.0);
    let band: Gfloat = (uv.y * 12.0 - time()).pow_cos(3.0);
    gvec4(0.5 + wave * 0.5, 0.5 + band * 0.5, 0.7, 1.0) * input.color
}

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("Rust syntax WGSL shader".to_string());
    let shader = Shader::wgsl(fragment()).unwrap_or_else(|error| panic!("{error}"));
    loop {
        AppLoop.next_frame().await;
        Draw.with_shader(shader.clone_handle(), [GVec4::ZERO; MAX_SHADER_PARAMS], |pen| {
            pen.quad(DrawQuad::new(Rect2::NDC, Color::WHITE));
        });
    }
}

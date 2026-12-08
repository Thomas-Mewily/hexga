//! Compare blend, depth, and culling settings on immediate draw calls.
//!
//! Run with `cargo run -p hexga_engine --example render_state`.
//! Each row has a left and right panel:
//! - Top: alpha blending / additive blending.
//! - Middle: depth test enabled / disabled. The farther blue triangle is submitted last.
//! - Bottom: back-face culling / no culling. Both panels submit a clockwise triangle.
use hexga_engine::prelude::*;

fn triangle(points: [Vec3; 3], color: Color) {
    Draw.geometry(points.map(|position| Vertex::new().with_position(position).with_color(color)));
}

fn panel(x: float, y: float) {
    Draw.quad(DrawQuad::new(Rect2::new(vec2(x, y), vec2(0.75, 0.5)), rgb(0.08, 0.08, 0.12)));
}

#[hexga_engine::main]
async fn main() {
    println!("Top: alpha / additive blend. Middle: depth on / off. Bottom: back cull / no cull.");
    loop {
        AppLoop.next_frame().await;

        // A dark target makes the difference between alpha and additive blending visible.
        Draw.set_render_state(RenderState { blend_mode: BlendMode::Opaque, depth_test: DepthTest::Disabled, cull_mode: CullMode::None });
        for y in [0.35, -0.25, -0.85] {
            panel(-0.85, y);
            panel(0.1, y);
        }

        // The same translucent red quad is blended over a blue quad in each panel.
        for (x, blend) in [(-0.85, BlendMode::Alpha), (0.1, BlendMode::Additive)] {
            Draw.set_blend_mode(BlendMode::Opaque);
            Draw.quad(DrawQuad::new(Rect2::new(vec2(x + 0.12, 0.43), vec2(0.4, 0.3)), Color::BLUE));
            Draw.set_blend_mode(blend);
            Draw.quad(DrawQuad::new(Rect2::new(vec2(x + 0.25, 0.48), vec2(0.4, 0.3)), rgba(1.0, 0.0, 0.0, 0.5)));
        }

        // Near red goes first. The blue triangle is farther away but submitted later.
        Draw.set_blend_mode(BlendMode::Opaque);
        for (x, depth) in [(-0.85, DepthTest::LessEqual), (0.1, DepthTest::Disabled)] {
            Draw.set_depth_test(depth);
            triangle([vec3(x + 0.18, -0.18, 0.2), vec3(x + 0.56, -0.18, 0.2), vec3(x + 0.37, 0.15, 0.2)], Color::RED);
            triangle([vec3(x + 0.25, -0.15, 0.8), vec3(x + 0.63, -0.15, 0.8), vec3(x + 0.44, 0.18, 0.8)], Color::BLUE);
        }

        // The reversed winding faces away from the viewer.
        Draw.set_depth_test(DepthTest::Disabled);
        for (x, cull) in [(-0.85, CullMode::Back), (0.1, CullMode::None)] {
            Draw.set_cull_mode(cull);
            triangle([vec3(x + 0.18, -0.78, 0.0), vec3(x + 0.37, -0.42, 0.0), vec3(x + 0.56, -0.78, 0.0)], Color::YELLOW);
        }
    }
}

//! Lines filled by a shader: chevrons that move along each line, in its direction.
//!
//! The vertices of a line have the distance along it, in units of the world, in `uv1.x`, and its side in `uv0.y` (see
//! [`DrawLine`]): the chevrons keep their size whatever the length of the line. Their phase can be anchored at any
//! coefficient along the segment, so resizing the line keeps the pattern fixed at that point.
//!
//! - A conveyor around the center: each side is a multiple of a chevron long, so they follow each other at the corners.
//! - A star of lines, faster as they get longer, some going backward.
//! - A line from the center to the mouse (turning when it is outside): its chevrons start from the center of the screen, at the
//!   same speed whatever its length.
//!
//! Run with `cargo run -p hexga_engine --example shader_line`.
use hexga_engine::prelude::*;

/// `param(0)`: the time, the speed (units per second, negative to go backward), the length of a chevron,
/// and the distance from the segment start to the pattern anchor.
/// `param(1)`: the color of the chevrons, `param(2)` the one between them.
const FLOW_WGSL: &str = "
fn fragment(in: Fragment) -> vec4<f32> {
    let p = param(0);
    let across = in.uv0.y * 2.0 - 1.0;
    // Behind on the sides: the chevrons point forward. Their direction follows the speed.
    let forward = select(-1.0, 1.0, p.y >= 0.0);
    let phase = fract((in.uv1.x - p.w - p.x * p.y + forward * abs(across) * p.z * 0.4) / p.z);
    let chevron = smoothstep(0.0, 0.06, phase) * (1.0 - smoothstep(0.4, 0.46, phase));
    let side = 1.0 - smoothstep(0.8, 1.0, abs(across));
    let color = mix(param(2), param(1), chevron);
    return vec4<f32>(color.rgb, color.a * side) * in.color;
}";

/// Draws the line filled by the shader: it is set before, and restored after.
fn flow_line(shader: &Shader, segment: Segment2, time: float, speed: float, chevron: float, color: Color) {
    flow_line_at(shader, segment, 0., time, speed, chevron, color);
}

/// `anchor` is a coefficient along the segment: `0` is its start and `0.5` its midpoint.
fn flow_line_at(shader: &Shader, segment: Segment2, anchor: float, time: float, speed: float, chevron: float, color: Color) {
    let g = |value: float| value as Gfloat;
    let anchor_distance = segment.direction().length() * anchor;
    let params = [gvec4(g(time), g(speed), g(chevron), g(anchor_distance)), gvec4(g(color.r), g(color.g), g(color.b), 1.), gvec4(0.01, 0.01, 0.02, 0.9), GVec4::ZERO, GVec4::ZERO, GVec4::ZERO];
    Draw.with_shader(shader.clone(), params, |_| segment.draw());
}

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("Shader line".to_string());
    let flow = Shader::wgsl(FLOW_WGSL).unwrap_or_else(|err| panic!("{err}"));

    loop {
        AppLoop.next_frame().await;
        let time = TimeOf::<f64>::since_launch().secs() as float;
        let focused = Draw.focus(rect2(0., 0., 16., 9.));
        DrawQuad::new(focused.got, Color::rgb(0.003, 0.004, 0.008)).draw();
        let center = vec2(8., 4.5);

        // A square conveyor: its sides are 8 chevrons long.
        Draw.set_color(Color::WHITE).set_thickness(0.5);
        let corners = [vec2(-3.5, -3.5), vec2(3.5, -3.5), vec2(3.5, 3.5), vec2(-3.5, 3.5)].map(|corner| center + corner);
        for i in 0..4 {
            flow_line_at(&flow, Segment2::new(corners[i], corners[(i + 1) % 4]), 0.5, time, 1.5, 7. / 8., Color::rgb(1., 0.35, 0.));
        }

        // A turning star: the longer, the faster.
        Draw.set_thickness(0.25);
        for i in 0..10 {
            let length = 1.2 + (i % 3) as float * 0.5;
            let direction = (i as float / 10. + time * 0.03).turn().to_vec2(length);
            let speed = if i % 2 == 0 { length } else { -length };
            flow_line(&flow, Segment2::new(center + direction * 0.3, center + direction), time, speed, 0.4, Color::rgb(0., 0.5, 1.));
        }

        // To the mouse.
        let mouse = match Input.is_mouse_inside() {
            true => focused.pixel_to_world(Input.mouse_pos()),
            false => center + (-time * 0.15).turn().to_vec2(6.),
        };
        Draw.set_thickness(0.35);
        // Anchored at its start, the center: the length only changes where it ends.
        flow_line_at(&flow, Segment2::new(center, mouse), 0., time, 2.5, 0.6, Color::rgb(0.2, 1., 0.3));
        DrawCircle::new(center, 0.2, Color::WHITE).draw();
    }
}

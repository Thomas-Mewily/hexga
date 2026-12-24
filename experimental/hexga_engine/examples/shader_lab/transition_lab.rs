//! Compare lerping shader outputs with lerping shader parameters.
//!
//! Click any preset repeatedly, even mid-transition. The blend preserves both
//! value and velocity (C1 continuity), using two cascaded exponential filters.
//! No snapshots: all three materials keep animating during a crossfade.
//!
//! Run with `cargo run -p hexga_engine --example transition_lab`.
use hexga_engine::prelude::*;

const NAMES: [&str; 3] = ["Cyan stripes", "Amber rings", "Violet waves"];

struct Blend {
    target: usize,
    driver: [float; 3],
    weights: [float; 3],
}

impl Blend {
    fn new() -> Self {
        Self {
            target: 0,
            driver: [1., 0., 0.],
            weights: [1., 0., 0.],
        }
    }

    fn advance(&mut self, dt: float, response: float) {
        // x' = k(target - x), w' = k(x - w). Changing the target changes
        // acceleration, but neither w nor its velocity jumps. The exact update
        // is stable at any frame rate; weights stay positive and sum to one.
        // At `response` seconds, a step has covered approximately 96%.
        let step = 5. * dt / response;
        let decay = (-step).exp();
        for i in 0..3 {
            let target = if i == self.target { 1. } else { 0. };
            let driver_delta = self.driver[i] - target;
            self.weights[i] = target + (self.weights[i] - target + driver_delta * step) * decay;
            self.driver[i] = target + driver_delta * decay;
        }
    }
}

fn preview(rect: Rect2, shader: &Shader, blend: &Blend, mode: Gfloat, time: float) {
    let params = [
        gvec4(blend.weights[0] as Gfloat, blend.weights[1] as Gfloat, blend.weights[2] as Gfloat, 0.),
        gvec4(mode, time as Gfloat, (rect.size.x / rect.size.y) as Gfloat, 0.),
        GVec4::ZERO,
        GVec4::ZERO,
        GVec4::ZERO,
        GVec4::ZERO,
    ];
    Draw.with_shader(shader.clone_handle(), params, |pen| pen.quad(rect));
}

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("Transition lab | interrupt a blend by choosing another preset".to_string());
    let shader = Shader::wgsl(include_str!("transition_lab.wgsl")).expect("invalid transition lab shader");
    Draw.ui_style_mut(|s| {
        let v = UiFloat::viewport_min;
        s.text.body = v(0.022);
        s.text.title = v(0.032);
        s.margin = UiVec::splat(v(0.006));
        s.padding = v(0.012);
        s.button.size.y = v(0.06);
        s.slider.size.y = v(0.035);
        s.slider.thumb = v(0.012);
        s.slider.track = v(0.005);
        s.toggle.size = v(0.025);
    });
    let mut blend = Blend::new();
    let mut response: float = 1.5;
    let mut auto = false;
    let mut pause_patterns = false;
    let mut auto_clock = 0.;
    let mut time = 0.;

    loop {
        let frame = AppLoop.next_frame().await;
        let dt = frame.dt.secs();
        blend.advance(dt, response);
        if !pause_patterns {
            time += dt;
        }
        if auto {
            auto_clock += dt;
            if auto_clock >= 0.65 {
                auto_clock %= 0.65;
                blend.target = (blend.target + 1) % NAMES.len();
            }
        } else {
            auto_clock = 0.;
        }

        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        Draw.ui_root().with_color(rgb(0.012, 0.018, 0.03)).draw();
        let ui = &mut Draw;
        let mut row = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
        let panel_width = row.rect().size.x * 0.3;
        {
            let mut panel = row.ui_panel(UiVec::new(UiFloat::value(panel_width), UiFloat::ZERO), UiSeparatorAxis::Y);
            let mut ui = panel.ui_scroll_area(UiVec::ZERO);
            ui.ui_title("Transition / continuity");
            ui.ui_text("Choose a target mid-blend.");
            for (index, name) in NAMES.into_iter().enumerate() {
                if ui.ui_button(name).is_clicked() {
                    blend.target = index;
                    auto_clock = 0.;
                }
            }
            ui.ui_text(ui_format!("Target: {}", NAMES[blend.target]));
            ui.ui_separator();
            ui.ui_text(ui_format!("Response: {response:.2} seconds"));
            ui.ui_slider_default(&mut response, 0.2..=4., 1.5);
            ui.ui_checkbox(&mut auto, "Auto-interrupt every 0.65s");
            ui.ui_checkbox(&mut pause_patterns, "Pause pattern animation");
            ui.ui_separator();
            ui.ui_text("Live blend weights");
            for (index, name) in NAMES.into_iter().enumerate() {
                ui.ui_text(ui_format!("{name}: {:.0}%", blend.weights[index] * 100.));
            }
            ui.ui_separator();
            ui.ui_text("Retargeting preserves blend value and velocity.");
            ui.ui_text("Response sets settling time, not a hard deadline.");
            ui.ui_text("Pause patterns to isolate the transition motion.");
        }
        let canvas = row.ui_alloc(UiVec::ZERO).rect;
        drop(row);
        // Two equally sized previews: the exact same weights and animation time.
        let upper = Rect2::new(canvas.pos + canvas.size * vec2(0.02, 0.55), canvas.size * vec2(0.96, 0.37));
        let lower = Rect2::new(canvas.pos + canvas.size * vec2(0.02, 0.07), canvas.size * vec2(0.96, 0.37));
        preview(upper, &shader, &blend, 0., time);
        preview(lower, &shader, &blend, 1., time);
        let label_size = canvas.size.y * 0.025;
        DrawText::new(
            "OUTPUT LERP: patterns fade into each other",
            upper.pos + vec2(0., upper.size.y + label_size),
            label_size,
        )
        .draw();
        DrawText::new(
            "PARAMETER LERP: one pattern changes shape",
            lower.pos + vec2(0., lower.size.y + label_size),
            label_size,
        )
        .draw();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shader_validates() {
        match Shader::wgsl(include_str!("transition_lab.wgsl")) {
            Err(ShaderError::GpuNotInit) | Ok(_) => {}
            Err(error) => panic!("invalid shader: {error}"),
        }
    }

    #[test]
    fn retarget_preserves_value_and_velocity_and_keeps_convex_weights() {
        let mut blend = Blend::new();
        blend.target = 1;
        blend.advance(0.3, 1.5);
        let before = blend.weights;
        let velocity = std::array::from_fn::<_, 3, _>(|i| blend.driver[i] - blend.weights[i]);
        blend.target = 2;
        assert_eq!(blend.weights, before);
        assert_eq!(std::array::from_fn::<_, 3, _>(|i| blend.driver[i] - blend.weights[i]), velocity);
        for i in 0..1000 {
            blend.target = i % 3;
            blend.advance(0.016, 1.5);
            assert!((blend.weights.iter().sum::<float>() - 1.).abs() < 0.0001);
            assert!(blend.weights.iter().all(|w| *w >= 0. && *w <= 1.));
        }
        blend.target = 2;
        blend.advance(10., 1.5);
        assert!((blend.weights[2] - 1.).abs() < 0.0001);
    }

    #[test]
    fn update_is_independent_of_frame_partition() {
        let mut single = Blend::new();
        let mut split = Blend::new();
        single.target = 1;
        split.target = 1;
        single.advance(0.5, 1.5);
        for _ in 0..50 {
            split.advance(0.01, 1.5);
        }
        for i in 0..3 {
            assert!((single.weights[i] - split.weights[i]).abs() < 0.0001);
        }
    }
}

//! A custom [`UiTheme`]: the panels, the buttons and the window are frosted glass ([`FrostedGlass`]) over an animated scene.
//!
//! The theme draws with `Draw` itself (`UiPainter::as_any_mut`): the part of the scene behind each element, blurred and
//! distorted. The scene is drawn on a [`RenderTarget`] first, then on the screen.
//! - Hover the buttons: they get clearer, and more blurred.
//! - "-" and "+" change the blur. The button with the guard shows an image, bigger while it is hot.
//! - Drag the title bar of the window.
//!
//! Run with `cargo run -p hexga_ui --example glass_theme`
use hexga_engine::prelude::*;

/// The panels, the buttons and the window are frosted glass: the part of the scene behind them, blurred and distorted.
struct GlassTheme {
    /// Drawn on the whole viewport.
    scene: Texture,
    blur: float,
}
impl GlassTheme {
    fn glass(&self, painter: &mut dyn UiPainter, rect: Rect2, tint: Color, blur: float) {
        let Some(draw) = painter.as_any_mut().downcast_mut::<Draw>() else {
            return painter.paint_rect(rect, tint);
        };
        // The part of the scene behind the element, in its uv: 0 at the top, like the pixels.
        let viewport = draw.viewport().rect;
        let pixel = draw.ui_rect_to_pixel(rect);
        let uv = Rect2::new((pixel.pos - viewport.pos) / viewport.size, pixel.size / viewport.size);
        let glass = FrostedGlass { blur, distortion: 2.5, size: 2., tint };
        rect.with_texture(DrawTexture::new(self.scene.clone_handle()).with_uv(uv)).with(glass).draw();
    }
}
impl UiTheme for GlassTheme {
    fn panel(&self, painter: &mut dyn UiPainter, style: &UiStyle, rect: Rect2) {
        self.glass(painter, rect, Color::rgba(0.7, 0.8, 1., 0.1), self.blur);
        let line = painter.paint_world(style.line);
        painter.paint_outline(rect, line, Color::rgba(1., 1., 1., 0.25));
    }
    fn button(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2) {
        // Clearer and more blurred when hot, darker when held down.
        let tint = if look.active { Color::rgba(0.05, 0.15, 0.5, 0.5) } else { Color::rgba(0.8, 0.9, 1., 0.08 + 0.22 * look.hover) };
        self.glass(painter, rect, tint, self.blur * (1. + look.hover));
        let line = painter.paint_world(style.line);
        painter.paint_outline(rect, line, Color::rgba(1., 1., 1., (0.3 + 0.6 * look.hover) * look.fade(style.fade_in)));
    }
    fn window(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, title_bar: Rect2) {
        self.glass(painter, rect, Color::rgba(0.6, 0.7, 1., 0.15), self.blur * 1.5);
        painter.paint_rect(title_bar, Color::rgba(1., 1., 1., if look.active { 0.25 } else { 0.1 }));
        let line = painter.paint_world(style.line);
        painter.paint_outline(rect, line, Color::rgba(1., 1., 1., 0.4));
    }
}

fn draw_scene(rock: &Texture, time: float) {
    let world = Rect2::ASPECT_16_9;
    let focused = Draw.focus(world);
    focused.got.with_color(Color::rgba(0.02, 0.01, 0.04, 1.)).draw();
    world.with_texture(rock).draw();
    for i in 0..14 {
        let turn = i as float / 14.;
        let pos = vec2(8., 4.5) + (turn + time * 0.04).turn().to_vec2(1.) * vec2(6.5, 3.4);
        DrawCircle::new(pos, 0.7 + 0.3 * (time + i as float).sin()).with(hsla(turn, 1., 0.5, 1.).to_rgba()).draw();
    }
    Draw.set_color(Color::WHITE).set_thickness(0.08);
    for i in 0..7 {
        let x = 0.5 + i as float * 2.5 + (time * 0.5).sin();
        Segment2::new(vec2(x, 0.5), vec2(x + 1.5, 8.5)).draw();
    }
}

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("../hexga_engine/asset", "experimental/hexga_engine/asset");
    CurrentWindow.set_title("hexga_ui: a frosted glass theme".to_string());
    let rock = Texture::load("experimental/hexga_engine/asset/rock").expect("failed to read the rock");
    let guard = Texture::load("experimental/hexga_engine/asset/guard").expect("failed to read the guard");
    let mut scene = RenderTarget::new(vec2i(960, 540));
    let mut blur: float = 8.;
    let (mut animated, mut window_open) = (true, true);
    let mut time: float = 0.;

    loop {
        AppLoop.next_frame().await;
        if animated {
            time += Draw.ui_dt();
        }
        // The scene has the size of the screen: the glass shows it pixel for pixel.
        let size = Draw.viewport().rect.size;
        let size = vec2i(size.x.max(1.) as int, size.y.max(1.) as int);
        if scene.size() != size {
            scene = RenderTarget::new(size);
        }
        Draw.with_render_target(scene.clone_handle(), |pen| {
            pen.clear_target(Color::BLACK);
            draw_scene(&rock, time);
        });

        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        ui.ui_root().with_texture(Texture::from(&scene)).draw();
        ui.ui_set_theme(GlassTheme { scene: Texture::from(&scene), blur });
        ui.ui_style_mut(|style| {
            style.color.text = Color::WHITE;
            style.color.text_dim = Color::rgba(0.75, 0.8, 0.9, 1.);
        });

        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
        {
            let mut left = columns.ui_panel(UiVec::new(UiFloat::monitor_min(0.36), UiFloat::ZERO), UiSeparatorAxis::Y);
            left.ui_title("Frosted glass");
            left.ui_add(UiText::caption("A custom UiTheme over a scene."));
            {
                let mut row = left.ui_container(UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.05)), UiSeparatorAxis::X);
                let side = UiVec::splat(UiFloat::monitor_min(0.04));
                if row.ui_set_next_size(side).ui_button("-").is_clicked() {
                    blur = (blur - 2.).max(0.);
                }
                if row.ui_set_next_size(side).ui_button("+").is_clicked() {
                    blur = (blur + 2.).min(32.);
                }
                row.ui_text(ui_format!("Blur: {blur}"));
            }
            left.ui_add(UiProgressBar::from_range(blur, 0., 32.));
            left.ui_checkbox(&mut animated, "Animated");
            if left.ui_button(if window_open { "Close the window" } else { "Open the window" }).is_clicked() {
                window_open = !window_open;
            }
            // An image in a button: bigger while hot.
            let aspect = guard.size().to_float();
            let image = |side: float| UiImage::new(&guard, UiVec::splat(UiFloat::monitor_min(side))).with_aspect(aspect);
            left.ui_set_next_size(UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.2)));
            left.ui_add(UiButton::new(image(0.12)).with_hover(image(0.17)));
        }
        {
            let mut right = columns.ui_container(UiVec::ZERO, UiSeparatorAxis::Y);
            right.ui_space(UiFloat::monitor_min(0.05));
            let cell = UiVec::new(UiFloat::monitor_min(0.16), UiFloat::monitor_min(0.08));
            let mut grid = right.ui_grid(UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.26)), cell);
            for name in ["Play", "Load", "Options", "Credits", "Quit", "Glass", "Blur", "Frost"] {
                grid.ui_button(name);
            }
        }
        drop(columns);

        let window = UiWindow::new(UiText::title("Glass window")).with_align(UiAlign(vec2(0.6, 0.15)));
        if let Some(mut window) = ui.ui_window(&window, &mut window_open) {
            window.ui_text("What is behind me is blurred.");
            window.ui_add(UiProgressBar::new(0.5 + 0.5 * time.sin()));
            window.ui_button("A glass button");
        }
    }
}

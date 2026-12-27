//! A theme of frosted glass: the panels, the buttons and the window are frosted glass ([`UiGlass`]) over an animated scene.
//!
//! The theme is data: its slices ([`UiSlices`]) draw the part of the scene behind each element, blurred and distorted. The
//! scene is drawn on a [`RenderTarget`] first, then on the screen.
//! - Hover the buttons: they get clearer.
//! - "-" and "+" change the blur. The button with the guard shows an image, bigger while it is hot.
//! - Drag the title bar of the window.
//!
//! Run with `cargo run -p hexga_ui --example glass_theme`
use hexga_engine::prelude::*;

/// The panels, the buttons and the window are frosted glass ([`UiGlass`]): the part of the scene behind them, blurred and
/// distorted. A theme as data: the slices of the theme of `Draw`, tinted by their state.
fn glass_theme(scene: &Texture, blur: float) -> UiDrawTheme {
    let glass = |blur: float, outline: float| {
        let glass = UiGlass::new(scene.clone_handle(), blur).with_outline(Color::rgba(1., 1., 1., outline));
        // No border: the glass is drawn whole.
        UiSlice::new(NineSlice::uniform(UiThemeImage::from(glass), 0.), UiFloat::ZERO)
    };
    let slices = UiSlices::new()
        .with_panel(glass(blur, 0.25).with_color(Color::rgba(0.7, 0.8, 1., 0.1)))
        // Clearer when hot, darker when held down.
        .with_button(glass(blur, 0.4).with_color(Color::rgba(0.8, 0.9, 1., 0.08)).with_hot(Color::rgba(0.8, 0.9, 1., 0.3)).with_active(Color::rgba(0.05, 0.15, 0.5, 0.5)))
        .with_window(glass(blur * 1.5, 0.4).with_color(Color::rgba(0.6, 0.7, 1., 0.15)))
        .with_title_bar(glass(0., 0.).with_color(Color::rgba(1., 1., 1., 0.1)).with_hot(Color::rgba(1., 1., 1., 0.15)).with_active(Color::rgba(1., 1., 1., 0.25)));
    UiDrawTheme::new().with_slices(slices)
}

fn draw_scene(rock: &Texture, time: float) {
    let world = Rect2::ASPECT_16_9;
    let focused = Draw.focus(world);
    Draw.quad().rect(focused.got).color(Color::rgba(0.02, 0.01, 0.04, 1.));
    Draw.quad().rect(world).texture(rock);
    for i in 0..14 {
        let turn = i as float / 14.;
        let pos = vec2(8., 4.5) + (turn + time * 0.04).turn().to_vec2(1.) * vec2(6.5, 3.4);
        Draw.circle().center(pos).radius(0.7 + 0.3 * (time + i as float).sin()).color(hsla(turn, 1., 0.5, 1.).to_rgba());
    }
    Draw.set_color(Color::WHITE).set_thickness(0.08);
    for i in 0..7 {
        let x = 0.5 + i as float * 2.5 + (time * 0.5).sin();
        Draw.line().from(vec2(x, 0.5)).to(vec2(x + 1.5, 8.5));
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
        Draw.quad().rect(ui.ui_root()).texture(Texture::from(&scene));
        ui.ui_set_theme(glass_theme(&Texture::from(&scene), blur));
        ui.ui_style_mut(|style| {
            style.color.text = Color::WHITE;
            style.color.text_dim = Color::rgba(0.75, 0.8, 0.9, 1.);
        });

        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
        {
            let mut left = columns.ui_panel(UiVec::new(UiFloat::monitor_min(0.36), UiFloat::ZERO), UiSeparatorAxis::Y);
            left.ui_title("Frosted glass");
            left.ui_add(UiText::caption("A theme of glass over a scene."));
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

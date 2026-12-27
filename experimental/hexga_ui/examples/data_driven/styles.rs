//! Different looks on the same screen: each panel is drawn with its own style (the look as data: [`UiStyle`]) and its own
//! theme (the look as data too, drawn by the code of [`UiTheme`]), with `ui_scope_style` and `ui_scope_theme`. Dropped, the scopes give the previous
//! look back.
//!
//! - The four panels show the same values: click, check or slide in one of them, the others follow.
//! - "Default": `UiStyle::DEFAULT` and the default theme (`UiThemeShape::Flat`). Under it, a part with its own style, nested in the panel
//!   (`ui_scope_style_mut`): red, without margins.
//! - "Light": `UiStyle::LIGHT` with an orange accent, and round corners (`UiThemeShape::Round`).
//! - "Terminal": small texts, no animation, only outlines (`UiThemeShape::Outline`): the bars are made of blocks, the radios are
//!   diamonds.
//! - "Candy": big texts and elements, and the same theme as "Light" with rounder corners: pills.
//!
//! Run with `cargo run -p hexga_ui --example styles`
use hexga_engine::prelude::*;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Difficulty {
    Easy,
    Normal,
    Hard,
}

/// What the panels show: the same values in each one.
struct Values {
    clicks: usize,
    sound: bool,
    music: bool,
    difficulty: Difficulty,
    volume: float,
    name: String,
}
impl Default for Values {
    fn default() -> Self {
        Self { clicks: 0, sound: true, music: false, difficulty: Difficulty::Normal, volume: 0.6, name: "Ferris".to_string() }
    }
}

/// A look: its style and its theme, in an `Rc` to use them each frame without allocating.
struct Look {
    name: &'static str,
    about: &'static str,
    style: Rc<UiStyle>,
    theme: Rc<UiDrawTheme>,
}

/// `UiStyle::LIGHT` with an orange accent.
fn light() -> UiStyle {
    let mut style = UiStyle::LIGHT;
    style.color.accent = Color::rgba(1., 0.25, 0.02, 1.);
    style
}

/// Green on black, small, without animation.
fn terminal() -> UiStyle {
    let mut style = UiStyle::DEFAULT;
    style.color = UiPalette {
        background: Color::rgba(0., 0.004, 0.001, 1.),
        surface: Color::rgba(0., 0.02, 0.004, 1.),
        hot: Color::rgba(0., 0.06, 0.012, 1.),
        active: Color::rgba(0., 0.12, 0.02, 1.),
        accent: Color::rgba(0.1, 1., 0.15, 1.),
        text: Color::rgba(0.25, 0.9, 0.3, 1.),
        text_dim: Color::rgba(0.03, 0.25, 0.05, 1.),
        border: Color::rgba(0.02, 0.3, 0.05, 1.),
        on_accent: Color::rgba(0., 0., 0., 1.),
        danger: Color::rgba(1., 0.1, 0.1, 1.),
        warning: Color::rgba(1., 0.6, 0.05, 1.),
        success: Color::rgba(0.1, 1., 0.15, 1.),
        info: Color::rgba(0.1, 0.8, 0.9, 1.),
    };
    // The pixel font at its size: a line of 17 pixels on a monitor 1080 pixels high.
    let small = UiFloat::monitor_min(0.0158);
    (style.text.body, style.text.caption) = (small, small);
    style.text.title = UiFloat::monitor_min(0.0315);
    style.margin_coef = 0.5;
    (style.fade_in, style.hover_time, style.toggle.time, style.switch.time) = (0., 0., 0., 0.);
    style.button.size.y = UiFloat::monitor_min(0.026);
    style.field.size.y = UiFloat::monitor_min(0.026);
    style.slider.size.y = UiFloat::monitor_min(0.024);
    style.toggle.size = UiFloat::monitor_min(0.018);
    style.switch.size = UiVec::new(UiFloat::monitor_min(0.036), UiFloat::monitor_min(0.018));
    style
}

/// Pink on purple, big.
fn candy() -> UiStyle {
    let mut style = UiStyle::DEFAULT;
    style.color = UiPalette {
        background: Color::rgba(0.05, 0.008, 0.07, 1.),
        surface: Color::rgba(0.16, 0.025, 0.2, 1.),
        hot: Color::rgba(0.32, 0.05, 0.36, 1.),
        active: Color::rgba(0.08, 0.012, 0.1, 1.),
        accent: Color::rgba(1., 0.12, 0.45, 1.),
        text: Color::rgba(1., 0.9, 0.97, 1.),
        text_dim: Color::rgba(0.5, 0.25, 0.55, 1.),
        border: Color::rgba(0.4, 0.08, 0.45, 1.),
        on_accent: Color::rgba(1., 1., 1., 1.),
        danger: Color::rgba(0.75, 0.02, 0.03, 1.),
        warning: Color::rgba(1., 0.4, 0.05, 1.),
        success: Color::rgba(0.1, 0.7, 0.35, 1.),
        info: Color::rgba(0.2, 0.4, 1., 1.),
    };
    style.text.title = UiFloat::monitor_min(0.047);
    style.text.caption = style.text.body;
    style.margin_coef = 1.4;
    style.padding = UiFloat::monitor_min(0.014);
    style.button.size.y = UiFloat::monitor_min(0.046);
    style.field.size.y = UiFloat::monitor_min(0.046);
    style.progress_bar.size.y = UiFloat::monitor_min(0.028);
    style.toggle.size = UiFloat::monitor_min(0.036);
    style.switch.size = UiVec::new(UiFloat::monitor_min(0.066), UiFloat::monitor_min(0.036));
    style
}

const DIFFICULTIES: [(Difficulty, &str); 3] = [(Difficulty::Easy, "Easy"), (Difficulty::Normal, "Normal"), (Difficulty::Hard, "Hard")];

/// The same elements in each panel, with its look.
fn showcase(ui: &mut Draw, values: &mut Values) {
    if ui.ui_button(ui_format!("Clicked {} times", values.clicks)).is_clicked() {
        values.clicks += 1;
    }
    ui.ui_checkbox(&mut values.sound, "Sound");
    ui.ui_switch(&mut values.music, "Music");
    for (value, name) in DIFFICULTIES {
        ui.ui_radio(&mut values.difficulty, value, name);
    }
    ui.ui_radios(&mut values.difficulty, &DIFFICULTIES, UiChoiceLook::Button);
    ui.ui_property("Volume").ui_slider(&mut values.volume, 0. ..=1.);
    ui.ui_progress_bar(values.volume);
    ui.ui_property("Name").ui_text_input(&mut values.name);
    ui.ui_add(UiText::caption(ui_format!("{} plays on {:?}", values.name, values.difficulty)));
}

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: styles".to_string());

    let looks = [
        Look { name: "Default", about: "UiStyle::DEFAULT", style: Rc::new(UiStyle::DEFAULT), theme: Rc::new(UiDrawTheme::new()) },
        Look { name: "Light", about: "Orange, round corners", style: Rc::new(light()), theme: Rc::new(UiDrawTheme::new().with_shape(UiThemeShape::Round { corner: 0.3 })) },
        Look { name: "Terminal", about: "Small, no animation, only outlines", style: Rc::new(terminal()), theme: Rc::new(UiDrawTheme::new().with_shape(UiThemeShape::Outline)) },
        Look { name: "Candy", about: "Big, pills", style: Rc::new(candy()), theme: Rc::new(UiDrawTheme::new().with_shape(UiThemeShape::Round { corner: 0.5 })) },
    ];
    let mut values = Values::default();

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.02, 0.022, 0.028, 1.));

        // The rest of the screen keeps the style of the ui.
        let mut screen = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::Y);
        screen.ui_title("Four looks on the same screen");
        screen.ui_add(UiText::caption("Each panel has its own style and theme. They show the same values: change one, the others follow."));
        let mut columns = screen.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
        let width = columns.rect().size.x / looks.len() as float;
        for (i, look) in looks.iter().enumerate() {
            let mut styled = columns.ui_scope_style(look.style.clone_handle());
            let mut styled = styled.ui_scope_theme(look.theme.clone_handle());
            // The last one takes what is left.
            let margin = styled.ui_world(&look.style.margin.x) * look.style.margin_coef;
            let width = if i + 1 == looks.len() { UiFloat::ZERO } else { UiFloat::value(width - margin * 2.) };
            let mut panel = styled.ui_panel(UiVec::new(width, UiFloat::ZERO), UiSeparatorAxis::Y);
            panel.ui_title(look.name);
            panel.ui_add(UiText::caption(look.about));
            panel.ui_separator();
            showcase(&mut panel, &mut values);

            if i == 0 {
                // A part with its own style, nested in the panel: from the style of the panel.
                panel.ui_separator();
                let mut danger = panel.ui_scope_style_mut(|style| {
                    style.color.background = Color::rgba(0.08, 0.004, 0.004, 1.);
                    style.color.surface = Color::rgba(0.3, 0.015, 0.01, 1.);
                    style.color.hot = Color::rgba(0.6, 0.04, 0.02, 1.);
                    style.color.accent = Color::rgba(1., 0.05, 0.02, 1.);
                    style.margin_coef = 0.;
                });
                let mut part = danger.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
                part.ui_text("Nested, without margins");
                if part.ui_button("Reset the values").is_clicked() {
                    values = Values::default();
                }
                part.ui_progress_bar(1. - values.volume);
            }
        }
    }
}

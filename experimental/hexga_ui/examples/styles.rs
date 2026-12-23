//! Different looks on the same screen: each panel is drawn with its own style (the look as data: [`UiStyle`]) and its own
//! theme (the look as code: [`UiTheme`]), with `ui_scope_style` and `ui_scope_theme`. Dropped, the scopes give the previous
//! look back.
//!
//! - The four panels show the same values: click, check or slide in one of them, the others follow.
//! - "Default": `UiStyle::DEFAULT` and `UiDefaultTheme`. Under it, a part with its own style, nested in the panel
//!   (`ui_scope_style_mut`): red, without margins.
//! - "Light": `UiStyle::LIGHT` with an orange accent, and round corners (the theme `Rounded`).
//! - "Terminal": small texts, no animation, only outlines (the theme `Outline`): the bars are made of blocks, the radios are
//!   diamonds.
//! - "Candy": big texts and elements, and the same theme as "Light" with rounder corners: pills.
//!
//! Run with `cargo run -p hexga_ui --example styles`
use hexga_easing::back_out;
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
    theme: Rc<dyn UiTheme>,
}

/// The buttons, the fields, the bars and the panels have round corners: the radius is `corner` times their shortest side
/// (`0.5`: pills).
struct Rounded {
    corner: float,
}
impl Rounded {
    const STEPS: usize = 6;

    /// The outline of a rectangle with round corners: a convex polygon, so a translucent color is even.
    fn points(&self, rect: Rect2) -> [Vec2; 4 * (Self::STEPS + 1)] {
        let radius = rect.size.x.abs().min(rect.size.y.abs()) * self.corner;
        let (min, max) = (rect.min_corner(), rect.max_corner());
        let centers = [vec2(max.x - radius, max.y - radius), vec2(min.x + radius, max.y - radius), vec2(min.x + radius, min.y + radius), vec2(max.x - radius, min.y + radius)];
        let mut points = [Vec2::ZERO; 4 * (Self::STEPS + 1)];
        for (corner, center) in centers.into_iter().enumerate() {
            for step in 0..=Self::STEPS {
                let turn = (corner as float + step as float / Self::STEPS as float) / 4.;
                points[corner * (Self::STEPS + 1) + step] = center + turn.turn().to_vec2(radius);
            }
        }
        points
    }
    fn fill(&self, painter: &mut dyn UiPainter, rect: Rect2, color: Color) {
        painter.paint_polygon(&self.points(rect), color);
    }
    fn outline(&self, painter: &mut dyn UiPainter, rect: Rect2, thickness: float, color: Color) {
        painter.paint_polyline(&self.points(rect), true, thickness, color);
    }
}
impl UiTheme for Rounded {
    fn panel(&self, painter: &mut dyn UiPainter, style: &UiStyle, rect: Rect2) {
        // Less round than the elements in it.
        Rounded { corner: self.corner * 0.12 }.fill(painter, rect, style.color.background);
    }
    fn button(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2) {
        self.fill(painter, rect, style.color.surface_for(look).faded(look.fade(style.fade_in)));
    }
    fn toggle_button(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, checked: float) {
        let color = style.color.surface_for(look).lerp(style.color.accent, checked.clamp(0., 1.));
        self.fill(painter, rect, color.faded(look.fade(style.fade_in)));
    }
    fn checkbox(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, checked: float) {
        let fade = look.fade(style.fade_in);
        self.fill(painter, rect, style.color.surface_for(look).faded(fade));
        if checked > 0. {
            let mark = Rect2::new_centered(rect.center(), rect.size * style.toggle.mark * back_out(checked.clamp(0., 1.)));
            self.fill(painter, mark, style.color.accent.faded(fade));
        }
    }
    fn progress_bar(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, value: float) {
        let fade = look.fade(style.fade_in);
        self.fill(painter, rect, style.color.surface.faded(fade));
        let filled = Rect2::new(rect.pos, vec2(rect.size.x * value.clamp(0., 1.), rect.size.y));
        if filled.size.x > 0. {
            self.fill(painter, filled, style.color.accent.faded(fade));
        }
    }
    fn field(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, focused: bool) {
        let fade = look.fade(style.fade_in);
        self.fill(painter, rect, style.color.active.lerp(style.color.surface, look.hover * 0.5).faded(fade));
        let line = painter.paint_world(style.line);
        let border = if focused { style.color.accent } else { style.color.border };
        self.outline(painter, rect, line, border.faded(fade));
    }
    fn list_item(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, selected: bool) {
        let fade = look.fade(style.fade_in);
        if selected {
            self.fill(painter, rect, style.color.accent.faded(fade * (0.55 + 0.25 * look.hover)));
        } else if look.hover > 0. {
            self.fill(painter, rect, style.color.surface_for(look).faded(fade * look.hover));
        }
    }
}

/// Only outlines, like on a terminal: the hot element is filled with a dim color. The bars are made of blocks, the radios
/// are diamonds.
struct Outline;
impl Outline {
    /// The 4 corners of the diamond in `rect`.
    fn diamond(rect: Rect2) -> [Vec2; 4] {
        let (center, half) = (rect.center(), rect.size / 2.);
        [vec2(center.x + half.x, center.y), vec2(center.x, center.y + half.y), vec2(center.x - half.x, center.y), vec2(center.x, center.y - half.y)]
    }
}
impl UiTheme for Outline {
    fn panel(&self, painter: &mut dyn UiPainter, style: &UiStyle, rect: Rect2) {
        painter.paint_rect(rect, style.color.background);
        let line = painter.paint_world(style.line);
        painter.paint_outline(rect, line, style.color.border);
    }
    fn button(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2) {
        if look.active || look.hover > 0. {
            painter.paint_rect(rect, style.color.surface_for(look));
        }
        let line = painter.paint_world(style.line);
        painter.paint_outline(rect, line, style.color.border.lerp(style.color.accent, look.hover));
    }
    fn toggle_button(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, checked: float) {
        self.button(painter, style, look, rect);
        if checked > 0. {
            let line = painter.paint_world(style.line) * 2.;
            painter.paint_outline(rect, line, style.color.accent.faded(checked.clamp(0., 1.)));
        }
    }
    fn checkbox(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, checked: float) {
        let line = painter.paint_world(style.line);
        painter.paint_outline(rect, line, style.color.border.lerp(style.color.accent, look.hover));
        if checked > 0. {
            painter.paint_rect(Rect2::new_centered(rect.center(), rect.size * style.toggle.mark * checked.clamp(0., 1.)), style.color.accent);
        }
    }
    fn radio(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, selected: float) {
        let line = painter.paint_world(style.line);
        painter.paint_polyline(&Self::diamond(rect), true, line, style.color.border.lerp(style.color.accent, look.hover));
        if selected > 0. {
            let mark = Rect2::new_centered(rect.center(), rect.size * style.toggle.mark * selected.clamp(0., 1.));
            painter.paint_polygon(&Self::diamond(mark), style.color.accent);
        }
    }
    fn switch(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, value: float) {
        let line = painter.paint_world(style.line);
        let value = value.clamp(0., 1.);
        painter.paint_outline(rect, line, style.color.border.lerp(style.color.accent, look.hover.max(value)));
        // A square knob, from the left to the right.
        let side = rect.size.y.abs() - line * 4.;
        let x = rect.pos.x + line * 2. + (rect.size.x - side - line * 4.) * value;
        painter.paint_rect(Rect2::new(vec2(x, rect.center().y - side / 2.), Vec2::splat(side)), style.color.text_dim.lerp(style.color.accent, value));
    }
    fn progress_bar(&self, painter: &mut dyn UiPainter, style: &UiStyle, _look: &UiLook, rect: Rect2, value: float) {
        // Blocks a bit wider than high, the filled ones up to `value`.
        let height = rect.size.y.abs();
        let count = (rect.size.x / (height * 1.5)).floor().max(1.) as usize;
        let (step, gap) = (rect.size.x / count as float, height * 0.3);
        let filled = (value.clamp(0., 1.) * count as float).round() as usize;
        for i in 0..count {
            let block = Rect2::new(vec2(rect.pos.x + step * i as float, rect.pos.y), vec2(step - gap, rect.size.y));
            painter.paint_rect(block, if i < filled { style.color.accent } else { style.color.surface });
        }
    }
    fn slider(&self, painter: &mut dyn UiPainter, style: &UiStyle, _look: &UiLook, track: Rect2, fill: Rect2) {
        // A thin line.
        let line = painter.paint_world(style.line);
        let thin = |rect: Rect2| Rect2::new(vec2(rect.pos.x, rect.center().y - line / 2.), vec2(rect.size.x, line));
        painter.paint_rect(thin(track), style.color.border);
        if fill.size.x > 0. {
            painter.paint_rect(Rect2::new(vec2(fill.pos.x, fill.center().y - line), vec2(fill.size.x, line * 2.)), style.color.accent);
        }
    }
    fn slider_thumb(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, center: Vec2, radius: Vec2) {
        let rect = Rect2::new_centered(center, radius * 1.6);
        painter.paint_rect(rect, style.color.background);
        let line = painter.paint_world(style.line);
        painter.paint_outline(rect, line, if look.active { style.color.accent } else { style.color.text_dim.lerp(style.color.text, look.hover) });
    }
    fn field(&self, painter: &mut dyn UiPainter, style: &UiStyle, look: &UiLook, rect: Rect2, focused: bool) {
        let line = painter.paint_world(style.line);
        let border = if focused { style.color.accent } else { style.color.border.lerp(style.color.text_dim, look.hover) };
        painter.paint_outline(rect, line, border);
    }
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
    ui.ui_radios(&mut values.difficulty, &DIFFICULTIES, UiToggleLook::Button);
    ui.ui_property("Volume").ui_slider(&mut values.volume, 0. ..=1.);
    ui.ui_progress_bar(values.volume);
    ui.ui_property("Name").ui_text_input(&mut values.name);
    ui.ui_add(UiText::caption(ui_format!("{} plays on {:?}", values.name, values.difficulty)));
}

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: styles".to_string());

    let looks = [
        Look { name: "Default", about: "UiStyle::DEFAULT", style: Rc::new(UiStyle::DEFAULT), theme: Rc::new(UiDefaultTheme) },
        Look { name: "Light", about: "Orange, round corners", style: Rc::new(light()), theme: Rc::new(Rounded { corner: 0.3 }) },
        Look { name: "Terminal", about: "Small, no animation, only outlines", style: Rc::new(terminal()), theme: Rc::new(Outline) },
        Look { name: "Candy", about: "Big, pills", style: Rc::new(candy()), theme: Rc::new(Rounded { corner: 0.5 }) },
    ];
    let mut values = Values::default();

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        ui.ui_root().with_color(Color::rgba(0.02, 0.022, 0.028, 1.)).draw();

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

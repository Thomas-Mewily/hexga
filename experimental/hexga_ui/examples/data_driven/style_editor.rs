//! Changes the style of the ui while it runs: the style is data (`UiStyle`), read again by each element when it is drawn.
//!
//! - The left side edits the style, the right side shows the elements with it. The editor is drawn with the style too: it
//!   changes with it.
//! - "Dark" and "Light" choose the palette, "-" and "+" the hue of its accent color.
//! - "-" and "+" change a number of the style. The sizes are a part of the smallest side of the monitor.
//! - The marks of the checkboxes and of the radios pop in, and shrink away.
//! - The switches slide when they change: click them, the checkbox "Sound", or "Flip the switches".
//! - "Reset" goes back to `UiStyle::DEFAULT`.
//! - Drag the title bar of the window, and the corner of the area.
//!
//! Run with `cargo run -p hexga_ui --example style_editor`
use hexga_engine::prelude::*;

/// A number of the style, changed with "-" and "+".
struct Setting {
    name: &'static str,
    /// Shown after the number.
    unit: &'static str,
    /// The number shown is the value times this: ex: `100` for a percent.
    shown: float,
    step: float,
    min: float,
    max: float,
    field: fn(&mut UiStyle) -> &mut float,
}
impl Setting {
    /// A size, as a part of the smallest side of the monitor: shown as a percent.
    const fn size(name: &'static str, step: float, min: float, max: float, field: fn(&mut UiStyle) -> &mut float) -> Self {
        Self { name, unit: " %", shown: 100., step, min, max, field }
    }
    /// A duration, in seconds.
    const fn time(name: &'static str, step: float, max: float, field: fn(&mut UiStyle) -> &mut float) -> Self {
        Self { name, unit: " s", shown: 1., step, min: 0., max, field }
    }
}

const TEXT: [Setting; 3] = [
    Setting::size("Body", 0.002, 0.012, 0.04, |style| &mut style.text.body.monitor_min),
    Setting::size("Title", 0.002, 0.016, 0.06, |style| &mut style.text.title.monitor_min),
    Setting::size("Caption", 0.002, 0.01, 0.03, |style| &mut style.text.caption.monitor_min),
];
const ANIMATION: [Setting; 4] = [
    Setting::time("Fade in", 0.05, 1., |style| &mut style.fade_in),
    Setting::time("Hover", 0.02, 0.5, |style| &mut style.hover_time),
    Setting::time("Switch slide", 0.05, 1., |style| &mut style.switch.time),
    Setting::time("Toggle pop", 0.04, 1., |style| &mut style.toggle.time),
];
const SIZES: [Setting; 12] = [
    Setting { name: "Margin", unit: "x", shown: 1., step: 0.25, min: 0., max: 3., field: |style| &mut style.margin_coef },
    Setting::size("Padding", 0.002, 0., 0.03, |style| &mut style.padding.monitor_min),
    Setting::size("Line", 0.001, 0., 0.01, |style| &mut style.line.monitor_min),
    Setting::size("Button", 0.004, 0.02, 0.08, |style| &mut style.button.size.y.monitor_min),
    Setting::size("Button padding", 0.002, 0., 0.02, |style| &mut style.button.padding.x.monitor_min),
    Setting::size("Toggle", 0.002, 0.014, 0.05, |style| &mut style.toggle.size.monitor_min),
    Setting { name: "Toggle mark", unit: " %", shown: 100., step: 0.05, min: 0.1, max: 1., field: |style| &mut style.toggle.mark },
    Setting::size("Switch width", 0.004, 0.02, 0.12, |style| &mut style.switch.size.x.monitor_min),
    Setting::size("Switch height", 0.002, 0.012, 0.06, |style| &mut style.switch.size.y.monitor_min),
    Setting::size("Progress bar", 0.002, 0.004, 0.04, |style| &mut style.progress_bar.size.y.monitor_min),
    Setting::size("Window title", 0.004, 0.02, 0.08, |style| &mut style.window.title.monitor_min),
    Setting::size("Resize handle", 0.002, 0.008, 0.04, |style| &mut style.area.handle.monitor_min),
];

/// The height of a row of buttons with the current style (a button and its margins), and the size of a square button.
fn row<D: UiDrawer>(ui: &mut D) -> (UiVec, UiVec) {
    let style = ui.ui_style();
    let button = ui.ui_world(&style.button.size.y).max(ui.ui_world(&style.text.body) + 2. * ui.ui_world(&style.button.padding.y));
    let margin = ui.ui_world(&style.margin.y) * style.margin_coef;
    (UiVec::new(UiFloat::ZERO, UiFloat::value(button + 2. * margin)), UiVec::splat(UiFloat::value(button)))
}

/// "-", "+" and a text, in a row: `-1` or `1` when one of them is clicked, else `0`.
fn stepper<D: UiDrawer>(ui: &mut D, text: impl UiFormat) -> float {
    let (size, side) = row(ui);
    let mut row = ui.ui_container(size, UiSeparatorAxis::X);
    let mut step = 0.;
    if row.ui_set_next_size(side).ui_button("-").is_clicked() {
        step -= 1.;
    }
    if row.ui_set_next_size(side).ui_button("+").is_clicked() {
        step += 1.;
    }
    // The rest of the row: centered on its height.
    row.ui_set_next_size(UiVec::ZERO).ui_align(UiAlign::LEFT).ui_text(text);
    step
}

/// Edits a number of the style.
fn edit<D: UiDrawer>(ui: &mut D, setting: &Setting) {
    let mut style = UiStyle::clone(&ui.ui_style());
    let value = *(setting.field)(&mut style);
    let step = stepper(ui, ui_format!("{}: {:.2}{}", setting.name, value * setting.shown, setting.unit));
    if step != 0. {
        ui.ui_style_mut(|style| *(setting.field)(style) = (value + step * setting.step).clamp(setting.min, setting.max));
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Palette {
    Dark,
    Light,
}

/// The hue of the accent color of [`UiPalette::DARK`] and [`UiPalette::LIGHT`]: blue.
const DEFAULT_HUE: float = 0.6;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: change the style at runtime".to_string());
    let mut palette = Palette::Dark;
    let mut hue = DEFAULT_HUE;
    let (mut clicks, mut sound, mut music) = (0, true, false);
    let (mut wifi, mut bluetooth) = (true, false);
    let mut difficulty = 1;
    let mut window_open = true;

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        let light = palette == Palette::Light;
        ui.ui_style_mut(|style| {
            style.color = if light { UiPalette::LIGHT } else { UiPalette::DARK };
            style.color.accent = hsla(hue, 1., if light { 0.35 } else { 0.5 }, 1.).to_rgba();
        });
        let background = if light { Color::rgba(0.5, 0.55, 0.6, 1.) } else { Color::rgba(0.004, 0.005, 0.008, 1.) };
        Draw.quad().rect(ui.ui_root()).color(background);

        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
        {
            // The editor: two columns of settings.
            let mut editor = columns.ui_panel(UiVec::new(UiFloat::monitor_min(0.72), UiFloat::ZERO), UiSeparatorAxis::X);
            {
                let mut left = editor.ui_container(UiVec::new(UiFloat::monitor_min(0.34), UiFloat::ZERO), UiSeparatorAxis::Y);
                left.ui_title("Colors");
                {
                    let (size, _) = row(&mut *left);
                    let mut radios = left.ui_container(size, UiSeparatorAxis::X);
                    radios.ui_radio(&mut palette, Palette::Dark, "Dark");
                    radios.ui_radio(&mut palette, Palette::Light, "Light");
                }
                hue = (hue + stepper(&mut *left, ui_format!("Accent hue: {:.0}", hue * 360.)) / 24.).rem_euclid(1.);
                left.ui_title("Text");
                for setting in &TEXT {
                    edit(&mut *left, setting);
                }
                left.ui_title("Animation");
                for setting in &ANIMATION {
                    edit(&mut *left, setting);
                }
                left.ui_separator();
                if left.ui_button("Reset").is_clicked() {
                    left.ui_set_style(UiStyle::DEFAULT);
                    (palette, hue) = (Palette::Dark, DEFAULT_HUE);
                }
            }
            let mut right = editor.ui_container(UiVec::ZERO, UiSeparatorAxis::Y);
            right.ui_title("Sizes");
            for setting in &SIZES {
                edit(&mut *right, setting);
            }
        }
        {
            // The elements, drawn with the style.
            let mut preview = columns.ui_container(UiVec::ZERO, UiSeparatorAxis::Y);
            preview.ui_title("Preview");
            preview.ui_add(UiText::caption("Every element reads the style when it is drawn."));
            if preview.ui_button(ui_format!("Clicked {clicks} times")).is_clicked() {
                clicks += 1;
            }
            preview.ui_add(UiButton::new(UiText::new("Hover me")).with_hover(UiText::new("Click me!")));
            preview.ui_checkbox(&mut sound, "Sound");
            preview.ui_checkbox(&mut music, "Music");
            // The knob slides whatever changes the switch: a click, or the code.
            preview.ui_switch(&mut wifi, "Wi-Fi");
            preview.ui_switch(&mut bluetooth, "Bluetooth");
            if preview.ui_button("Flip the switches").is_clicked() {
                (wifi, bluetooth) = (!wifi, !bluetooth);
            }
            {
                let (size, _) = row(&mut *preview);
                let mut radios = preview.ui_container(size, UiSeparatorAxis::X);
                for (value, name) in [(0, "Easy"), (1, "Normal"), (2, "Hard")] {
                    radios.ui_radio(&mut difficulty, value, name);
                }
            }
            let time = preview.ui_time();
            preview.ui_add(UiProgressBar::new(0.5 + 0.5 * time.sin()));
            preview.ui_separator();
            let min = UiVec::new(UiFloat::monitor_min(0.3), UiFloat::monitor_min(0.12));
            let max = UiVec::new(UiFloat::monitor_min(0.8), UiFloat::monitor_min(0.4));
            let mut area = preview.ui_area(&UiArea::new(min).with_max(max).resizable());
            area.ui_text("Drag the corner to resize me.");
            if area.ui_button(if window_open { "Close the window" } else { "Open the window" }).is_clicked() {
                window_open = !window_open;
            }
        }
        drop(columns);

        // Over the rest: drawn last.
        let window = UiWindow::new(UiText::title("A window")).with_align(UiAlign::BOTTOM_RIGHT);
        if let Some(mut window) = ui.ui_window(&window, &mut window_open) {
            window.ui_text("Drag my title bar to move me.");
            window.ui_checkbox(&mut sound, "Sound");
            window.ui_switch(&mut sound, "Sound, as a switch");
            window.ui_add(UiProgressBar::new(if sound { 0.8 } else { 0.1 }));
        }
    }
}

//! A runtime `&dyn UiTheme<Draw>` alongside a serializable data theme.
//!
//! The custom painter reads shared application state. UiDynTheme implements serde,
//! but returns an explicit error on BOTH save and load: code is not a data file.
//! The F7 debug tools always retain their own readable data theme.
//!
//! Run with `cargo run -p hexga_ui --example dynamic_theme`.
use hexga_engine::prelude::*;
use std::cell::Cell;
use std::rc::Rc;

struct AnimatedTheme {
    pulse: Rc<Cell<float>>,
}
impl UiTheme<Draw> for AnimatedTheme {
    fn button(&self, ui: &mut Draw, style: &UiStyle, look: &UiLook, rect: Rect2) {
        let radius = rect.size.y * (0.12 + 0.3 * self.pulse.get());
        let color = style.color.surface_for(look).lerp(style.color.accent, 0.25 + 0.5 * self.pulse.get());
        ui.rounded_rect().rect(rect).radius(radius).color(color);
    }
}
struct OutlineTheme;
impl UiTheme<Draw> for OutlineTheme {
    fn button(&self, ui: &mut Draw, style: &UiStyle, look: &UiLook, rect: Rect2) {
        UiDefaultTheme::<()>::new().with_shape(UiThemeShape::Outline).button(ui, style, look, rect);
    }
}
static OUTLINE: OutlineTheme = OutlineTheme;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("Data theme + borrowed / shared dyn painters".to_string());
    Draw.ui_set_style(UiStyle::DEFAULT.scaled(0.7));
    let pulse = Rc::new(Cell::new(0.));
    let dynamic = UiDynTheme::shared(Rc::new(AnimatedTheme { pulse: pulse.clone() }));
    let borrowed = UiDynTheme::borrowed(&OUTLINE as &dyn UiTheme<Draw>);
    let mut clicks = 0;
    let save_error = dynamic.to_ron().unwrap_err().to_string();
    let load_error = UiDynTheme::<Draw>::from_ron("()").unwrap_err().to_string();
    loop {
        AppLoop.next_frame().await;
        pulse.set((Time::since_launch().secs() * 2.).sin() * 0.5 + 0.5);
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(rgb(0.012, 0.02, 0.035));
        ui.ui_title("Data and runtime themes can coexist");
        if ui.ui_button("Default data theme").is_clicked() {
            clicks += 1;
        }
        {
            let mut custom = ui.ui_scope_dynamic_theme(Some(dynamic.clone()));
            if custom.ui_button("Shared painter: live application state").is_clicked() {
                clicks += 1;
            }
        }
        {
            let mut custom = ui.ui_scope_dynamic_theme(Some(borrowed.clone()));
            if custom.ui_button("Borrowed &'static dyn painter").is_clicked() {
                clicks += 1;
            }
        }
        ui.ui_text(ui_format!("Clicks: {clicks}. Scopes restore the previous painter."));
        ui.ui_separator();
        ui.ui_text("Serialization intentionally fails:");
        ui.ui_text(save_error.as_str());
        ui.ui_text("Deserialization intentionally fails:");
        ui.ui_text(load_error.as_str());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn runtime_painters_fail_both_serde_directions() {
        let painter = UiDynTheme::borrowed(&OUTLINE as &dyn UiTheme<Draw>);
        assert!(painter.to_ron().unwrap_err().to_string().as_str().contains("dynamic UI theme"));
        assert!(
            UiDynTheme::<Draw>::from_ron("()")
                .unwrap_err()
                .to_string()
                .as_str()
                .contains("dynamic UI theme")
        );
    }
}

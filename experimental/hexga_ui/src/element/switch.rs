use super::*;

/// An on/off switch, like on a phone: a track with a knob that slides to the other side when it changes, and a label after it
/// (a text by default). A [`UiAreaToggle`] with the look of a switch ([`UiTheme::switch`]). A click on the label changes it
/// too. Gives its new state.
///
/// The knob slides in [`UiSwitchStyle::time`] whatever changed it: a click, or the code.
///
/// ```ignore
/// sound = ui.ui_add(UiSwitch::new(sound).with_text("Sound")).value.checked;
/// // The same:
/// ui.ui_switch(&mut sound, "Sound");
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiSwitch<C = UiText> {
    pub on: bool,
    pub label: Option<C>,
}
impl UiSwitch {
    /// Without a label.
    pub const fn new(on: bool) -> Self {
        Self { on, label: None }
    }
}
impl<C> UiSwitch<C> {
    /// With `label` after the switch.
    pub fn with_label<L>(self, label: L) -> UiSwitch<L> {
        UiSwitch { on: self.on, label: Some(label) }
    }
    /// With a [`UiText`] after the switch.
    pub fn with_text<T>(self, text: T) -> UiSwitch<UiText<T>> {
        self.with_label(UiText::new(text))
    }
}
impl<D: UiDrawer, C: UiElement<D>> Drawable<D> for UiSwitch<C> {
    type Output = UiOutput<UiToggled>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let style = ui.ui_style().switch;
        let size = self.ui_size(ui);
        let toggled = UiAreaToggle::new(self.on, size).draw_in(ui);
        let (look, on) = (toggled.value.interaction.look, toggled.value.checked);
        let value = ui.ui_animate(toggled.id, if on { 1. } else { 0. }, style.time);
        draw_toggle(ui, &toggled, style.size, self.label.as_ref(), |theme, painter, style, rect| theme.switch(painter, style, &look, rect, value));
        toggled
    }
}
impl<D: UiDrawer, C: UiElement<D>> UiElement<D> for UiSwitch<C> {
    /// The track, the gap and the label side by side.
    fn ui_size(&self, ui: &mut D) -> UiVec {
        let side = ui.ui_style().switch.size;
        toggle_size(ui, side, self.label.as_ref())
    }
}

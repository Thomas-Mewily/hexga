use super::*;

/// A rectangle to click. Gives its [`UiButtonState`].
///
/// ```ignore
/// if UiButton::new().draw_in(ui).value.is_clicked() {
///     clicks += 1;
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiButton {
    pub size: UiVec,
}
impl UiButton {
    /// All the width of the container (on its axis `Y`), and as high on every screen.
    pub const SIZE: UiVec = UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.045));

    pub const fn new() -> Self {
        Self { size: Self::SIZE }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size }
    }
}
impl Default for UiButton {
    fn default() -> Self {
        Self::new()
    }
}
impl<D: UiDrawer> Drawable<D> for UiButton {
    type Output = UiOutput<UiButtonState>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let rect = ui.ui_alloc(self.size);
        let state = ui.ui_button_state(rect);
        let style = ui.ui_style();
        let color = if state.is_down() {
            style.active
        } else if state.hover {
            style.hover
        } else {
            style.idle
        };
        ui.ui_fill(&rect, color);
        UiOutput::new(state, rect)
    }
}
impl<D: UiDrawer> UiElement<D> for UiButton {
    fn ui_size_hint(&self) -> UiVec {
        self.size
    }
}

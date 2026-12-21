use super::*;

/// A square, filled when it is checked. Gives the new state: changed when clicked.
///
/// ```ignore
/// sound = UiCheckbox::new(sound).draw_in(ui).value;
/// // The same:
/// ui.ui_checkbox(&mut sound);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiCheckbox {
    pub checked: bool,
    pub size: UiVec,
}
impl UiCheckbox {
    /// A square, as big on every screen.
    pub const SIZE: UiVec = UiVec::new(UiFloat::monitor_min(0.035), UiFloat::monitor_min(0.035));

    pub const fn new(checked: bool) -> Self {
        Self { checked, size: Self::SIZE }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size, ..self }
    }
}
impl<D: UiDrawer> Drawable<D> for UiCheckbox {
    type Output = UiOutput<bool>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let rect = ui.ui_alloc(self.size);
        let state = ui.ui_button_state(rect);
        let checked = self.checked != state.is_clicked();
        let style = ui.ui_style();
        ui.ui_fill(&rect, if state.hover { style.hover } else { style.idle });
        if checked {
            ui.ui_fill(&shrink_rect(rect, rect.size * 0.2), style.accent);
        }
        UiOutput::new(checked, rect)
    }
}
impl<D: UiDrawer> UiElement<D> for UiCheckbox {
    fn ui_size_hint(&self) -> UiVec {
        self.size
    }
}

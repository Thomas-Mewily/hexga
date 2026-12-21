use super::*;

/// A circle for one `value` among others: filled when it is the `selected` one. Gives the selected value: `value` when clicked.
///
/// ```ignore
/// for value in [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard] {
///     difficulty = UiRadio::new(value, difficulty).draw_in(ui).value;
///     // The same:
///     ui.ui_radio(&mut difficulty, value);
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiRadio<T> {
    pub value: T,
    pub selected: T,
    pub size: UiVec,
}
impl<T> UiRadio<T> {
    /// As big on every screen.
    pub const SIZE: UiVec = UiCheckbox::SIZE;

    pub const fn new(value: T, selected: T) -> Self {
        Self { value, selected, size: Self::SIZE }
    }
    pub fn with_size(self, size: UiVec) -> Self {
        Self { size, ..self }
    }
}
impl<D: UiDrawer, T: PartialEq + Clone> Drawable<D> for UiRadio<T> {
    type Output = UiOutput<T>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let rect = ui.ui_alloc(self.size);
        let state = ui.ui_button_state(rect);
        let selected = if state.is_clicked() { self.value.clone() } else { self.selected.clone() };
        let style = ui.ui_style();
        // An ellipse in the world: round on the screen, the world can be stretched.
        let (center, radius) = (rect.pos + rect.size / 2., rect.size / 2.);
        ui.ui_fill(&DrawEllipse::new(center, radius), if state.hover { style.hover } else { style.idle });
        if selected == self.value {
            ui.ui_fill(&DrawEllipse::new(center, radius * 0.55), style.accent);
        }
        UiOutput::new(selected, rect)
    }
}
impl<D: UiDrawer, T: PartialEq + Clone> UiElement<D> for UiRadio<T> {
    fn ui_size_hint(&self) -> UiVec {
        self.size
    }
}

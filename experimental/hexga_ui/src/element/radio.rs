use super::*;

/// A circle for one `value` among others, marked when it is the `selected` one, and a label after it (a text by default): a
/// [`UiAreaPressable`] with the look of a radio ([`UiTheme::radio`]). Gives the selected value: `value` when clicked.
///
/// Another [`UiToggleLook`] draws it as a button (a row of them is a segmented control), a tab or a chip: see
/// [`UiDrawer::ui_radios`].
///
/// ```ignore
/// for (value, name) in [(Difficulty::Easy, "Easy"), (Difficulty::Hard, "Hard")] {
///     difficulty = ui.ui_add(UiRadio::new(value, difficulty).with_text(name)).value;
///     // The same:
///     ui.ui_radio(&mut difficulty, value, name);
/// }
/// // A segmented control:
/// ui.ui_radios(&mut difficulty, &[(Difficulty::Easy, "Easy"), (Difficulty::Hard, "Hard")], UiToggleLook::Button);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiRadio<T, C = UiText> {
    pub value: T,
    pub selected: T,
    pub label: Option<C>,
    pub look: UiToggleLook,
}
impl<T> UiRadio<T> {
    /// Without a label.
    pub const fn new(value: T, selected: T) -> Self {
        Self { value, selected, label: None, look: UiToggleLook::Mark }
    }
}
impl<T, C> UiRadio<T, C> {
    /// With `label` after the circle.
    pub fn with_label<L>(self, label: L) -> UiRadio<T, L> {
        UiRadio { value: self.value, selected: self.selected, label: Some(label), look: self.look }
    }
    /// With a [`UiText`] after the circle.
    pub fn with_text<S>(self, text: S) -> UiRadio<T, UiText<S>> {
        self.with_label(UiText::new(text))
    }
    pub fn with_look(self, look: UiToggleLook) -> Self {
        Self { look, ..self }
    }
}
impl<D: UiDrawer, T: PartialEq + Clone, C: UiElement<D>> Drawable<D> for UiRadio<T, C> {
    type Output = UiOutput<T>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let size = self.ui_size(ui);
        let area = UiAreaPressable::new(size).draw_in(ui);
        let selected = if area.value.clicked { self.value.clone() } else { self.selected.clone() };
        let (look, is_selected) = (area.value.look, selected == self.value);
        let style = ui.ui_style().toggle;
        // The mark of the new one pops in, the one of the old one shrinks away.
        let is_selected = ui.ui_animate(area.id, if is_selected { 1. } else { 0. }, style.time);
        match self.look {
            UiToggleLook::Mark => draw_toggle(ui, &area, UiVec::splat(style.size), self.label.as_ref(), |theme, painter, style, rect| theme.radio(painter, style, &look, rect, is_selected)),
            kind => draw_toggle_look(ui, &area, kind, &look, is_selected, self.label.as_ref()),
        }
        area.map(|_| selected)
    }
}
impl<D: UiDrawer, T: PartialEq + Clone, C: UiElement<D>> UiElement<D> for UiRadio<T, C> {
    /// The circle, the gap and the label side by side. Or the label in a button.
    fn ui_size(&self, ui: &mut D) -> UiVec {
        if self.look != UiToggleLook::Mark {
            return toggle_look_size(ui, self.label.as_ref());
        }
        let side = UiVec::splat(ui.ui_style().toggle.size);
        toggle_size(ui, side, self.label.as_ref())
    }
}

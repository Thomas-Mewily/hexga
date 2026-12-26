use super::*;

/// A circle for one `value` among others, marked when it is the `selected` one, and a label after it (a text by default): a
/// [`UiAreaPressable`] with the look of a radio ([`UiTheme::radio`]). Gives the selected value: `value` when clicked.
///
/// Another [`UiToggleLook`] draws it as a button, a tab or a chip. All the values at once, with any look: [`UiChoice`].
///
/// ```ignore
/// for (value, name) in [(Difficulty::Easy, "Easy"), (Difficulty::Hard, "Hard")] {
///     difficulty = ui.ui_add(UiRadio::new(value, difficulty).with_text(name)).value;
///     // The same:
///     ui.ui_radio(&mut difficulty, value, name);
/// }
/// // The same, all at once: the style (or a file) decides if they are radios, tabs, a combo box...
/// ui.ui_choice(&mut difficulty, &[(Difficulty::Easy, "Easy"), (Difficulty::Hard, "Hard")]);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiRadio<T, C = UiText> {
    pub value: T,
    pub selected: T,
    pub label: Option<C>,
    /// `None`: the one of the style ([`UiLooks::toggle`]).
    pub look: Option<UiToggleLook>,
}
impl<T> UiRadio<T> {
    /// Without a label.
    pub const fn new(value: T, selected: T) -> Self {
        Self { value, selected, label: None, look: None }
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
        Self { look: Some(look), ..self }
    }
}
impl<D: UiDrawer, T: PartialEq + Clone, C: UiElement<D>> Drawable<D> for UiRadio<T, C> {
    type Output = UiOutput<T>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let kind = radio_kind(ui.ui_look_of(self.look));
        let size = toggle_kind_size(ui, kind, self.label.as_ref());
        let area = UiAreaPressable::new(size).draw_in(ui);
        let selected = if area.value.clicked { self.value.clone() } else { self.selected.clone() };
        draw_toggle_kind(ui, &area, kind, &area.value.look, selected == self.value, true, self.label.as_ref());
        area.map(|_| selected)
    }
}
impl<D: UiDrawer, T: PartialEq + Clone, C: UiElement<D>> UiElement<D> for UiRadio<T, C> {
    /// The circle, the gap and the label side by side. Or the label in a button.
    fn ui_size(&self, ui: &mut D) -> UiVec {
        let kind = radio_kind(ui.ui_look_of(self.look));
        toggle_kind_size(ui, kind, self.label.as_ref())
    }
}

/// A switch says yes or no: it can't be one among others.
fn radio_kind(kind: UiToggleLook) -> UiToggleLook {
    if kind == UiToggleLook::Switch { UiToggleLook::Mark } else { kind }
}

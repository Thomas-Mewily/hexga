use super::*;

/// A box, marked when it is checked, and a label after it (a text by default): a [`UiAreaToggle`] with the look of a checkbox
/// ([`UiTheme::checkbox`]). A click on the label changes it too. Gives its new state.
///
/// ```ignore
/// sound = ui.ui_add(UiCheckbox::new(sound).with_text("Sound")).value.checked;
/// // The same:
/// ui.ui_checkbox(&mut sound, "Sound");
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiCheckbox<C = UiText> {
    pub checked: bool,
    pub label: Option<C>,
}
impl UiCheckbox {
    /// Without a label.
    pub const fn new(checked: bool) -> Self {
        Self { checked, label: None }
    }
}
impl<C> UiCheckbox<C> {
    /// With `label` after the box.
    pub fn with_label<L>(self, label: L) -> UiCheckbox<L> {
        UiCheckbox { checked: self.checked, label: Some(label) }
    }
    /// With a [`UiText`] after the box.
    pub fn with_text<T>(self, text: T) -> UiCheckbox<UiText<T>> {
        self.with_label(UiText::new(text))
    }
}
impl<D: UiDrawer, C: UiElement<D>> Drawable<D> for UiCheckbox<C> {
    type Output = UiOutput<UiToggled>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let size = self.ui_size(ui);
        let toggled = UiAreaToggle::new(self.checked, size).draw_in(ui);
        let (look, checked) = (toggled.value.interaction.look, toggled.value.checked);
        let style = ui.ui_style().toggle;
        // The mark pops in, whatever checked it: a click, or the code.
        let checked = ui.ui_animate(toggled.id, if checked { 1. } else { 0. }, style.time);
        draw_toggle(ui, &toggled, UiVec::splat(style.size), self.label.as_ref(), |theme, painter, style, rect| theme.checkbox(painter, style, &look, rect, checked));
        toggled
    }
}
impl<D: UiDrawer, C: UiElement<D>> UiElement<D> for UiCheckbox<C> {
    /// The box, the gap and the label side by side.
    fn ui_size(&self, ui: &mut D) -> UiVec {
        let side = UiVec::splat(ui.ui_style().toggle.size);
        toggle_size(ui, side, self.label.as_ref())
    }
}

/// The size of a box of `side` and its label after it, in the world.
pub(crate) fn toggle_size<D: UiDrawer, C: UiElement<D>>(ui: &mut D, side: UiVec, label: Option<&C>) -> UiVec {
    let style = ui.ui_style();
    let side = ui.ui_world(&side);
    let size = match label {
        Some(label) => {
            let label = label.ui_size(ui);
            let label = ui.ui_world(&label);
            let gap = ui.ui_world(&UiVec::splat(style.toggle.gap)).x;
            vec2(side.x + gap + label.x, side.y.max(label.y))
        }
        None => side,
    };
    UiFloat::value_vec(size)
}

/// Draws the box of a toggle (of `side`) at the left of its space (with `paint`), and its label after it.
pub(crate) fn draw_toggle<D: UiDrawer, C: Drawable<D>, O>(
    ui: &mut D,
    output: &UiOutput<O>,
    side: UiVec,
    label: Option<&C>,
    paint: impl FnOnce(&dyn UiTheme, &mut dyn UiPainter, &UiStyle, Rect2),
) {
    let rect = output.rect;
    let clip = current_clip(ui, rect);
    let style = ui.ui_style();
    let side = ui.ui_world(&side);
    let side = side.min(rect.size);
    let box_rect = Rect2::new(vec2(rect.pos.x, rect.pos.y + (rect.size.y - side.y) / 2.), side);
    if clip.size.x > 0 && clip.size.y > 0 {
        let mut scope = ui.ui_clip(clip);
        scope.ui_paint(|theme, painter, style| paint(theme, painter, style, box_rect));
    }
    if let Some(label) = label {
        let gap = ui.ui_world(&UiVec::splat(style.toggle.gap)).x;
        let left = side.x + gap;
        let label_rect = Rect2::new(vec2(rect.pos.x + left, rect.pos.y), vec2((rect.size.x - left).max(0.), rect.size.y));
        draw_content(ui, output.id, label_rect, clip, UiAlign::LEFT, label);
    }
}

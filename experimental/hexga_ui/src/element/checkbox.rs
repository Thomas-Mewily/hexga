use super::*;

/// A box, marked when it is checked, and a label after it (a text by default): a [`UiAreaToggle`] with the look of a checkbox
/// ([`UiTheme::checkbox`]). A click on the label changes it too. Gives its new state.
///
/// Another [`UiToggleLook`] draws it as a switch, a toggle button, a tab, a chip or an icon.
///
/// ```ignore
/// sound = ui.ui_add(UiCheckbox::new(sound).with_text("Sound")).value.checked;
/// // The same:
/// ui.ui_checkbox(&mut sound, "Sound");
/// // A toggle button:
/// bold = ui.ui_add(UiCheckbox::new(bold).with_text("B").with_look(UiToggleLook::Button)).value.checked;
/// // Only an icon:
/// pinned = ui.ui_add(UiCheckbox::new(pinned).with_label(UiIcon::PIN.with_on(pinned)).with_look(UiToggleLook::Icon)).value.checked;
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiCheckbox<C = UiText> {
    pub checked: bool,
    pub label: Option<C>,
    /// `None`: the one of the style ([`UiLooks::toggle`]).
    pub look: Option<UiToggleLook>,
}
impl UiCheckbox {
    /// Without a label.
    pub const fn new(checked: bool) -> Self {
        Self { checked, label: None, look: None }
    }
}
impl<C> UiCheckbox<C> {
    /// With `label` after the box.
    pub fn with_label<L>(self, label: L) -> UiCheckbox<L> {
        UiCheckbox { checked: self.checked, label: Some(label), look: self.look }
    }
    /// With a [`UiText`] after the box.
    pub fn with_text<T>(self, text: T) -> UiCheckbox<UiText<T>> {
        self.with_label(UiText::new(text))
    }
    pub fn with_look(self, look: UiToggleLook) -> Self {
        Self { look: Some(look), ..self }
    }
}
impl<D: UiDrawer, C: UiElement<D>> Drawable<D> for UiCheckbox<C> {
    type Output = UiOutput<UiToggled>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let kind = ui.ui_look_of(self.look);
        let size = toggle_kind_size(ui, kind, self.label.as_ref());
        let toggled = UiAreaToggle::new(self.checked, size).draw_in(ui);
        draw_toggle_kind(ui, &toggled, kind, &toggled.value.interaction.look, toggled.value.checked, false, self.label.as_ref());
        toggled
    }
}
impl<D: UiDrawer, C: UiElement<D>> UiElement<D> for UiCheckbox<C> {
    /// The box, the gap and the label side by side. Or the label in a button.
    fn ui_size(&self, ui: &mut D) -> UiVec {
        let kind = ui.ui_look_of(self.look);
        toggle_kind_size(ui, kind, self.label.as_ref())
    }
}

/// The size of a toggle with this look: its mark, the gap and the label side by side. Or the label in a button.
pub(crate) fn toggle_kind_size<D: UiDrawer, C: UiElement<D>>(ui: &mut D, kind: UiToggleLook, label: Option<&C>) -> UiVec {
    let style = ui.ui_style();
    match kind {
        UiToggleLook::Mark => toggle_size(ui, UiVec::splat(style.toggle.size), label),
        UiToggleLook::Switch => toggle_size(ui, style.switch.size, label),
        _ => toggle_look_size(ui, label),
    }
}

/// Draws a toggle with this look, in the space of `output`. `radio`: one among others, a mark is then a circle.
pub(crate) fn draw_toggle_kind<D: UiDrawer, C: Drawable<D>, O>(ui: &mut D, output: &UiOutput<O>, kind: UiToggleLook, look: &UiLook, checked: bool, radio: bool, label: Option<&C>) {
    let style = ui.ui_style();
    let time = if kind == UiToggleLook::Switch { style.switch.time } else { style.toggle.time };
    // The mark pops in, whatever checked it: a click, or the code.
    let checked = ui.ui_animate(output.id, if checked { 1. } else { 0. }, time);
    match kind {
        UiToggleLook::Mark => draw_toggle(ui, output, UiVec::splat(style.toggle.size), label, |theme, ui, style, rect| {
            if radio { theme.radio(ui, style, look, rect, checked) } else { theme.checkbox(ui, style, look, rect, checked) }
        }),
        UiToggleLook::Switch => draw_toggle(ui, output, style.switch.size, label, |theme, ui, style, rect| theme.switch(ui, style, look, rect, checked)),
        kind => draw_toggle_look(ui, output, kind, look, checked, label),
    }
}

/// The size of a toggle that is only its label: its label with the padding of a button.
pub(crate) fn toggle_look_size<D: UiDrawer, C: UiElement<D>>(ui: &mut D, label: Option<&C>) -> UiVec {
    let style = ui.ui_style();
    let content = label.map_or(UiVec::ZERO, |label| label.ui_size(ui));
    padded_size(ui, content, style.button.padding, UiVec::new(UiFloat::value(0.0001), style.button.size.y))
}

/// Draws a toggle that is only its label ([`UiToggleLook::Button`] and the next ones): its look, and its label centered in it.
pub(crate) fn draw_toggle_look<D: UiDrawer, C: Drawable<D>, O>(ui: &mut D, output: &UiOutput<O>, kind: UiToggleLook, look: &UiLook, checked: float, label: Option<&C>) {
    let rect = output.rect;
    // A button, a tab or a chip: something to click.
    if look.hot || look.active {
        ui.ui_set_cursor(UiCursor::Pointer);
    }
    let clip = current_clip(ui, rect);
    if clip.size.x > 0 && clip.size.y > 0 {
        let y_up = ui.ui_current().y_up;
        let mut scope = ui.ui_clip(clip);
        scope.ui_paint(|theme, ui, style| match kind {
            UiToggleLook::Button | UiToggleLook::Mark | UiToggleLook::Switch => theme.toggle_button(ui, style, look, rect, checked),
            UiToggleLook::Tab => {
                let thickness = ui.ui_world(&style.line) * 2.;
                let underline = Rect2::new(vec2(rect.pos.x, if y_up { rect.pos.y } else { rect.pos.y + rect.size.y - thickness }), vec2(rect.size.x, thickness));
                theme.tab(ui, style, look, rect, underline, checked);
            }
            UiToggleLook::Chip => theme.chip(ui, style, look, rect, checked),
            // Checked: like under the cursor, but dimmer.
            UiToggleLook::Icon => theme.list_item(ui, style, &UiLook { hover: look.hover.max(checked * 0.6), ..*look }, rect, false),
        });
    }
    if let Some(label) = label {
        let padding = ui.ui_style().button.padding;
        let padding = ui.ui_world(&padding);
        // An icon fills its space, even a small one.
        let padding = if kind == UiToggleLook::Icon { padding.min(rect.size * 0.15) } else { padding };
        draw_content(ui, output.id, rect.crop_margin_intersect(padding), clip, UiAlign::CENTER, label);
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
    paint: impl FnOnce(&dyn UiTheme<D>, &mut D, &UiStyle, Rect2),
) {
    let rect = output.rect;
    let clip = current_clip(ui, rect);
    let style = ui.ui_style();
    let side = ui.ui_world(&side);
    let side = side.min(rect.size);
    let box_rect = Rect2::new(vec2(rect.pos.x, rect.pos.y + (rect.size.y - side.y) / 2.), side);
    if clip.size.x > 0 && clip.size.y > 0 {
        let mut scope = ui.ui_clip(clip);
        scope.ui_paint(|theme, ui, style| paint(theme, ui, style, box_rect));
    }
    if let Some(label) = label {
        let gap = ui.ui_world(&UiVec::splat(style.toggle.gap)).x;
        let left = side.x + gap;
        let label_rect = Rect2::new(vec2(rect.pos.x + left, rect.pos.y), vec2((rect.size.x - left).max(0.), rect.size.y));
        draw_content(ui, output.id, label_rect, clip, UiAlign::LEFT, label);
    }
}

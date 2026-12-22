use super::*;

/// A text, on one line or more (`\n`). Its size comes from its [`UiTextKind`] and the [`UiStyle`], its color from the
/// [`UiTheme`].
///
/// Aligned on the left of its space, or as [`UiDrawer::ui_align`] says (a button centers it).
///
/// ```ignore
/// ui.ui_add(UiText::title("Settings"));
/// // Formatted in the string of the frame, without allocating a `String`.
/// ui.ui_text(ui_format!("{score} points"));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiText<T = String> {
    pub text: T,
    pub kind: UiTextKind,
}
impl<T> UiText<T> {
    /// A [`UiTextKind::Body`].
    pub const fn new(text: T) -> Self {
        Self { text, kind: UiTextKind::Body }
    }
    /// A [`UiTextKind::Title`].
    pub const fn title(text: T) -> Self {
        Self { text, kind: UiTextKind::Title }
    }
    /// A [`UiTextKind::Caption`].
    pub const fn caption(text: T) -> Self {
        Self { text, kind: UiTextKind::Caption }
    }
    pub fn with_kind(self, kind: UiTextKind) -> Self {
        Self { kind, ..self }
    }
}
impl<T> From<T> for UiText<T> {
    fn from(text: T) -> Self {
        Self::new(text)
    }
}
impl<D: UiDrawer, T: UiFormat> Drawable<D> for UiText<T> {
    type Output = UiOutput;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let text = ui.with_ui(|ui| ui.text.write(&self.text));
        ui.with_ui_str(text, |ui, text| {
            let size = ui.ui_text_size(text, self.kind);
            // Measured: an empty text takes no space (only its margin).
            let alloc = ui.ui_alloc_exact(UiFloat::value_vec(size), Vector2::splat(true));
            let look = ui.ui_look(&alloc);
            if alloc.is_visible() {
                let rect = alloc.align.unwrap_or(UiAlign::LEFT).place(alloc.rect, size);
                let y_up = ui.ui_current().y_up;
                // The top left corner of its first line.
                let pos = vec2(rect.pos.x, if y_up { rect.pos.y + rect.size.y } else { rect.pos.y });
                let line = ui.ui_style().text.size(self.kind);
                let line = ui.ui_world(&line);
                let mut clip = ui.ui_clip(alloc.clip);
                clip.ui_paint(|theme, painter, style| theme.text(painter, style, &look, self.kind, text, pos, line));
            }
            UiOutput::new((), alloc.id, alloc.rect)
        })
    }
}
impl<D: UiDrawer, T: UiFormat> UiElement<D> for UiText<T> {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        let text = ui.with_ui(|ui| ui.text.write(&self.text));
        UiFloat::value_vec(ui.with_ui_str(text, |ui, text| ui.ui_text_size(text, self.kind)))
    }
}

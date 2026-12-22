use super::*;

/// Something to click: a [`UiAreaPressable`] with the look of a button ([`UiTheme::button`]), and a content drawn in it (a text by
/// default, or an image, or anything else). Gives what it did with the input.
///
/// Its content can change while it is hot: [`Self::with_hover`].
///
/// ```ignore
/// if ui.ui_add(UiButton::new(UiText::new("Play"))).is_clicked() {
///     play();
/// }
/// // The same:
/// ui.ui_button("Play");
/// // An image, bigger when hot.
/// ui.ui_add(UiButton::new(UiImage::new(&icon, small)).with_hover(UiImage::new(&icon, big)));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiButton<C = UiText> {
    pub content: C,
    /// Instead of [`Self::content`] while it is hot.
    pub hover: Option<C>,
}
impl<C> UiButton<C> {
    pub const fn new(content: C) -> Self {
        Self { content, hover: None }
    }
    /// Shows `hover` instead of its content while it is hot (under the cursor), or held down.
    pub fn with_hover(self, hover: C) -> Self {
        Self { hover: Some(hover), ..self }
    }
}
impl<D: UiDrawer, C: UiElement<D>> Drawable<D> for UiButton<C> {
    type Output = UiOutput<UiInteraction>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let size = self.ui_size(ui);
        let area = UiAreaPressable::new(size).draw_in(ui);
        let (interaction, rect) = (area.value, area.rect);
        let clip = current_clip(ui, rect);
        if clip.size.x > 0 && clip.size.y > 0 {
            let mut scope = ui.ui_clip(clip);
            scope.ui_paint(|theme, painter, style| theme.button(painter, style, &interaction.look, rect));
        }
        let style = ui.ui_style();
        let padding = ui.ui_world(&style.button.padding);
        let content = match &self.hover {
            Some(hover) if interaction.is_hot() || interaction.is_down() => hover,
            _ => &self.content,
        };
        draw_content(ui, area.id, rect.crop_margin_intersect(padding), clip, style.button.align, content);
        area
    }
}
impl<D: UiDrawer, C: UiElement<D>> UiElement<D> for UiButton<C> {
    /// Its content (the biggest one, with [`Self::hover`]) with the padding of the style, at least [`UiButtonStyle::size`].
    fn ui_size(&self, ui: &mut D) -> UiVec {
        let mut content = self.content.ui_size(ui);
        if let Some(hover) = &self.hover {
            let hover = hover.ui_size(ui);
            content = max_size(ui, content, hover);
        }
        let style = ui.ui_style();
        padded_size(ui, content, style.button.padding, style.button.size)
    }
}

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
        ui.ui_cursor_over(&interaction, UiCursor::Pointer);
        let clip = current_clip(ui, rect);
        if clip.size.x > 0 && clip.size.y > 0 {
            let mut scope = ui.ui_clip(clip);
            scope.ui_paint(|theme, ui, style| theme.button(ui, style, &interaction.look, rect));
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

/// The close button of a window or of a panel ([`UiTheme::close_button`]), in all the space left. `true` when it is clicked.
pub(crate) fn close_button<D: UiDrawer>(ui: &mut D) -> bool {
    let area = UiAreaPressable::new(UiVec::ZERO).draw_in(ui);
    ui.ui_cursor_over(&area.value, UiCursor::Pointer);
    let clip = current_clip(ui, area.rect);
    if clip.size.x > 0 && clip.size.y > 0 {
        let mut scope = ui.ui_clip(clip);
        scope.ui_paint(|theme, ui, style| theme.close_button(ui, style, &area.value.look, area.rect));
    }
    area.value.is_clicked()
}

/// A button of the title bar of a window ([`UiTheme::window_button`]), in all the space left. `true` when it is clicked.
pub(crate) fn window_button<D: UiDrawer>(ui: &mut D, button: UiWindowButton) -> bool {
    let area = UiAreaPressable::new(UiVec::ZERO).draw_in(ui);
    ui.ui_cursor_over(&area.value, UiCursor::Pointer);
    let clip = current_clip(ui, area.rect);
    if clip.size.x > 0 && clip.size.y > 0 {
        let y_up = ui.ui_current().y_up;
        let mut scope = ui.ui_clip(clip);
        scope.ui_paint(|theme, ui, style| theme.window_button(ui, style, &area.value.look, button, area.rect, y_up));
    }
    area.value.is_clicked()
}

/// Paints a reset arrow (a circle that goes back to where it starts, `↺`) in `rect`: the one of a value back to its default.
pub(crate) fn paint_reset_arrow<D: UiDrawer>(ui: &mut D, rect: Rect2, y_up: bool, color: Color) {
    let side = rect.size.x.min(rect.size.y);
    let (center, radius) = (rect.center(), side * 0.26);
    let thickness = side * 0.09;
    // Counterclockwise on the screen: `y` going down unless `y_up`.
    let turn = if y_up { 1. } else { -1. };
    let at = |angle: float| center + vec2(angle.cos(), angle.sin() * turn) * radius;
    let (start, sweep) = (-0.35 as float, 4.9 as float);
    let mut points = [Vec2::ZERO; 25];
    for (i, point) in points.iter_mut().enumerate() {
        *point = at(start + sweep * i as float / 24.);
    }
    ui.stroke_path(&points, false, thickness, 0., color);
    // The head at the end of the circle, toward where it goes.
    let end = start + sweep;
    let (tip, tangent) = (at(end), vec2(-end.sin(), end.cos() * turn));
    let normal = vec2(tangent.y, -tangent.x);
    let head = thickness * 2.;
    ui.fill_polygon(&[tip + tangent * head, tip + normal * head, tip - normal * head], color);
}

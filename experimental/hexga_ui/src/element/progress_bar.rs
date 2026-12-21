use super::*;

/// A bar filled from the left up to `value`, between `0` and `1` ([`UiTheme::progress_bar`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiProgressBar {
    /// Between `0` (empty) and `1` (full).
    pub value: float,
    /// `None`: the one of [`UiProgressBarStyle`]. A side of `0` takes all the remaining space of the container on this side.
    pub size: Option<UiVec>,
}
impl UiProgressBar {
    /// Filled up to `value`, between `0` and `1`.
    pub const fn new(value: float) -> Self {
        Self { value, size: None }
    }
    /// Filled up to where `value` is, from `min` to `max`.
    pub fn from_range(value: float, min: float, max: float) -> Self {
        Self::new(if max == min { 1. } else { (value - min) / (max - min) })
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }
}
impl<D: UiDrawer> Drawable<D> for UiProgressBar {
    type Output = UiOutput;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let size = self.ui_size(ui);
        let alloc = ui.ui_alloc(size);
        let look = ui.ui_look(&alloc);
        if alloc.is_visible() {
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|theme, painter, style| theme.progress_bar(painter, style, &look, alloc.rect, self.value));
        }
        UiOutput::new((), alloc.id, alloc.rect)
    }
}
impl<D: UiDrawer> UiElement<D> for UiProgressBar {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        self.size.unwrap_or_else(|| ui.ui_style().progress_bar.size)
    }
}

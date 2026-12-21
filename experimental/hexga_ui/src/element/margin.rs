use super::*;

/// An element with more margin around it: `margin.x` more on the left and on the right, `margin.y` more on the top and on the
/// bottom, added to its made margin ([`UiStyle::margin`]). See [`UiElementExt::with_margin`].
///
/// ```ignore
/// ui.ui_add(UiButton::new(UiText::new("Back")).with_margin(UiFloat::pixel(8.)));
/// // The same:
/// ui.ui_margin(UiFloat::pixel(8.)).ui_button("Back");
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiMargin<T> {
    pub margin: UiVec,
    pub inner: T,
}
impl<T> UiMargin<T> {
    pub const fn new(margin: UiVec, inner: T) -> Self {
        Self { margin, inner }
    }
}
impl<D: UiDrawer, T: Drawable<D>> Drawable<D> for UiMargin<T> {
    type Output = T::Output;
    fn draw_in(&self, ui: &mut D) -> T::Output {
        ui.ui_margin_xy(self.margin);
        self.inner.draw_in(ui)
    }
}
impl<D: UiDrawer, T: UiElement<D>> UiElement<D> for UiMargin<T> {
    /// The size of the element: the margins are around it.
    fn ui_size(&self, ui: &mut D) -> UiVec {
        self.inner.ui_size(ui)
    }
}

use super::*;

/// An element with an empty space around it: `margin.x` on the left and on the right, `margin.y` on the top and on the bottom.
///
/// ```ignore
/// UiButton::new().with_margin(UiFloat::pixel(8.)).draw_in(ui);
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
impl<D: UiDrawer, T: UiElement<D>> Drawable<D> for UiMargin<T> {
    type Output = T::Output;
    fn draw_in(&self, ui: &mut D) -> T::Output {
        let rect = ui.ui_alloc(self.ui_size_hint());
        let margin = ui.ui_world(&self.margin);
        ui.ui_set_next_world(Some(shrink_rect(rect, margin)));
        let output = self.inner.draw_in(ui);
        ui.ui_set_next_world(None);
        output
    }
}
impl<D: UiDrawer, T: UiElement<D>> UiElement<D> for UiMargin<T> {
    /// The size of the element and its margins. A side of `0` still takes all the remaining space.
    fn ui_size_hint(&self) -> UiVec {
        let size = self.inner.ui_size_hint();
        let side = |size: UiFloat, margin: UiFloat| if size == UiFloat::ZERO { size } else { size + margin * 2. };
        UiVec::new(side(size.x, self.margin.x), side(size.y, self.margin.y))
    }
}

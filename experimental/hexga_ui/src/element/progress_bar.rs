use super::*;

/// A rectangle filled from the left up to `value`, between `0` and `1`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiProgressBar {
    /// Between `0` (empty) and `1` (full).
    pub value: float,
    pub size: UiVec,
}
impl UiProgressBar {
    /// All the width of the container (on its axis `Y`), and as high on every screen.
    pub const SIZE: UiVec = UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.02));

    /// Filled up to `value`, between `0` and `1`.
    pub const fn new(value: float) -> Self {
        Self { value, size: Self::SIZE }
    }
    /// Filled up to where `value` is, from `min` to `max`.
    pub fn from_range(value: float, min: float, max: float) -> Self {
        Self::new(if max == min { 1. } else { (value - min) / (max - min) })
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size, ..self }
    }
}
impl<D: UiDrawer> Drawable<D> for UiProgressBar {
    type Output = UiOutput;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let rect = ui.ui_alloc(self.size);
        let style = ui.ui_style();
        ui.ui_fill(&rect, style.idle);
        let filled = Rect2::new(rect.pos, vec2(rect.size.x * self.value.clamp(0., 1.), rect.size.y));
        ui.ui_fill(&filled, style.accent);
        UiOutput::new((), rect)
    }
}
impl<D: UiDrawer> UiElement<D> for UiProgressBar {
    fn ui_size_hint(&self) -> UiVec {
        self.size
    }
}

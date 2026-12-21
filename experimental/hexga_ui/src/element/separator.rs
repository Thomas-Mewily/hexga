use super::*;

/// A line across the container: thin along its axis, and as long as its other side.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiSeparator {
    /// `None`: the line of the [`UiStyle`].
    pub thickness: Option<UiFloat>,
}
impl UiSeparator {
    /// With the line of the [`UiStyle`].
    pub const fn new() -> Self {
        Self { thickness: None }
    }
    pub const fn with_thickness(self, thickness: UiFloat) -> Self {
        Self { thickness: Some(thickness) }
    }
}
impl<D: UiDrawer> Drawable<D> for UiSeparator {
    type Output = UiOutput;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let style = ui.ui_style();
        let thickness = ui.ui_world(&self.thickness.unwrap_or(style.line));
        let size = match ui.ui_axis() {
            UiAxis::X => vec2(thickness, 0.),
            UiAxis::Y => vec2(0., thickness),
        };
        let rect = ui.ui_alloc_world(size);
        ui.ui_fill(&rect, style.idle);
        UiOutput::new((), rect)
    }
}
impl<D: UiDrawer> UiElement<D> for UiSeparator {
    /// Its thickness on both sides: it takes all the other side of its container when drawn.
    fn ui_size_hint(&self) -> UiVec {
        UiVec::splat(self.thickness.unwrap_or(UiStyle::DEFAULT.line))
    }
}

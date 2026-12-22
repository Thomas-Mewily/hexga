use super::*;

/// A line across the container: thin along its axis, and as long as its other side ([`UiTheme::separator`]).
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
        let size = self.ui_size(ui);
        // A thickness of `0` takes no space along the axis (only the margin), instead of all of it.
        let exact = ui.ui_axis().vector(true, false);
        let alloc = ui.ui_alloc_exact(size, exact);
        if alloc.is_visible() {
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|theme, painter, style| theme.separator(painter, style, alloc.rect));
        }
        UiOutput::new((), alloc.id, alloc.rect)
    }
}
impl<D: UiDrawer> UiElement<D> for UiSeparator {
    /// Its thickness along the axis of the container, and all its other side.
    fn ui_size(&self, ui: &mut D) -> UiVec {
        let thickness = self.thickness.unwrap_or_else(|| ui.ui_style().line);
        ui.ui_axis().vector(thickness, UiFloat::ZERO)
    }
}

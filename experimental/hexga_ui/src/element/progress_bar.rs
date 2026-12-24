use super::*;

/// The shape of a [`UiProgressBar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum UiProgressShape {
    /// Filled from the left ([`UiTheme::progress_bar`]).
    #[default]
    Bar,
    /// A ring filled clockwise from the top ([`UiTheme::progress_ring`]): a loading, a timer.
    Ring,
    /// A disc filled clockwise from the top: a cooldown over an icon (with [`UiProgressBar::with_shade`]).
    Pie,
}

/// A progress, between `0` and `1`: a bar filled from the left, a ring or a disc ([`UiProgressShape`]). Without a known end
/// ([`Self::indeterminate`]): a part that turns (a spinner), or that goes back and forth.
///
/// A cooldown is a [`UiProgressShape::Pie`] drawn as a shade ([`Self::with_shade`]) over an icon, in a [`UiFlow::Stack`].
///
/// ```ignore
/// ui.ui_progress_bar(0.7);
/// ui.ui_add(UiProgressBar::indeterminate().with_shape(UiProgressShape::Ring)); // A spinner.
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiProgressBar {
    /// Between `0` (empty) and `1` (full). `None`: unknown, it moves with the time.
    pub value: Option<float>,
    pub shape: UiProgressShape,
    /// The part left is shaded over what is behind, instead of the track and the filled part: a cooldown.
    pub shade: bool,
    /// `None`: the one of [`UiProgressBarStyle`] (a square as high as a line for a ring or a disc). A side of `0` takes all the
    /// remaining space of the container on this side.
    pub size: Option<UiVec>,
}
impl UiProgressBar {
    /// Filled up to `value`, between `0` and `1`.
    pub const fn new(value: float) -> Self {
        Self { value: Some(value), shape: UiProgressShape::Bar, shade: false, size: None }
    }
    /// Without a known end: it moves with the time (a spinner with [`UiProgressShape::Ring`]).
    pub const fn indeterminate() -> Self {
        Self { value: None, ..Self::new(0.) }
    }
    /// Filled up to where `value` is, from `min` to `max`.
    pub fn from_range(value: float, min: float, max: float) -> Self {
        Self::new(if max == min { 1. } else { (value - min) / (max - min) })
    }
    pub const fn with_shape(self, shape: UiProgressShape) -> Self {
        Self { shape, ..self }
    }
    /// The part left shades what is behind: a cooldown. Without a size, it takes all the room: the whole icon of a stack.
    pub const fn with_shade(self, shade: bool) -> Self {
        Self { shade, ..self }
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
        let time = ui.ui_time();
        let y_up = ui.ui_current().y_up;
        if alloc.is_visible() {
            let rect = alloc.rect;
            let tau = std::f32::consts::TAU as float;
            // Clockwise from the top: the angles of the world go counterclockwise when `y` goes up.
            let (top, turn) = if y_up { (tau / 4., -1.) } else { (-tau / 4., 1.) };
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|theme, ui, style| match (self.shape, self.value) {
                (UiProgressShape::Bar, Some(value)) => theme.progress_bar(ui, style, &look, rect, value.clamp(0., 1.)),
                (UiProgressShape::Bar, None) => {
                    // A part going back and forth.
                    theme.progress_bar(ui, style, &look, rect, 0.);
                    let width = rect.size.x * 0.3;
                    let at = ((time * 0.8).sin() * 0.5 + 0.5) * (rect.size.x - width);
                    DrawWith::new(style.color.accent.faded(look.fade(style.fade_in)), Rect2::new(vec2(rect.pos.x + at, rect.pos.y), vec2(width, rect.size.y))).draw_in(ui);
                }
                (shape, value) => {
                    let radius = Vec2::splat(rect.size.x.min(rect.size.y) / 2.);
                    let inner = if shape == UiProgressShape::Ring { 0.7 } else { 0. };
                    let (start, end) = match value {
                        Some(value) => (top, top + turn * tau * value.clamp(0., 1.)),
                        None => {
                            let start = top + turn * time * tau * 0.8;
                            (start, start + turn * tau * (0.25 + 0.15 * (time * 2.).sin()))
                        }
                    };
                    if self.shade {
                        // The part left, shaded: a disc around the whole rect, cut by it (the corners of an icon too).
                        let cover = Vec2::splat(rect.size.length() / 2.);
                        DrawWith::new(style.color.background.faded(0.65), DrawArc::new(rect.center(), cover, end, top + turn * tau).with_inner(inner)).draw_in(ui);
                    } else {
                        theme.progress_ring(ui, style, &look, rect.center(), radius, inner, start, end);
                    }
                }
            });
        }
        UiOutput::new((), alloc.id, alloc.rect)
    }
}
impl<D: UiDrawer> UiElement<D> for UiProgressBar {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        if let Some(size) = self.size {
            return size;
        }
        match self.shape {
            UiProgressShape::Bar => ui.ui_style().progress_bar.size,
            // A shade covers what is behind it: all the room (of a stack).
            _ if self.shade => UiVec::ZERO,
            _ => UiVec::splat(ui.ui_style().button.size.y),
        }
    }
}

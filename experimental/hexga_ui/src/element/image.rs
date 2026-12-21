use super::*;

/// Something drawn in a rectangle ([`DrawableInRect`]): a texture, a part of one, an animation...
///
/// With an aspect ratio, it keeps it: it is as big as its [`FocusScaling`] says in its space, placed as [`UiDrawer::ui_align`]
/// says (centered by default). It fades in like the other elements.
///
/// ```ignore
/// ui.ui_add(UiImage::new(&texture, UiVec::splat(UiFloat::monitor_min(0.1))).with_aspect(texture.size().to_float()));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiImage<T> {
    pub image: T,
    /// A side of `0` takes all the remaining space of the container on this side.
    pub size: UiVec,
    /// Its aspect ratio (any size of it): `None` stretches it on all its space.
    pub aspect: Option<Vec2>,
    /// How big it is in its space, when it keeps its aspect ratio.
    pub scaling: FocusScaling,
}
impl<T> UiImage<T> {
    /// Stretched on a space of `size`.
    pub const fn new(image: T, size: UiVec) -> Self {
        Self { image, size, aspect: None, scaling: FocusScaling::UNIFORM }
    }
    /// Keeps the aspect ratio of `size` (ex: the size of the texture).
    pub fn with_aspect(self, size: Vec2) -> Self {
        Self { aspect: Some(size), ..self }
    }
    pub fn with_scaling(self, scaling: FocusScaling) -> Self {
        Self { scaling, ..self }
    }
}
impl<D: UiDrawer, T: DrawableInRect<D>> Drawable<D> for UiImage<T> {
    type Output = UiOutput;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let alloc = ui.ui_alloc(self.size);
        let look = ui.ui_look(&alloc);
        if alloc.is_visible() {
            let align = alloc.align.unwrap_or(UiAlign::CENTER);
            let rect = match self.aspect {
                Some(aspect) => align.fit(alloc.rect, aspect, self.scaling),
                None => alloc.rect,
            };
            let fade = look.fade(ui.ui_style().fade_in);
            let mut clip = ui.ui_clip(alloc.clip);
            clip.push_color(Color::rgba(1., 1., 1., fade));
            self.image.draw_in_rect_in(rect, &mut *clip);
            clip.pop_color();
        }
        UiOutput::new((), alloc.id, alloc.rect)
    }
}
impl<D: UiDrawer, T: DrawableInRect<D>> UiElement<D> for UiImage<T> {
    fn ui_size(&self, _: &mut D) -> UiVec {
        self.size
    }
}

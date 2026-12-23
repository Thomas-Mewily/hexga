//! The animations (with the `hexga_animation` feature).
use super::*;
use hexga_animation::prelude::*;

/// Draws the current value (see [`IAnimation::value`]).
impl<D, M, P> Drawable<D> for Animation<M, P>
where
    P: IAnimationPlayer<M>,
    P::Value: Drawable<D>,
{
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        if let Some(frame) = self.value() {
            frame.draw_in(drawer);
        }
    }
}

/// The current frame. A magenta rectangle when there is none (an empty animation, an unknown name in a pack).
impl<D: Drawer, M, P> DrawableInRect<D> for Animation<M, P>
where
    P: IAnimationPlayer<M>,
    P::Value: DrawableInRect<D>,
{
    fn draw_in_rect_in(&self, rect: Rect2, drawer: &mut D) {
        match self.value() {
            Some(frame) => frame.draw_in_rect_in(rect, drawer),
            None => DrawWith::new(Color::MAGENTA, rect).draw_in(drawer),
        }
    }
    /// The part of the current frame: a texture is not cut.
    fn draw_part_in_rect_in(&self, part: Rect2, rect: Rect2, drawer: &mut D) {
        match self.value() {
            Some(frame) => frame.draw_part_in_rect_in(part, rect, drawer),
            None => DrawWith::new(Color::MAGENTA, rect).draw_in(drawer),
        }
    }
}

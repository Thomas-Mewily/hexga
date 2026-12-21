//! Drawing with the immediate renderer [`Draw`]: the `draw()` method of every [`Drawable`], and the update-then-draw.

use super::*;

/// Draws with [`Draw`]. Implemented for every [`Drawable`].
pub trait DrawableExt: Drawable<Draw> {
    /// Draws with [`Draw`]. Gives what the drawable gives: `()` for most of them, a `UiOutput` for the ui.
    fn draw(&self) -> Self::Output {
        Draw.draw(self)
    }
}
impl<T: Drawable<Draw> + ?Sized> DrawableExt for T {}

/// Draws with [`Draw`], on a rectangle. Implemented for every [`DrawableInRect`].
pub trait DrawableInRectExt: DrawableInRect<Draw> {
    fn draw_in_rect(&self, rect: Rect2) {
        self.draw_in_rect_in(rect, &mut Draw);
    }
}
impl<T: DrawableInRect<Draw> + ?Sized> DrawableInRectExt for T {}

/// Updates (see [`Update`]) then draws (see [`DrawableExt`]).
pub trait UpdateAndDraw<P = Duration>: Update<P> + DrawableExt {
    fn update_and_draw(&mut self, dt: P) -> <Self as Drawable<Draw>>::Output {
        self.update_and_draw_in(dt, &mut Draw)
    }

    fn update_and_draw_in<D>(&mut self, dt: P, drawer: &mut D) -> <Self as Drawable<D>>::Output
    where
        Self: Drawable<D>,
    {
        Update::<P>::update(self, dt);
        Drawable::<D>::draw_in(self, drawer)
    }
}
impl<S, P> UpdateAndDraw<P> for S where S: Update<P> + DrawableExt + ?Sized {}

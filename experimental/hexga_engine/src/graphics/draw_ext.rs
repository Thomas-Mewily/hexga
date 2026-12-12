//! Drawing with the immediate renderer [`Draw`]: the `draw()` method of every [`Drawable`], and the update-then-draw.

use super::*;
pub use hexga_engine_core::graphics::draw::*;

/// Draws with [`Draw`]. Implemented for every [`Drawable`].
pub trait DrawableExt: Drawable {
    /// Draws with [`Draw`].
    fn draw(&self) {
        Draw.draw(self)
    }
}
impl<T: Drawable + ?Sized> DrawableExt for T {}

/// Updates (see [`Updatable`]) then draws (see [`DrawableExt`]).
pub trait UpdateAndDraw<P = Duration>: Updatable<P> + DrawableExt {
    fn update_and_draw(&mut self, dt: P) {
        self.update_and_draw_in(dt, &mut Draw);
    }

    fn update_and_draw_in<R>(&mut self, dt: P, drawer: &mut R) 
        where
        R: Drawer
    {
        Updatable::<P>::update(self, dt);
        self.draw_in(drawer);
    }
}
impl<S, P> UpdateAndDraw<P> for S where S: Updatable<P> + DrawableExt + ?Sized {}

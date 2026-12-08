//! Drawing with the immediate renderer [`Draw`]: the `draw()` method of every [`Drawable`], and the update-then-draw.

use super::*;
pub use hexga_engine_core::graphics::draw::*;

/// Draws with [`Draw`]. Implemented for every [`Drawable`].
pub trait DrawableExt: Drawable {
    /// Draws with [`Draw`].
    fn draw(&self) {
        self.draw_in(&mut Draw)
    }
}
impl<T: Drawable + ?Sized> DrawableExt for T {}

/// Updates (see [`Updatable`]) then draws (see [`DrawableExt`]).
pub trait UpdateAndDraw<P = Duration>: Updatable<P> + DrawableExt {
    fn update_and_draw(&mut self, dt: P) {
        Updatable::<P>::update(self, dt);
        self.draw();
    }
}
impl<S, P> UpdateAndDraw<P> for S where S: Updatable<P> + DrawableExt + ?Sized {}

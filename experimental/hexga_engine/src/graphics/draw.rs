//! Traits for drawing with an immediate renderer.

use super::*;

/// An immediate renderer usable by a [`Drawable`].
pub trait Drawer: ImmediateRendering {}

impl<R: ImmediateRendering + ?Sized> Drawer for R {}

/// Something that draws itself with an immediate renderer.
///
/// ```ignore
/// DrawCircle::new(vec2(0., 0.), 0.5, Color::RED).with_segments(48).draw();
/// ```
pub trait Drawable {
    /// Draws with [`Draw`].
    fn draw(&mut self) {
        self.draw_in(&mut Draw)
    }

    /// Draws with any renderer: [`Draw`], an [`ImmediateRenderBuilder`]...
    fn draw_in<R>(&mut self, renderer: &mut R)
    where
        R: Drawer;
}

/// Updates (see [`Updatable`]) then draws (see [`Drawable`]).
pub trait UpdateAndDraw<P = Duration>: Updatable<P> + Drawable {
    fn update_and_draw(&mut self, dt: P) {
        Updatable::<P>::update(self, dt);
        self.draw();
    }
}
impl<S, P> UpdateAndDraw<P> for S where S: Updatable<P> + Drawable + ?Sized {}

pub mod common;
pub use common::*;

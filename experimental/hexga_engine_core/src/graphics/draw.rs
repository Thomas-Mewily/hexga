//! Traits for drawing with an immediate renderer.
//!
//! `hexga_engine` adds `draw()` (with the `Draw` singleton) to every [`Drawable`].

use super::*;

/// A renderer usable by a [`Drawable`], including stored GPU meshes, geometry with its own textures, and the stacks of its state
/// (the matrix, the color...).
pub trait Drawer: MeshRenderer + MeshExtendTextured + DrawStackExt {}

impl<R: MeshRenderer + MeshExtendTextured + DrawStackExt> Drawer for R {}

/// Something that draws itself with an immediate renderer.
///
/// ```ignore
/// DrawCircle::new(vec2(0., 0.), 0.5).with_segments(48).with(Color::RED).draw();
/// ```
pub trait Drawable {
    /// Draws with any renderer: `Draw` (in `hexga_engine`), an `ImmediateRenderBuilder`...
    fn draw_in<D>(&self, drawer: &mut D)
    where
        D: Drawer;
}

pub mod common;
pub use common::*;

mod state;
pub use state::*;

mod shape;
pub use shape::*;

mod dashed;
pub use dashed::*;

mod transformed;
pub use transformed::*;

mod text;
pub use text::*;

mod wireframe;
pub use wireframe::*;

#[cfg(test)]
mod tests;

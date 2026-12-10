//! Traits for drawing with an immediate renderer.
//!
//! `hexga_engine` adds `draw()` (with the `Draw` singleton) to every [`Drawable`].

use super::*;

/// A renderer usable by a [`Drawable`], including stored GPU meshes.
pub trait Drawer: MeshRenderer {}

impl<R: MeshRenderer + ?Sized> Drawer for R {}

/// Something that draws itself with an immediate renderer.
///
/// ```ignore
/// DrawCircle::new(vec2(0., 0.), 0.5, Color::RED).with_segments(48).draw();
/// ```
pub trait Drawable {
    /// Draws with any renderer: `Draw` (in `hexga_engine`), an `ImmediateRenderBuilder`...
    fn draw_in<R>(&self, renderer: &mut R)
    where
        R: Drawer;
}

pub mod common;
pub use common::*;

mod text;
pub use text::*;

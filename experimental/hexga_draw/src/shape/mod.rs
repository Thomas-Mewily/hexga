//! What can be drawn by any [`Drawer`]: the basic shapes ([`DrawQuad`], [`DrawCircle`], [`DrawLine`]...), the rounded
//! rectangles ([`RoundedRect`]) and the arcs ([`DrawArc`]), the shapes of `hexga_math` and their outlines, the dashed lines,
//! and the textures stretched on a shape ([`Textured`]).
use super::*;

mod basic;
pub use basic::*;

mod math_shape;
pub use math_shape::*;

mod texture;
pub use texture::*;

mod segments;
pub use segments::*;

mod along;
pub use along::*;

mod rounded;
pub use rounded::*;

#[cfg(feature = "hexga_time")]
mod dashed;
#[cfg(feature = "hexga_time")]
pub use dashed::*;

//! What a [`Drawer`] takes: the numbers of the gpu ([`Gfloat`]...), the [`Vertex`], and the geometry made of them ([`MeshExtend`]).
use super::*;

pub mod typedef;
pub use typedef::*;

pub mod vertex;
pub use vertex::*;

pub mod mesh;
pub use mesh::*;

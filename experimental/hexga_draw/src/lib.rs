#![doc = include_str!("../README.md")]
use hexga_core::prelude::*;
use hexga_core::{stack_extension, utils::ScopeWith};
use hexga_image::prelude::*;
use hexga_math::prelude::*;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Something that draws itself with the drawer `D`.
///
/// `D` is a parameter of the trait, so each type asks for what it needs: any [`Drawer`] for a shape, a drawer with the right
/// [`TexturedMeshExtend::Texture`] for a texture, and nothing for a collection.
///
/// ```ignore
/// impl<D: Drawer> Drawable<D> for House {
///     fn draw_in(&self, drawer: &mut D) {
///         (self.walls, self.roof).draw_in(drawer);
///     }
/// }
/// ```
pub trait Drawable<D> {
    /// Draws with the given drawer.
    fn draw_in(&self, drawer: &mut D);
}

/// Drawn stretched on a rectangle: a texture, a part of one, or an animation of them.
pub trait DrawableInRect<D> {
    fn draw_in_rect_in(&self, rect: Rect2, drawer: &mut D);
}

mod drawer;
pub use drawer::*;

pub mod typedef;
pub use typedef::*;

pub mod vertex;
pub use vertex::*;

pub mod mesh;
pub use mesh::*;

pub mod style;
pub use style::*;

pub mod viewport;
pub use viewport::*;

pub mod scissor;
pub use scissor::*;

pub mod ui;
pub use ui::*;

mod state;
pub use state::*;

mod texture;
pub use texture::*;

mod collection;

mod basic;
pub use basic::*;

mod shape;
pub use shape::*;

#[cfg(feature = "hexga_time")]
mod dashed;
#[cfg(feature = "hexga_time")]
pub use dashed::*;

#[cfg(feature = "hexga_asset")]
mod asset;

#[cfg(feature = "hexga_animation")]
mod animation;

#[cfg(test)]
mod tests;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{
        DrawCircle, DrawDup, DrawEllipse, DrawLine, DrawOutline, DrawPop, DrawPush, DrawQuad, DrawSet, DrawTexture, DrawTextures, DrawTriangle, DrawWith, Textured,
        style::prelude::*, typedef::*, vertex::prelude::*, viewport::prelude::*, scissor::prelude::*, ui::prelude::*,
    };
    #[cfg(feature = "hexga_time")]
    pub use super::{DashDirection, DashedLine};
}

pub mod traits {
    pub use super::{
        DrawCircleExt, DrawEllipseExt, DrawLineExt, DrawOutlineExt, DrawPolygonExt, DrawQuadExt, DrawShape, DrawStack, DrawState, DrawTriangleExt, Drawable, DrawableInRect, Drawer, DrawerCore, DrawerGet, DrawerSet, DrawerMesh, DrawerStack, DrawerState, IntoDrawTexture, TexturedMeshExtend, Outline,
        StackState,
        mesh::{MeshExtend, MeshExtendTriangle},
        style::traits::*, viewport::traits::*, scissor::traits::*, ui::traits::*,
    };
}

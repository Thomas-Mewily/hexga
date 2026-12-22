#![doc = include_str!("../README.md")]
use hexga_core::prelude::*;
use hexga_core::{stack_extension, utils::ScopeWith};
use hexga_image::prelude::*;
use hexga_math::prelude::*;
use hexga_trajectory::prelude::*;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Something that draws itself with the drawer `D`.
///
/// `D` is a parameter of the trait, so each type asks for what it needs: any [`Drawer`] for a shape, a drawer with the right
/// [`TexturedMeshExtend::Texture`] for a texture, and nothing for a collection.
///
/// ```ignore
/// impl<D: Drawer> Drawable<D> for House {
///     type Output = ();
///     fn draw_in(&self, drawer: &mut D) {
///         (self.walls, self.roof).draw_in(drawer);
///     }
/// }
/// ```
pub trait Drawable<D> {
    type Output;
    /// Draws with the given drawer.
    fn draw_in(&self, drawer: &mut D) -> Self::Output;
}

/// Drawn stretched on a rectangle: a texture, a part of one, or an animation of them.
pub trait DrawableInRect<D> {
    fn draw_in_rect_in(&self, rect: Rect2, drawer: &mut D);
}
impl<D, T: DrawableInRect<D> + ?Sized> DrawableInRect<D> for &T {
    fn draw_in_rect_in(&self, rect: Rect2, drawer: &mut D) {
        T::draw_in_rect_in(self, rect, drawer)
    }
}

mod drawer;
pub use drawer::*;

mod geometry;
pub use geometry::*;

mod state;
pub use state::*;

pub mod shape;
pub use shape::*;

pub mod ui;
pub use ui::*;

mod text;
pub use text::*;

mod drawable;

#[cfg(test)]
mod tests;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{
        DrawCircle, DrawDup, DrawEllipse, DrawLine, DrawOutline, DrawPop, DrawPush, DrawQuad, DrawSet, DrawTexture, DrawTextures, DrawTriangle, DrawWith, Textured,
        Curve, DrawAlong, DrawOn, DrawTextAlong, DrawTextInRect, OutlinePath, Segments, Spread,
        state::style::prelude::*, geometry::typedef::*, geometry::vertex::prelude::*, state::viewport::prelude::*, state::scissor::prelude::*, ui::prelude::*,
    };
    #[cfg(feature = "hexga_time")]
    pub use super::{DashDirection, DashedLine};
}

pub mod traits {
    pub use super::{
        DrawCircleExt, DrawEllipseExt, DrawLineExt, DrawOutlineExt, DrawPolygonExt, DrawQuadExt, DrawShape, DrawStack, DrawState, DrawTriangleExt, Drawable, DrawableInRect, Drawer, DrawerCore, DrawerGet, DrawerSet, DrawerMesh, DrawerStack, DrawerState, IntoDrawTexture, TexturedMeshExtend, Outline, PixelsPerUnitExt,
        StackState,
        geometry::mesh::{MeshExtend, MeshExtendTriangle},
        state::style::traits::*, state::viewport::traits::*, state::scissor::traits::*, ui::traits::*, text::traits::*,
    };
}

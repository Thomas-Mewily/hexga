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
///         drawer.quad().rect(self.walls);
///         drawer.polygon(&self.roof).color(Color::RED);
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

    /// Only the part `part` of it, stretched on `rect`: `part` goes from `(0, 0)` (the min corner of the rectangle it is drawn
    /// on) to `(1, 1)` (its max corner). What a [`NineSlice`] draws in each of its cells.
    ///
    /// By default, all of it is drawn so that `part` covers `rect`, and the rest is cut by the scissor (to the pixels of `rect`,
    /// rounded: two parts side by side share their edge). So anything drawn in a rectangle can be cut, ex: what a closure draws.
    /// A texture only draws its part.
    fn draw_part_in_rect_in(&self, part: Rect2, rect: Rect2, drawer: &mut D)
    where
        D: Drawer,
    {
        if part.size.x <= 0. || part.size.y <= 0. {
            return;
        }
        let whole_size = rect.size / part.size;
        let whole = Rect2::new(rect.pos - part.pos * whole_size, whole_size);
        // The pixels of `rect` (`y` going down), rounded the same for every part.
        let viewport = drawer.viewport().rect;
        let matrix = drawer.matrix();
        let pixel = |pos: Vec2| {
            let clip = matrix * vec4(pos.x, pos.y, 0., 1.);
            let w = if clip.w == 0. { 1. } else { clip.w };
            let pixel = viewport.pos + viewport.size * vec2((clip.x / w + 1.) / 2., (1. - clip.y / w) / 2.);
            vec2i(pixel.x.round() as int, pixel.y.round() as int)
        };
        let (a, b) = (pixel(rect.min_corner()), pixel(rect.max_corner()));
        let cut = Rect2i::from_corners(a, b);
        let scissor = drawer.scissor().intersect_or_empty(cut);
        if scissor.size.x <= 0 || scissor.size.y <= 0 {
            return;
        }
        drawer.push_scissor(scissor);
        self.draw_in_rect_in(whole, drawer);
        drawer.pop_scissor();
    }
}
impl<D, T: DrawableInRect<D> + ?Sized> DrawableInRect<D> for &T {
    fn draw_in_rect_in(&self, rect: Rect2, drawer: &mut D) {
        T::draw_in_rect_in(self, rect, drawer)
    }
    fn draw_part_in_rect_in(&self, part: Rect2, rect: Rect2, drawer: &mut D)
    where
        D: Drawer,
    {
        T::draw_part_in_rect_in(self, part, rect, drawer)
    }
}
/// Draws nothing: for the generic places that may draw something in a rectangle, when there is nothing to draw.
impl<D> DrawableInRect<D> for () {
    fn draw_in_rect_in(&self, _rect: Rect2, _drawer: &mut D) {}
    fn draw_part_in_rect_in(&self, _part: Rect2, _rect: Rect2, _drawer: &mut D)
    where
        D: Drawer,
    {
    }
}

mod nine_slice;
pub use nine_slice::*;

mod drawer;
pub use drawer::*;

mod drawing;
pub use drawing::*;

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

pub mod drawable;

#[cfg(test)]
mod tests;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{
        AlongPoint, Curve, DrawTexture, DrawTextures, Drawing, NineSlice, OutlinePath, RoundedRect, Textured,
        SegmentPrecision, SegmentSpacing, Spread,
        state::style::prelude::*, geometry::typedef::*, geometry::vertex::prelude::*, state::viewport::prelude::*, state::scissor::prelude::*, ui::prelude::*,
    };
    #[cfg(feature = "hexga_time")]
    pub use super::DashDirection;
}

pub mod traits {
    pub use super::{
        DrawAlongExt, DrawArcExt, DrawCircleExt, DrawEllipseExt, DrawExt, DrawLineExt, DrawOnExt, DrawOutlineExt, DrawPathExt, DrawPolygonExt, DrawQuadExt, DrawRoundedRectExt, DrawTriangleExt,
        DrawShape, DrawStack, DrawState, Drawable, DrawableInRect, Drawer, DrawerCore, DrawerGet, DrawerSet, DrawerMesh, DrawerStack, DrawerState, IntoDrawTexture, TexturedMeshExtend, Outline, PixelsPerUnitExt,
        StackState,
        geometry::mesh::{MeshExtend, MeshExtendTriangle},
        state::style::traits::*, state::viewport::traits::*, state::scissor::traits::*, ui::traits::*, text::traits::*,
    };
    #[cfg(feature = "hexga_time")]
    pub use super::DrawDashedLineExt;
}

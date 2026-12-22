//! How many segments a curve is drawn with: [`Segments`].
use super::*;

/// How many segments a curve is drawn with: an ellipse, the outline of a circle, a trajectory, a texture along a trajectory...
///
/// A number converts to it: `DrawCircle::new(center, radius).with_segments(6)`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum Segments {
    /// That many (at least the fewest the shape needs).
    Count(usize),
    /// Chosen when it is drawn, from its size on the screen: its segments aren't visible, and a small one has few of them.
    /// Times the detail of the drawer ([`Drawer::detail`]): the engine lowers it when the frames take too long.
    #[default]
    Auto,
}

impl From<usize> for Segments {
    fn from(count: usize) -> Self {
        Self::Count(count)
    }
}

impl Segments {
    /// The most segments [`Self::Auto`] gives.
    pub const MAX_AUTO: usize = 512;
    /// How far from the true curve a segment can be with [`Self::Auto`], in pixels, at a detail of `1`.
    pub const AUTO_TOLERANCE: float = 0.25;

    /// The segments of an arc of `angle` radians and of `radius` (in the unit of the current matrix), drawn by `drawer`, `min` at
    /// least.
    pub fn for_arc<D: Drawer + ?Sized>(self, drawer: &D, radius: float, angle: float, min: usize) -> usize {
        match self {
            Self::Count(count) => Ord::max(count, min),
            Self::Auto => {
                let radius = radius.abs() * drawer.pixels_per_unit();
                let tolerance = Self::AUTO_TOLERANCE / float::max(drawer.detail(), 0.01);
                if radius <= tolerance {
                    return min;
                }
                // The angle of a segment whose middle is `tolerance` away from the arc.
                let step = 2. * (1. - tolerance / radius).acos();
                Ord::clamp((angle.abs() / step).ceil() as usize, min, Ord::max(min, Self::MAX_AUTO))
            }
        }
    }
    /// The segments of a line of `length` (in the unit of the current matrix) drawn by `drawer`: one every `pixels` on the
    /// screen (at a detail of `1`) with [`Self::Auto`], `min` at least.
    pub fn for_length<D: Drawer + ?Sized>(self, drawer: &D, length: float, pixels: float, min: usize) -> usize {
        match self {
            Self::Count(count) => Ord::max(count, min),
            Self::Auto => {
                let length = length.abs() * drawer.pixels_per_unit() * float::max(drawer.detail(), 0.01);
                Ord::clamp((length / float::max(pixels, 0.01)).ceil() as usize, min, Ord::max(min, Self::MAX_AUTO))
            }
        }
    }
}

/// How big a unit of the current matrix is on the screen.
pub trait PixelsPerUnitExt: Drawer {
    /// The pixels of a unit of the current matrix (the longest of its axes, without perspective).
    fn pixels_per_unit(&self) -> float {
        let (matrix, viewport) = (self.matrix(), self.viewport().rect);
        let origin = matrix * vec4(0., 0., 0., 1.);
        let w = if origin.w == 0. { 1. } else { origin.w };
        let half = viewport.size / 2.;
        let axis = |v: Vec4| (vec2(v.x, v.y) / w * half).length();
        float::max(axis(matrix * vec4(1., 0., 0., 0.)), axis(matrix * vec4(0., 1., 0., 0.)))
    }
}
impl<D: Drawer + ?Sized> PixelsPerUnitExt for D {}

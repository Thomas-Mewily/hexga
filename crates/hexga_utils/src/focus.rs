//! [`FocusRect`]: a rectangle to show entirely in another one (a viewport...), whatever their aspect ratios. And [`Continuity`]:
//! continuous or discrete.
use super::*;
use super::control::Dpad;
use hexga_math::prelude::*;

/// How the focus rect is scaled relative to the viewport.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
pub enum FocusAspect {
    /// The same scale on both axes: the biggest one that fits.
    #[default]
    Uniform,
    /// Each axis has its own scale; fills the viewport, nothing around.
    Stretch,
}

/// If a value is any number, or only a whole one.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
pub enum Continuity {
    /// Any float.
    #[default]
    Continuous,
    /// Any int.
    Discrete,
}

/// How a [`FocusRect`] is scaled when its aspect ratio isn't the one of the viewport.
///
/// [`Continuity::Discrete`] gives whole pixels per unit (or whole units per pixel when it's too small), and puts the
/// rectangle on a whole pixel. With [`FocusAspect::Stretch`], each axis is quantized on its own (non square pixels).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FocusScaling {
    pub aspect: FocusAspect,
    pub quantization: Continuity,
}

impl FocusScaling {
    pub const UNIFORM: Self = Self::new(FocusAspect::Uniform, Continuity::Continuous);
    pub const UNIFORM_DISCRETE: Self = Self::new(FocusAspect::Uniform, Continuity::Discrete);
    pub const STRETCH: Self = Self::new(FocusAspect::Stretch, Continuity::Continuous);
    pub const STRETCH_DISCRETE: Self = Self::new(FocusAspect::Stretch, Continuity::Discrete);

    pub const fn new(aspect: FocusAspect, quantization: Continuity) -> Self {
        Self { aspect, quantization }
    }
    pub const fn with_aspect(self, aspect: FocusAspect) -> Self {
        Self { aspect, ..self }
    }
    pub const fn with_quantization(self, quantization: Continuity) -> Self {
        Self { quantization, ..self }
    }
    pub const fn is_uniform(&self) -> bool {
        matches!(self.aspect, FocusAspect::Uniform)
    }
    pub const fn is_discrete(&self) -> bool {
        matches!(self.quantization, Continuity::Discrete)
    }

    /// Pixels per unit to show `asked` in `viewport`. An empty axis fits at any scale.
    pub fn scale<F: Float>(&self, asked: Vector2<F>, viewport: Vector2<F>) -> Vector2<F> {
        let fit = |axis: usize| (asked[axis] > F::ZERO).then(|| viewport[axis] / asked[axis]);
        let (x, y) = (fit(0), fit(1));
        let scale = match self.aspect {
            FocusAspect::Stretch => Vector2::new(x.unwrap_or(F::ONE), y.unwrap_or(F::ONE)),
            FocusAspect::Uniform => Vector2::splat(match (x, y) {
                (Some(x), Some(y)) => if x < y { x } else { y },
                (x, y) => x.or(y).unwrap_or(F::ONE),
            }),
        };
        Vector2::new(self.quantize(scale.x), self.quantize(scale.y))
    }

    /// Whole pixels per unit to show `asked` in `viewport`, at least `1`: an integer can't be smaller.
    /// An empty axis fits at any scale.
    pub fn scale_int<I: Integer>(&self, asked: Vector2<I>, viewport: Vector2<I>) -> Vector2<I> {
        let fit = |axis: usize| (asked[axis] > I::ZERO).then(|| viewport[axis] / asked[axis]);
        let at_least_one = |v: I| if v < I::ONE { I::ONE } else { v };
        let (x, y) = (fit(0), fit(1));
        match self.aspect {
            FocusAspect::Stretch => Vector2::new(at_least_one(x.unwrap_or(I::ONE)), at_least_one(y.unwrap_or(I::ONE))),
            FocusAspect::Uniform => Vector2::splat(at_least_one(match (x, y) {
                (Some(x), Some(y)) => if x < y { x } else { y },
                (x, y) => x.or(y).unwrap_or(I::ONE),
            })),
        }
    }

    /// With [`Continuity::Discrete`]: whole pixels per unit, or whole units per pixel below `1`.
    pub fn quantize<F: Float>(&self, scale: F) -> F {
        match self.quantization {
            Continuity::Discrete if scale >= F::ONE => scale.floor(),
            Continuity::Discrete if scale > F::ZERO => F::ONE / (F::ONE / scale).ceil(),
            _ => scale,
        }
    }

    /// With [`Continuity::Discrete`]: rounded to a whole pixel.
    pub fn snap<F: Float>(&self, pixel: Vector2<F>) -> Vector2<F> {
        if self.is_discrete() { pixel.round() } else { pixel }
    }
}

impl From<FocusAspect> for FocusScaling {
    fn from(aspect: FocusAspect) -> Self {
        Self { aspect, ..Self::default() }
    }
}

/// A rectangle of the world to show entirely in a viewport, as big as possible.
///
/// The viewport rarely has the same aspect ratio: [`Self::aspect`] tells how to scale, and [`Self::center`] where to put
/// the extra space. [`Self::focus_in`] gives the result.
///
/// ```
/// use hexga_utils::focus::*;
/// use hexga_math::prelude::*;
///
/// // 10x10 units in 200x100 pixels: 10 pixels per unit, and 5 more units on the left and on the right.
/// let focused = FocusRect::new(rect2(0., 0., 10., 10.)).focus_in(rect2(0., 0., 200., 100.));
/// assert_eq!(focused.got, rect2(-5., 0., 20., 10.));
/// assert_eq!(focused.bonus.left, rect2(-5., 0., 5., 10.));
/// assert_eq!(focused.bonus.right, rect2(10., 0., 5., 10.));
/// ```
#[derive(Clone, Copy, PartialEq, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FocusRect<F: Float = float> { 
    /// In the world, `y` going up.
    pub asked: Rectangle2<F>,
    /// The part of the extra space put on the left (`x`) and below (`y`), from `0` to `1`. Default: half, so the rectangle is centered.
    pub center: Vector2<F>,
    pub aspect: FocusScaling,

    // Only for the rectangle to rectangle mapping, no scissor, no clip
}

impl<F: Float> FocusRect<F> {
    pub const fn new(asked: Rectangle2<F>) -> Self {
        Self { asked, center: Vector2::HALF, aspect: FocusScaling::UNIFORM }
    }
    pub const fn with_margin(self, margin: Vector2<F>) -> Self {
        Self { center: margin, ..self }
    }
    pub const fn with_aspect(self, aspect: FocusScaling) -> Self {
        Self { aspect, ..self }
    }

    /// Shows the rectangle in `viewport`, in pixels (`y` going down).
    pub fn focus_in(&self, viewport: Rectangle2<F>) -> FocusedRect<F> {
        let expected = self.asked;
        if viewport.size.x <= F::ZERO || viewport.size.y <= F::ZERO {
            // Nothing is visible, ex: a minimized window.
            return FocusedRect { got: expected, expected, bonus: Self::bonus(expected, expected), viewport };
        }

        let scale = self.aspect.scale(expected.size, viewport.size);
        let size = expected.size * scale;
        // The top left corner of the asked rectangle, in pixels.
        let extra = viewport.size - size;
        let pos = self.aspect.snap(viewport.pos + extra * Vector2::new(self.center.x, F::ONE - self.center.y));
        let left = pos.x - viewport.pos.x;
        let below = viewport.size.y - size.y - (pos.y - viewport.pos.y);
        let got = Rectangle2::new(expected.pos - Vector2::new(left, below) / scale, viewport.size / scale);
        FocusedRect { got, expected, bonus: Self::bonus(got, expected), viewport }
    }

    fn bonus(got: Rectangle2<F>, expected: Rectangle2<F>) -> Dpad<Rectangle2<F>> {
        let (min, max) = (got.min_corner(), got.max_corner());
        let (in_min, in_max) = (expected.min_corner(), expected.max_corner());
        let rect = |x0, y0, x1, y1| Rectangle2::from_min_max(Vector2::new(x0, y0), Vector2::new(x1, y1));
        Dpad {
            up: rect(in_min.x, in_max.y, in_max.x, max.y),
            down: rect(in_min.x, min.y, in_max.x, in_min.y),
            left: rect(min.x, min.y, in_min.x, max.y),
            right: rect(in_max.x, min.y, max.x, max.y),
        }
    }
}

impl<F: Float> From<Rectangle2<F>> for FocusRect<F> {
    fn from(asked: Rectangle2<F>) -> Self {
        Self::new(asked)
    }
}

/// What a [`FocusRect`] gives in a viewport: its matrix ([`GetMatrix`]) is a 2D camera for the viewport [`Self::viewport`].
#[derive(Clone, Copy, PartialEq, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FocusedRect<F: Float = float> {
    /// What is visible: [`Self::expected`], with the extra space around it.
    pub got: Rectangle2<F>,
    /// What was asked: [`FocusRect::asked`].
    pub expected: Rectangle2<F>,
    /// The extra space on each side, possibly empty: the part of [`Self::got`] outside of [`Self::expected`].
    ///
    /// They don't overlap: the corners are in the left and the right ones.
    pub bonus: Dpad<Rectangle2<F>>,
    /// Where [`Self::got`] is drawn, in pixels (`y` going down).
    pub viewport: Rectangle2<F>,
}

impl<F: Float> FocusedRect<F> {
    /// The position in the world of a pixel, ex: the one of the mouse.
    pub fn pixel_to_world(&self, pixel: Vector2<F>) -> Vector2<F> {
        let coef = (pixel - self.viewport.pos) / self.viewport.size;
        self.got.pos + self.got.size * Vector2::new(coef.x, F::ONE - coef.y)
    }
    /// The pixel of a position in the world.
    pub fn world_to_pixel(&self, pos: Vector2<F>) -> Vector2<F> {
        let coef = (pos - self.got.pos) / self.got.size;
        self.viewport.pos + self.viewport.size * Vector2::new(coef.x, F::ONE - coef.y)
    }
}

impl<F: Float> GetMatrix<F, 4, 4> for FocusedRect<F> {
    /// From [`Self::got`] to the normalized device coordinates (from `-1` to `1`).
    fn matrix(&self) -> Matrix4<F> {
        // An empty axis has no scale: keeps the matrix finite.
        let scale = |size: F| if size > F::ZERO { F::TWO / size } else { F::ZERO };
        let (scale_x, scale_y) = (scale(self.got.size.x), scale(self.got.size.y));
        let center = self.got.center();
        Matrix4::from_col(vector4(
            vector4(scale_x, F::ZERO, F::ZERO, F::ZERO),
            vector4(F::ZERO, scale_y, F::ZERO, F::ZERO),
            vector4(F::ZERO, F::ZERO, F::ONE, F::ZERO),
            vector4(-center.x * scale_x, -center.y * scale_y, F::ZERO, F::ONE),
        ))
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn square() -> FocusRect {
        FocusRect::new(rect2(0., 0., 10., 10.))
    }

    #[test]
    fn float_keeps_the_aspect_ratio_and_centers() {
        let tall = square().focus_in(rect2(30., 40., 100., 200.));
        assert_eq!(tall.got, rect2(0., -5., 10., 20.));
        assert_eq!((tall.bonus.up, tall.bonus.down), (rect2(0., 10., 10., 5.), rect2(0., -5., 10., 5.)));
        assert!(tall.bonus.left.is_empty() && tall.bonus.right.is_empty());
        assert_eq!(tall.viewport, rect2(30., 40., 100., 200.));
    }

    #[test]
    fn margin_places_the_extra_space() {
        let wide = rect2(0., 0., 200., 100.);
        assert_eq!(square().with_margin(vec2(0., 0.)).focus_in(wide).got, rect2(0., 0., 20., 10.));
        assert_eq!(square().with_margin(vec2(1., 0.)).focus_in(wide).got, rect2(-10., 0., 20., 10.));
        // `y` is the part below.
        assert_eq!(square().with_margin(vec2(0., 1.)).focus_in(rect2(0., 0., 100., 200.)).got, rect2(0., -10., 10., 20.));
    }

    #[test]
    fn none_stretches() {
        let focused = square().with_aspect(FocusScaling::STRETCH).focus_in(rect2(0., 0., 200., 100.));
        assert_eq!(focused.got, focused.expected);
    }

    #[test]
    fn int_has_whole_pixels() {
        let focused = square().with_aspect(FocusScaling::UNIFORM_DISCRETE).focus_in(rect2(0.5, 0., 105., 39.));
        // 3 pixels per unit, the corner on a whole pixel.
        assert_eq!(focused.got.size, vec2(35., 13.));
        let corner = focused.world_to_pixel(vec2(0., 10.));
        assert!((corner.x - corner.x.round()).abs() < 1e-3 && (corner.y - corner.y.round()).abs() < 1e-3);
        // Too small: 4 units per pixel.
        assert_eq!(square().with_aspect(FocusScaling::UNIFORM_DISCRETE).focus_in(rect2(0., 0., 3., 3.)).got.size, vec2(12., 12.));
    }


    #[test]
    fn the_camera_and_the_pixels_agree() {
        let focused = FocusRect::new(rect2(-3., 2., 4., 6.)).with_margin(vec2(0.2, 0.7)).focus_in(rect2(10., 20., 300., 100.));
        let close = |a: Vec2, b: Vec2| (a - b).length() < 1e-3;
        // The corners of the visible rectangle are the ones of the viewport.
        assert!(close(focused.matrix().transform_position(focused.got.min_corner().with_z(0.)).into(), vec2(-1., -1.)));
        assert!(close(focused.matrix().transform_position(focused.got.max_corner().with_z(0.)).into(), vec2(1., 1.)));
        assert!(close(focused.pixel_to_world(vec2(10., 120.)), focused.got.min_corner()));
        let pos = vec2(-1., 5.);
        assert!(close(focused.pixel_to_world(focused.world_to_pixel(pos)), pos));
    }

    #[test]
    fn empty_sizes_stay_finite() {
        for (asked, viewport) in [(rect2(1., 1., 0., 0.), rect2(0., 0., 100., 50.)), (rect2(0., 0., 5., 0.), rect2(0., 0., 100., 50.)), (rect2(0., 0., 5., 5.), rect2(0., 0., 0., 0.))] {
            for aspect in [FocusScaling::STRETCH, FocusScaling::UNIFORM, FocusScaling::UNIFORM_DISCRETE] {
                let focused = FocusRect::new(asked).with_aspect(aspect).focus_in(viewport);
                assert!(focused.matrix().is_finite(), "{focused:?}");
            }
        }
    }
}

pub mod prelude {
    pub use super::{Continuity, FocusAspect, FocusRect, FocusScaling, FocusedRect};
}

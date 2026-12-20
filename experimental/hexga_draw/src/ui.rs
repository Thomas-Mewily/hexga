//! The units of a user interface that depend on the screen: [`UiNumber`], [`VecUi`] and [`RectUi`], converted with a [`UiScale`].
use super::*;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

/// A length made of several units, added together: pixels, a length in the world, and parts of the monitor, of the window and of
/// the viewport.
///
/// It is converted at any moment with the current ones (see [`UiConvert`], and `to_world()` and `to_pixel()` in `hexga_engine`).
/// Ex: a text with the same size on every screen, a margin of 10 pixels...
///
/// ```
/// use hexga_draw::prelude::*;
/// use hexga_math::prelude::*;
///
/// // 10% of the height of a 1920x1080 monitor, minus 8 pixels.
/// let height = UiNumber::monitor_min(0.1) - UiNumber::pixel(8.);
/// let scale = UiScale { monitor: vec2(1920., 1080.), window: vec2(800., 600.), viewport: vec2(400., 600.), pixel_per_unit: vec2(50., 50.) };
/// assert_eq!(height.to_pixel_in(&scale), 100);
/// assert_eq!(height.to_world_in(&scale), 2.);
///
/// // Two units on the right, and half of the smallest side of the viewport.
/// let size: VecUi = vector2(UiNumber::value(2.), UiNumber::viewport_min(0.5));
/// assert_eq!(size.to_pixel_in(&scale), vec2i(100, 200));
/// assert_eq!(size.to_world_in(&scale), vec2(2., 4.));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(default))]
pub struct UiNumber<T = float> {
    /// In pixels.
    pub pixel: T,
    /// In the unit of the current world: the one of the current matrix.
    pub value: T,
    /// Part of the smallest side of the current monitor: `1` is the whole side.
    pub monitor_min: T,
    /// Part of the largest side of the current monitor.
    pub monitor_max: T,
    
    // + Same for window
    // Coef for the same current monitor axis 
    // pub monitor: T,
    // Coef for the monitor opposite axis 
    // pub monitor_opposite: T,

    // + User should choose if it prefer x or y axis...

    /// Part of the smallest side of the window.
    pub window_min: T,
    /// Part of the largest side of the window.
    pub window_max: T,
    /// Part of the smallest side of the current viewport.
    pub viewport_min: T,
    /// Part of the largest side of the current viewport.
    pub viewport_max: T,
}

/// A size or a position in two dimensions, made of [`UiNumber`]s. Its `x` and its `y` can use different units.
pub type VecUiOf<T = float> = Vector2<UiNumber<T>>;
/// A size or a position in two dimensions, made of [`UiNumber`]s. Its `x` and its `y` can use different units.
pub type VecUi = VecUiOf;
/// A rectangle made of [`UiNumber`]s.
pub type RectUiOf<T = float> = Rectangle<VecUiOf<T>>;
/// A rectangle made of [`UiNumber`]s.
pub type RectUi = RectUiOf;

macro_rules! map_fields {
    ($f:expr, $first:expr $(, $other:expr)*) => {
        UiNumber {
            pixel: $f($first.pixel $(, $other.pixel)*),
            value: $f($first.value $(, $other.value)*),
            monitor_min: $f($first.monitor_min $(, $other.monitor_min)*),
            monitor_max: $f($first.monitor_max $(, $other.monitor_max)*),
            window_min: $f($first.window_min $(, $other.window_min)*),
            window_max: $f($first.window_max $(, $other.window_max)*),
            viewport_min: $f($first.viewport_min $(, $other.viewport_min)*),
            viewport_max: $f($first.viewport_max $(, $other.viewport_max)*),
        }
    };
}

macro_rules! impl_unit {
    ($($(#[$doc:meta])* $unit:ident),*) => {
        impl<T: Zero + Copy> UiNumber<T> {
            $(
                $(#[$doc])*
                pub const fn $unit($unit: T) -> Self {
                    Self { $unit, ..Self::ZERO }
                }
            )*
        }
    };
}
impl_unit!(
    /// Only this number of pixels.
    pixel,
    /// Only this length in the current world.
    value,
    /// Only this part of the smallest side of the monitor.
    monitor_min,
    /// Only this part of the largest side of the monitor.
    monitor_max,
    /// Only this part of the smallest side of the window.
    window_min,
    /// Only this part of the largest side of the window.
    window_max,
    /// Only this part of the smallest side of the viewport.
    viewport_min,
    /// Only this part of the largest side of the viewport.
    viewport_max
);

impl<T: Zero> Zero for UiNumber<T> {
    const ZERO: Self = Self {
        pixel: T::ZERO,
        value: T::ZERO,
        monitor_min: T::ZERO,
        monitor_max: T::ZERO,
        window_min: T::ZERO,
        window_max: T::ZERO,
        viewport_min: T::ZERO,
        viewport_max: T::ZERO,
    };
}

impl<T: Add<Output = T>> Add for UiNumber<T> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        map_fields!(T::add, self, rhs)
    }
}
impl<T: Sub<Output = T>> Sub for UiNumber<T> {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        map_fields!(T::sub, self, rhs)
    }
}
impl<T: Neg<Output = T>> Neg for UiNumber<T> {
    type Output = Self;
    fn neg(self) -> Self {
        map_fields!(T::neg, self)
    }
}
impl<T: Mul<Output = T> + Copy> Mul<T> for UiNumber<T> {
    type Output = Self;
    fn mul(self, rhs: T) -> Self {
        map_fields!(|field: T| field * rhs, self)
    }
}
impl<T: Div<Output = T> + Copy> Div<T> for UiNumber<T> {
    type Output = Self;
    fn div(self, rhs: T) -> Self {
        map_fields!(|field: T| field / rhs, self)
    }
}
impl<T: Add<Output = T> + Copy> AddAssign for UiNumber<T> {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}
impl<T: Sub<Output = T> + Copy> SubAssign for UiNumber<T> {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}
impl<T: Mul<Output = T> + Copy> MulAssign<T> for UiNumber<T> {
    fn mul_assign(&mut self, rhs: T) {
        *self = *self * rhs;
    }
}
impl<T: Div<Output = T> + Copy> DivAssign<T> for UiNumber<T> {
    fn div_assign(&mut self, rhs: T) {
        *self = *self / rhs;
    }
}
impl<T: Zero + Add<Output = T>> std::iter::Sum for UiNumber<T> {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ZERO, Self::add)
    }
}

/// What a [`UiNumber`] depends on, in pixels.
///
/// The current one is given by [`GetUiScale`]: `Draw.ui_scale()` in `hexga_engine`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiScale<F: Float = float> {
    pub monitor: Vector2<F>,
    pub window: Vector2<F>,
    pub viewport: Vector2<F>,
    /// The size in pixels of one unit of the world, on each axis of the world.
    pub pixel_per_unit: Vector2<F>,
}
impl<F: Float> UiScale<F> {
    /// The scale of a monitor (or of the window without a monitor, ex: in a browser that doesn't say it), a window, and a
    /// viewport of these sizes, drawn with this matrix.
    pub fn new(monitor: Option<Vector2<F>>, window: Vector2<F>, viewport: Vector2<F>, matrix: &Matrix4<F>) -> Self {
        Self {
            monitor: monitor.filter(|size| size.x > F::ZERO && size.y > F::ZERO).unwrap_or(window),
            window,
            viewport,
            pixel_per_unit: Self::pixel_per_unit(matrix, viewport),
        }
    }
    /// For what only knows its viewport and its matrix: the window and the monitor are the size of the viewport.
    pub fn from_viewport(viewport: Vector2<F>, matrix: &Matrix4<F>) -> Self {
        Self::new(None, viewport, viewport, matrix)
    }

    /// The size in pixels of one unit of the world, drawn with this matrix in a viewport of this size.
    ///
    /// For a 2D matrix: in perspective, it depends on the depth.
    pub fn pixel_per_unit(matrix: &Matrix4<F>, viewport: Vector2<F>) -> Vector2<F> {
        let origin = *matrix * Vector4::new(F::ZERO, F::ZERO, F::ZERO, F::ONE);
        let half = viewport / F::TWO;
        let length = |axis: Vector4<F>| {
            let axis = *matrix * axis;
            let (x, y) = (axis.x * half.x / origin.w, axis.y * half.y / origin.w);
            (x * x + y * y).sqrt()
        };
        Vector2::new(length(Vector4::new(F::ONE, F::ZERO, F::ZERO, F::ZERO)), length(Vector4::new(F::ZERO, F::ONE, F::ZERO, F::ZERO)))
    }

    /// In pixels, along an axis of the world.
    fn pixels(&self, number: UiNumber<F>, pixel_per_unit: F) -> F {
        let part = |size: Vector2<F>, min: F, max: F| {
            let (smallest, largest) = if size.x < size.y { (size.x, size.y) } else { (size.y, size.x) };
            smallest * min + largest * max
        };
        number.pixel
            + number.value * pixel_per_unit
            + part(self.monitor, number.monitor_min, number.monitor_max)
            + part(self.window, number.window_min, number.window_max)
            + part(self.viewport, number.viewport_min, number.viewport_max)
    }
    /// In the unit of the world, along an axis of the world. `0` when the world is flat along this axis.
    fn world(&self, number: UiNumber<F>, pixel_per_unit: F) -> F {
        if pixel_per_unit == F::ZERO { F::ZERO } else { self.pixels(number, pixel_per_unit) / pixel_per_unit }
    }
}

/// Gives the current [`UiScale`]: what knows the monitor, the window, the viewport and the matrix (ex: `Draw` in `hexga_engine`).
pub trait GetUiScale<F: Float = float> {
    fn ui_scale(&self) -> UiScale<F>;
}
impl<F: Float> GetUiScale<F> for UiScale<F> {
    fn ui_scale(&self) -> UiScale<F> {
        *self
    }
}

/// Converts a [`UiNumber`], a [`VecUi`] or a [`RectUi`] with a given [`UiScale`].
///
/// A number on its own is along the `y` axis, like the height of a text.
pub trait UiConvert<F: Float = float> {
    type World;
    type Pixel;
    /// In the unit of the world.
    fn to_world_in(&self, scale: &UiScale<F>) -> Self::World;
    /// In pixels, rounded to the nearest.
    fn to_pixel_in(&self, scale: &UiScale<F>) -> Self::Pixel;
}
impl<F: Float> UiConvert<F> for UiNumber<F>
where
    int: CastFrom<F>,
{
    type World = F;
    type Pixel = int;
    fn to_world_in(&self, scale: &UiScale<F>) -> F {
        scale.world(*self, scale.pixel_per_unit.y)
    }
    fn to_pixel_in(&self, scale: &UiScale<F>) -> int {
        int::cast_from(scale.pixels(*self, scale.pixel_per_unit.y).round())
    }
}
impl<F: Float> UiConvert<F> for VecUiOf<F>
where
    int: CastFrom<F>,
{
    type World = Vector2<F>;
    type Pixel = Vec2i;
    fn to_world_in(&self, scale: &UiScale<F>) -> Vector2<F> {
        Vector2::new(scale.world(self.x, scale.pixel_per_unit.x), scale.world(self.y, scale.pixel_per_unit.y))
    }
    fn to_pixel_in(&self, scale: &UiScale<F>) -> Vec2i {
        let pixels = |number, pixel_per_unit: F| int::cast_from(scale.pixels(number, pixel_per_unit).round());
        Vec2i::new(pixels(self.x, scale.pixel_per_unit.x), pixels(self.y, scale.pixel_per_unit.y))
    }
}
impl<F: Float> UiConvert<F> for RectUiOf<F>
where
    int: CastFrom<F>,
{
    type World = Rectangle2<F>;
    type Pixel = Rect2i;
    fn to_world_in(&self, scale: &UiScale<F>) -> Rectangle2<F> {
        Rectangle2::new(self.pos.to_world_in(scale), self.size.to_world_in(scale))
    }
    fn to_pixel_in(&self, scale: &UiScale<F>) -> Rect2i {
        Rect2i::new(self.pos.to_pixel_in(scale), self.size.to_pixel_in(scale))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCALE: UiScale = UiScale { monitor: vec2(1920., 1080.), window: vec2(800., 600.), viewport: vec2(400., 600.), pixel_per_unit: vec2(10., 20.) };

    #[test]
    fn each_unit_is_added() {
        let number = UiNumber { pixel: 3., value: 2., monitor_min: 0.1, monitor_max: 0.1, window_min: 0.1, window_max: 0.1, viewport_min: 0.1, viewport_max: 0.1 };
        assert_eq!(number.to_pixel_in(&SCALE), 3 + 40 + 108 + 192 + 60 + 80 + 40 + 60);
        let double = number + number;
        assert_eq!(double, number * 2.);
        assert_eq!(double / 2. - number, UiNumber::ZERO);
        assert_eq!([number, number].into_iter().sum::<UiNumber>(), double);
    }

    #[test]
    fn each_axis_has_its_own_scale() {
        let size = VecUi::splat(UiNumber::pixel(40.));
        assert_eq!(size.to_world_in(&SCALE), vec2(4., 2.));
        let rect = RectUi::new(VecUi::splat(UiNumber::value(1.)), size);
        assert_eq!(rect.to_pixel_in(&SCALE), rect2i(10, 20, 40, 40));
        assert_eq!(rect.to_world_in(&SCALE), rect2(1., 1., 4., 2.));
    }

    #[test]
    fn the_scale_follows_the_matrix() {
        // 16 by 9 units on a viewport of 1600 by 900 pixels.
        let matrix = Mat4::from_scale(vec4(2. / 16., 2. / 9., 1., 1.));
        let scale = UiScale::pixel_per_unit(&matrix, vec2(1600., 900.));
        assert!((scale - vec2(100., 100.)).x.abs() < 0.01 && (scale - vec2(100., 100.)).y.abs() < 0.01, "{scale:?}");
    }
}

pub mod prelude {
    pub use super::traits::*;
    pub use super::{RectUi, RectUiOf, UiNumber, UiScale, VecUi, VecUiOf};
}

pub mod traits {
    pub use super::{GetUiScale, UiConvert};
}

//! [`UiFloat`]: a length made of units that depend on the screen.
use super::*;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

/// A length made of several units, added together: pixels, a length in the world, and parts of the monitor, of the window and of
/// the viewport.
///
/// It is converted at any moment with the current ones (see [`UiConvert`], and `to_world()` and `to_pixel()` in `hexga_engine`).
/// Ex: a text with the same size on every screen, a margin of 10 pixels...
///
/// ```
/// use hexga_ui::prelude::*;
/// use hexga_math::prelude::*;
///
/// // 10% of the height of a 1920x1080 monitor, minus 8 pixels.
/// let height = UiFloat::monitor_min(0.1) - UiFloat::pixel(8.);
/// let scale = UiResolution { monitor: vec2(1920., 1080.), window: vec2(800., 600.), viewport: vec2(400., 600.), pixel_per_unit: vec2(50., 50.) };
/// assert_eq!(height.to_pixel_in(&scale), 100);
/// assert_eq!(height.to_world_in(&scale), 2.);
///
/// // Two units on the right, and half of the smallest side of the viewport.
/// let size: UiVec = vector2(UiFloat::value(2.), UiFloat::viewport_min(0.5));
/// assert_eq!(size.to_pixel_in(&scale), vec2i(100, 200));
/// assert_eq!(size.to_world_in(&scale), vec2(2., 4.));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(default))]
pub struct UiFloat<T = float> {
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

/// A size or a position in two dimensions, made of [`UiFloat`]s. Its `x` and its `y` can use different units.
pub type UiVecOf<T = float> = Vector2<UiFloat<T>>;
/// A size or a position in two dimensions, made of [`UiFloat`]s. Its `x` and its `y` can use different units.
pub type UiVec = UiVecOf;
/// A rectangle made of [`UiFloat`]s.
pub type UiRectangle<T = float> = Rectangle<UiVecOf<T>>;
/// A rectangle made of [`UiFloat`]s.
pub type UiRect = UiRectangle;

macro_rules! map_fields {
    ($f:expr, $first:expr $(, $other:expr)*) => {
        UiFloat {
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
        impl<T: Zero + Copy> UiFloat<T> {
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

impl<T: Zero + Copy> UiFloat<T> {
    /// Only these lengths in the current world, on each axis.
    pub fn value_vec(value: Vector2<T>) -> UiVecOf<T> {
        Vector2::new(Self::value(value.x), Self::value(value.y))
    }
    /// Only these numbers of pixels, on each axis.
    pub fn pixel_vec(pixel: Vector2<T>) -> UiVecOf<T> {
        Vector2::new(Self::pixel(pixel.x), Self::pixel(pixel.y))
    }
}

impl<T: Zero> Zero for UiFloat<T> {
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

impl<T: Add<Output = T>> Add for UiFloat<T> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        map_fields!(T::add, self, rhs)
    }
}
impl<T: Sub<Output = T>> Sub for UiFloat<T> {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        map_fields!(T::sub, self, rhs)
    }
}
impl<T: Neg<Output = T>> Neg for UiFloat<T> {
    type Output = Self;
    fn neg(self) -> Self {
        map_fields!(T::neg, self)
    }
}
impl<T: Mul<Output = T> + Copy> Mul<T> for UiFloat<T> {
    type Output = Self;
    fn mul(self, rhs: T) -> Self {
        map_fields!(|field: T| field * rhs, self)
    }
}
impl<T: Div<Output = T> + Copy> Div<T> for UiFloat<T> {
    type Output = Self;
    fn div(self, rhs: T) -> Self {
        map_fields!(|field: T| field / rhs, self)
    }
}
impl<T: Add<Output = T> + Copy> AddAssign for UiFloat<T> {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}
impl<T: Sub<Output = T> + Copy> SubAssign for UiFloat<T> {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}
impl<T: Mul<Output = T> + Copy> MulAssign<T> for UiFloat<T> {
    fn mul_assign(&mut self, rhs: T) {
        *self = *self * rhs;
    }
}
impl<T: Div<Output = T> + Copy> DivAssign<T> for UiFloat<T> {
    fn div_assign(&mut self, rhs: T) {
        *self = *self / rhs;
    }
}
impl<T: Zero + Add<Output = T>> std::iter::Sum for UiFloat<T> {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ZERO, Self::add)
    }
}
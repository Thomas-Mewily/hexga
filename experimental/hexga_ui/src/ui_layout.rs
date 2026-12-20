use super::*;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

/*
pub trait UiLayout
{
    fn checkbox(&mut self, checked: &mut bool);
    fn button(&mut self) -> UiButton;

    fn progressbar<V,R>(&mut self, value: &V, range: &R)
        where R: RangeBounds<V>, V: UiLayout;
    
    fn slider<V,R>(&mut self, value: &mut V, range: &R)
        where R: RangeBounds<V>, V: UiLayout;

    fn slider_mut<V,R>(&mut self, value: &mut V, range: &mut R)
        where R: RangeBounds<V>, V: UiLayout;

    fn set_separator(&mut self, axis: UiSeparatorAxis);
    fn list<I,Item>(&mut self, items: I) where I: IntoIterator<Item = Item>;
}
*/
/*
pub trait UiDrawable
{
    type Param;
    fn draw(&mut self);
}
*/
pub type UiSeparatorAxisIndex = u8;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Debug)]
pub enum UiSeparatorAxis
{
    /// Split on the X axis
    X, 
    /// Split on the Y axis
    Y,
    /// Max of the current viewport
    Max,
    /// Min of the current viewport
    #[default]
    Min,
    /// Opposite of the current one
    Opposite,
    /// Keep the current axis 
    Current,
}

pub struct UiButton
{
    pub state: ButtonStateEvolution,
    pub hover: bool,
}



pub trait UiDrawer : Drawer + GetUiResolution
{
    //pub fn reserve(&self)
}
/*
margin
*/

pub struct UiOutput<T>
{
    value: T,
}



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
pub type RectangleUi<T = float> = Rectangle<VecUiOf<T>>;
/// A rectangle made of [`UiNumber`]s.
pub type RectUi = RectangleUi;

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
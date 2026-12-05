use super::*;

pub mod prelude {
    pub use super::{Vector, vector};
}

/// A wrapper for an array that applies binary operators component-wise.
///
/// Also supports scalar operation (e.g., `Vector<T,N> op T`).
///
/// ```rust
/// use hexga_math::prelude::*;
///
/// assert_eq!(vec2(1.0, 2.0) + Vec2::ONE, vec2(2.0, 3.0));
///
/// assert_eq!(vector3(true, false, true) & Vector3::ZERO, vector3(false, false, false));
/// ```
use hexga_math_derive::math_vec;

#[math_vec]
#[repr(C)]
pub struct Vector<T, const N: usize> {
    // Not simd because we accept everythings.
    pub(crate) array: [T; N],
}

impl<T, const N: usize> Default for Vector<T, N>
where
    T: Default,
{
    fn default() -> Self {
        Self::from_fn(|_| ___())
    }
}

pub const fn vector<T, const N: usize>(values: [T; N]) -> Vector<T, N> {
    Vector::from_array(values)
}

impl<T, const N: usize> GetPosition<T, N> for Vector<T, N>
where
    Self: Copy,
    T: Copy,
{
    fn pos(&self) -> Vector<T, N> {
        *self
    }
}
impl<T, const N: usize> SetPosition<T, N> for Vector<T, N>
where
    Self: Copy,
    T: Copy,
{
    fn set_pos(&mut self, pos: Vector<T, N>) -> bool {
        *self = pos;
        true
    }
}
impl<T, const N: usize> GetScale<T, N> for Vector<T, N>
where
    Self: Copy,
    T: Copy,
{
    fn scale(&self) -> Vector<T, N> {
        *self
    }
}
impl<T, const N: usize> SetScale<T, N> for Vector<T, N>
where
    Self: Copy,
    T: Copy,
{
    fn set_scale(&mut self, scale: Vector<T, N>) -> &mut Self {
        *self = scale;
        self
    }
}

impl<T, const N: usize> Vector<T, N> {
    /// Will always be >= 0.
    ///
    /// If any component is negative, return 0
    pub fn area(self) -> T
    where
        T: Number,
    {
        self.iter().fold(T::ONE, |a, b| a * (*b).max_partial(T::ZERO))
    }
    /// Will always be >= 0.
    ///
    /// If any component is negative, return 0
    pub fn area_usize(self) -> usize
    where
        T: Integer,
    {
        if T::PRIMITIVE_TYPE.is_integer_unsigned() {
            self.iter().map(|v| v.to_usize()).product()
        } else {
            self.iter().fold(usize::ONE, |a, b| a * (*b).max_partial(T::ZERO).to_usize())
        }
    }

    /// If any component is strictly negative, return None,
    ///
    /// If the multiplication overflow, return None
    pub fn area_usize_checked(self) -> Option<usize>
    where
        T: Integer,
    {
        let mut area = 1usize;
        for v in self.iter() {
            if T::PRIMITIVE_TYPE.is_integer_signed() && v < &T::ZERO {
                return None;
            }
            let dim: usize = v.to_usize();
            area = area.checked_mul(dim)?;
        }
        Some(area)
    }

    /// Multiply each component
    ///
    /// The result can be negative
    pub unsafe fn area_signed(self) -> T
    where
        T: Number,
    {
        self.into_iter().product()
    }

    /// True is area() > 0
    pub fn have_area(self) -> bool
    where
        T: Number,
    {
        self.area().is_not_zero()
    }
    /// True is area_usize() > 0
    pub fn have_area_usize(self) -> bool
    where
        T: Integer,
    {
        self.area_usize().is_not_zero()
    }
    /// `!self.have_area()`
    pub fn is_empty(self) -> bool
    where
        T: Number,
    {
        self.area().is_zero()
    }

    // Index :
    #[inline(always)]
    pub fn is_inside(self, size: Self) -> bool
    where
        T: Number,
    {
        self.all_with(size, |a, m| a >= T::ZERO && a < m)
    }
    #[inline(always)]
    pub fn is_outside(self, size: Self) -> bool
    where
        T: Number,
    {
        !self.is_inside(size)
    }

    #[inline(always)]
    pub fn is_inside_rect(self, area: Rectangle<T, N>) -> bool
    where
        T: Number,
    {
        area.is_inside(self)
    }

    /// `x + y + z ...`
    ///
    /// ```rust
    /// use hexga_math::prelude::*;
    /// assert_eq!(vec2i(3,4).sum_axis(), 7);
    /// ```
    pub fn sum_axis(self) -> T
    where
        T: Numeric,
    {
        self.into_iter().sum()
    }

    /// [Manhattan distance](https://en.wikipedia.org/wiki/Chebyshev_distance)
    pub fn length_tchebychev(self) -> T
    where
        T: PartialOrd + Copy,
        Self: Abs<Output = Self> + Copy
    {
        *self.abs().max_element()
    }

    /// [Manhattan distance](https://en.wikipedia.org/wiki/Taxicab_geometry)
    pub fn length_manhattan(self) -> T
    where
        T: Numeric,
        Self: Abs<Output = Self> + Copy,
    {
        self.abs().sum_axis()
    }

    /// Euclid/Manhattan (same formula) length squared
    pub fn length_squared(self) -> T
    where
        T: Numeric,
    {
        self.into_iter().map(|v| v * v).sum()
    }


    pub fn have_length(self) -> bool
    where
        T: Zero + PartialEq,
    {
        self.into_iter().any(|c| c.is_not_zero())
    }

    /// The dot product : `x1 * x2 + y1 * y2 + z1 * z2 + ...`
    pub fn dot(self, other: Self) -> T
    where
        T: Numeric,
    {
        self.array.into_iter().zip(other.array).fold(T::ZERO, |acc, (a, b)| acc + a * b)
    }

    /* // replaced by direction_to
    /// target - self
    pub fn vector_to(self, target: Self) -> Self
    where
        Self: Sub<Self, Output = Self>,
    {
        target - self
    }
     */

    /// Create a rectangle with the given size at position zero.
    pub fn to_rect(self) -> Rectangle<T, N>
    where
        Self: Zero,
    {
        Rectangle::new_sized(self)
    }
}

impl<Idx, const N: usize> Vector<Idx, N>
where
    Idx: Integer,
{
    #[inline(always)]
    pub fn to_index(self, size: Self) -> Option<usize> {
        self.is_inside(size).then(|| unsafe { self.to_index_unchecked(size) })
    }

    #[inline(always)]
    /// # Safety
    /// This function assuming that :
    /// - The size is valid : (all axis size are >= 1)
    /// - The self is valid (inside the grid : all axis are >= 0 and < current axis size )
    ///
    /// ```rust
    /// use hexga_math::prelude::*;
    /// assert_eq!(unsafe{ vec2i(0,0).to_index_unchecked(vec2i(10, 20)) }, 0);
    /// assert_eq!(unsafe{ vec2i(3,0).to_index_unchecked(vec2i(10, 20)) }, 3);
    /// assert_eq!(unsafe{ vec2i(3,1).to_index_unchecked(vec2i(10, 20)) }, 3+1*10);
    /// assert_eq!(unsafe{ vec2i(3,5).to_index_unchecked(vec2i(10, 20)) }, 3+5*10);
    /// ```
    pub unsafe fn to_index_unchecked(self, size: Self) -> usize {
        debug_assert!(size.all(|v| v >= Idx::ZERO));
        // I'm not sure if the manual unrolling is necessary
        match N {
            1 => self[0].to_usize(),
            2 => {
                let x = self[0].to_usize();
                let y = self[1].to_usize();
                let width = size[0].to_usize();
                x + y * width
            }
            3 => {
                let x = self[0].to_usize();
                let y = self[1].to_usize();
                let z = self[2].to_usize();
                let width = size[0].to_usize();
                let height = size[1].to_usize();
                x + y * width + z * width * height
            }
            _ => {
                let mut index_1d: usize = 0;
                let mut area_cumulative: usize = 1;

                for i in 0..N {
                    let current_axis_len = size[i].to_usize();
                    let current_value = self[i].to_usize();

                    index_1d += current_value * area_cumulative;
                    area_cumulative *= current_axis_len;
                }
                index_1d
            }
        }
    }

    /*
    // No unrolling:
    pub unsafe fn to_index_unchecked(self, size : Self) -> usize
    {
        debug_assert!(size.all(|v| *v >= Idx::ZERO));

        let mut index_1d : usize = 0;
        let mut area_cumulative : usize = 1;

        let mut i = 0;
        while i < N
        {
            let current_axis_len : usize = size[i].to_usize();
            let current_value    : usize = self[i].to_usize();

            index_1d        += current_value * area_cumulative;
            area_cumulative *= current_axis_len;
            i += 1;
        }
        index_1d
    }
    */

    #[inline(always)]
    pub fn from_index(index: usize, size: Self) -> Option<Self> {
        (index < size.area_usize()).then(|| unsafe { Self::from_index_unchecked(index, size) })
    }

    /// # Safety
    /// This function assuming that :
    /// - The size is valid : (all axis are >= 1)
    /// - The index is valid (inside the grid : all axis are >= 0 and < current axis size )
    ///
    /// ```rust
    /// use hexga_math::prelude::*;
    /// unsafe
    /// {
    ///     let size = vec2i(10, 20);
    ///     for point in [vec2i(0,0), vec2i(3,0), vec2i(3,1), vec2i(0,5)]
    ///     {
    ///         let index = point.to_index_unchecked(size);
    ///         let point_back = Vec2i::from_index_unchecked(index, size);
    ///         assert_eq!(point, point_back);
    ///     }
    /// }
    /// ```
    #[inline(always)]
    pub unsafe fn from_index_unchecked(index: usize, size: Self) -> Self {
        debug_assert!(size.all(|v| v >= Idx::ONE));

        let mut arr = [Idx::ZERO; N];
        match N {
            1 => arr[0] = Idx::cast_from(index),
            2 => {
                let width = size[0].to_usize();
                let y = index / width;
                let x = index - y * width;
                arr[0] = Idx::cast_from(x);
                arr[1] = Idx::cast_from(y);
            }
            3 => {
                let width = size[0].to_usize();
                let height = size[1].to_usize();
                let xy = width * height;

                let z = index / xy;
                let rem = index - z * xy;

                let y = rem / width;
                let x = rem - y * width;

                arr[0] = Idx::cast_from(x);
                arr[1] = Idx::cast_from(y);
                arr[2] = Idx::cast_from(z);
            }
            _ => {
                // No modulo
                let mut remaining = index;
                let mut strides = [1usize; N];
                for i in 1..N {
                    strides[i] = strides[i - 1] * size[i - 1].to_usize();
                }

                for i in (0..N).rev() {
                    let stride = strides[i];
                    let coord = remaining / stride;
                    arr[i] = Idx::cast_from(coord);
                    remaining -= coord * stride;
                }
            }
        }
        Self::from_array(arr)
    }

    /*
    // Same version with the modulo
    #[inline(always)]
    pub unsafe fn from_index_unchecked(index : usize, size : Self) -> Self
    {
        debug_assert!(size.all(|v| *v >= Idx::ZERO));

        let mut result = [Idx::ZERO; N];
        let mut area_cumulative = usize::ONE;

        let mut i = 0;
        while i < N
        {
            let current_axis_len = size[i].to_usize();
            result[i] = Idx::cast_from((index / area_cumulative) % current_axis_len);
            area_cumulative *= current_axis_len;
            i += 1;
        }
        Self::from_array(result)
    }
    */
}


impl<T, const N: usize> Vector<T, N>
where
    T: Float,
{
    pub fn length_euclid(self) -> T {
        self.length_squared().sqrt()
    }

    pub fn normalize_euclid(&mut self) -> &mut Self {
        *self = self.normalized();
        self
    }

    pub fn normalized_euclid(self) -> Self {
        if self.have_length() {
            self / Self::splat(self.length())
        } else {
            Self::ZERO
        }
    }
}

impl<T, const N: usize> Vector<T, N>
where
    T: ComponentLength,
{
    /// Euclidean length for float, Manhattan length for integer.
    /// Also see [`Self::length_euclid`] and [`Self::length_squared`].
    ///
    /// ```rust
    /// use hexga_math::prelude::*;
    /// assert_eq!(vec2(3., -4.).length(), 5.);
    /// assert_eq!(vec2i(3, -4).length(), 7);
    /// ```
    pub fn length(self) -> T {
        T::component_length(self.array)
    }

    /// Scales `self` to a length of one, or to zero when every component is zero.
    ///
    /// - Float: divided by its Euclidean [Self::length].
    /// - Integer: the component with the biggest absolute value set to its sign (`1` or `-1`), the others to zero.
    ///
    /// ```rust
    /// use hexga_math::prelude::*;
    /// let mut v = vec2(3., -4.);
    /// v.normalize();
    /// assert_eq!(v, vec2(0.6, -0.8));
    ///
    /// let mut v = vec2i(3, -4);
    /// v.normalize();
    /// assert_eq!(v, vec2i(0, -1));
    ///
    /// let mut v = vec2i(0, 0);
    /// v.normalize();
    /// assert_eq!(v, vec2i(0, 0));
    /// ```
    pub fn normalize(&mut self) -> &mut Self {
        *self = self.normalized();
        self
    }

    /// The vector scaled to a length of one, or zero when every component is zero.
    ///
    /// - Float: divided by its Euclidean [length](Self::length).
    /// - Integer: the component with the biggest absolute value set to its sign (`1` or `-1`), the others to zero.
    ///
    /// ```rust
    /// use hexga_math::prelude::*;
    /// assert_eq!(vec2(3., -4.).normalized(), vec2(0.6, -0.8));
    /// assert_eq!(vec2i(3, -4).normalized(), vec2i(0, -1));
    /// assert_eq!(vec2i(0, 0).normalized(), vec2i(0, 0));
    /// ```
    pub fn normalized(self) -> Self {
        Self::from_array(T::component_normalized(self.array))
    }
}

impl<T, const N: usize> Vector<T, N>
where
    T: Float,
{

    /// set the angle of the `(x, y)` axis
    pub fn set_angle(&mut self, angle: AngleOf<T>) -> &mut Self
    where
        Self: HaveY<T>,
    {
        let a = angle.to_vector2(self.length());
        self.set_x(a.x);
        self.set_y(a.y);
        self
    }

    /// Using the `(x, y)` axis
    pub fn angle(self) -> AngleOf<T>
    where
        Self: HaveY<T>,
    {
        AngleOf::from_radian(self.y().atan2(self.x()))
    }

    pub fn set_length(&mut self, length: T) {
        *self = self.normalized() * Self::splat(length);
    }
    pub fn with_length(mut self, length: T) -> Self {
        self.set_length(length);
        self
    }

    pub fn direction_to_limited_by_length(self, target: Self, distance: T) -> Self
    where
        T: PartialOrd,
    {
        let dif = self.direction_to(&target);
        if dif.is_zero() {
            return Self::ZERO;
        };

        let min_dist = distance.min_partial(dif.length());
        dif.with_length(min_dist)
    }

    /// return a bool to know if the point reached the destination
    pub fn move_to(&mut self, target: Self, distance: T) -> bool
    where
        T: PartialOrd,
        Self: AddAssign<Self>,
    {
        if self.distance_to(&target) <= distance {
            *self = target;
            return true;
        }
        let add = self.direction_to_limited_by_length(target, distance);
        *self += add;
        add.is_zero()
    }
}

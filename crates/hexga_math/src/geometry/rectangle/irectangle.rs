use super::*;

/// A rectangle of size one centered around the origin, spanning `-0.5..0.5` on every axis.
pub trait CenteredSizeOne {
    /// Bounds from `-0.5` to `0.5` on every axis.
    const CENTERED_UNIT: Self;
}

/// A rectangle of size two centered around the origin, spanning `-1..1` on every axis.
pub trait RectangleNDC {
    /// Bounds from `-1` to `1` on every axis.
    const NDC: Self;
}

/// The usual sizes of a screen, in units, from the origin. Ex: `Draw.focus(Rect2::ASPECT_16_9)`.
pub trait RectangleAspect {
    /// Square: from `(0, 0)` to `(1, 1)`.
    const ASPECT_1_1: Self;
    /// Landscape: from `(0, 0)` to `(4, 3)`.
    const ASPECT_4_3: Self;
    /// Portrait: from `(0, 0)` to `(3, 4)`.
    const ASPECT_3_4: Self;
    /// Landscape: from `(0, 0)` to `(16, 9)`.
    const ASPECT_16_9: Self;
    /// Portrait: from `(0, 0)` to `(9, 16)`.
    const ASPECT_9_16: Self;
    /// Landscape: from `(0, 0)` to `(21, 9)`.
    const ASPECT_21_9: Self;
    /// Portrait: from `(0, 0)` to `(9, 21)`.
    const ASPECT_9_21: Self;
    /// Landscape: from `(0, 0)` to `(2, 1)`.
    const ASPECT_2_1: Self;
    /// Portrait: from `(0, 0)` to `(1, 2)`.
    const ASPECT_1_2: Self;
    /// Landscape: from `(0, 0)` to `(9, 5)`.
    const ASPECT_9_5: Self;
    /// Portrait: from `(0, 0)` to `(5, 9)`.
    const ASPECT_5_9: Self;
}


pub trait IsInside<Rhs>
{
    fn is_inside(&self, rhs: Rhs) -> bool;
    fn is_inside_exclusive(&self, rhs: Rhs) -> bool;
}

/// Methods shared by every rectangle representation ([`Rect`] stored as `pos` + `size`, [`MinMax`] stored as its corners).
///
/// Every point/edge query uses the coordinates of the corners ([`GetRectangle::min_corner`], [`GetRectangle::max_corner`]).
pub trait IRectangle<T, const N: usize>:
    GetRectangle<T, N>
    + SetRectangle<T, N>
    + Default
    + From<Rect<T, N>>
    + From<MinMax<T, N>>
    + From<(Vector<T,N>,Vector<T,N>)>
    + From<[Vector<T,N>;2]>
    + Into<(Vector<T,N>,Vector<T,N>)>
    + Into<[Vector<T,N>;2]>
    + Zero 
    + SizedOne
    + IsInside<Vector<T,N>>
    + IsInside<Rect<T,N>>
    + IsInside<MinMax<T,N>>
    + IsInside<Self>
where
    T: Number,
{
    #[inline]
    fn new_sized(size: Vector<T, N>) -> Self
    where
        T: Zero,
    {
        Self::from_min_max(zero(), size)
    }

    /// Builds the rectangle going from `start_pos` to `end_pos`, collapsing reversed axes to a size of zero.
    #[inline]
    fn from_pos_to_pos(start_pos: Vector<T, N>, end_pos: Vector<T, N>) -> Self {
        Self::from_min_max(start_pos, end_pos)
    }

    /// Builds a rectangle from its corners, collapsing reversed axes to zero width.
    fn from_min_max(min: Vector<T, N>, max: Vector<T, N>) -> Self;

    /// Builds the smallest rectangle containing two opposite corners, given in any order.
    #[inline]
    fn from_corners(a: Vector<T, N>, b: Vector<T, N>) -> Self {
        Self::from_min_max(a.min(b), a.max(b))
    }

    #[inline]
    fn intersect_or_empty(self, other: Self) -> Self {
        Self::from_min_max(self.min_corner().max(other.min_corner()), self.max_corner().min(other.max_corner()))
    }

    /// Returns the intersection if it has positive size on every axis.
    #[inline]
    fn intersect(self, other: Self) -> Option<Self> {
        let intersection = self.intersect_or_empty(other);
        if intersection.is_empty() { None } else { Some(intersection) }
    }

    #[inline]
    fn new_centered(pos_middle: Vector<T, N>, size: Vector<T, N>) -> Self {
        Self::from(Rect::new(pos_middle - size / Vector::<T, N>::two(), size))
    }
    #[inline]
    fn new_with_center(bottom_left: Vector<T, N>, size: Vector<T, N>, center_coef: Vector<T, N>) -> Self {
        Self::from(Rect::new(bottom_left - center_coef * size, size))
    }

    #[inline]
    fn clamp_unchecked(&self, coef: Vector<T, N>) -> Vector<T, N> {
        self.begin() + self.size() * coef
    }
    #[inline]
    fn clamp(&self, point: Vector<T, N>) -> Vector<T, N>
    where
        Vector<T, N>: Clamp,
    {
        point.clamp(self.min_corner(), self.max_corner())
    }

    #[inline]
    fn center(&self) -> Vector<T, N> {
        self.begin() + self.size().map(|axis| axis.take_half())
    }

    #[inline]
    fn is_empty(&self) -> bool {
        self.size().is_empty()
    }


    /// Check if a position is inside the rectangle, both corners included.
    /// Don't work for indexing
    #[inline]
    fn is_point_inside(&self, pos: Vector<T, N>) -> bool {
        self.begin().all_with(pos, |min, pos| pos >= min) && self.end().all_with(pos, |max, pos| pos <= max)
    }

    #[inline]
    fn is_rect_inside(&self, rect: impl IRectangle<T, N>) -> bool {
        self.is_inside(rect.begin()) && self.is_point_inside(rect.end())
    }

    /// Moves each side outward by `margin` along every axis.
    /// A negative margin shrinks the rectangle without clamping its size.
    #[inline]
    fn expand(self, margin: T) -> Self {
        let margin = Vector::splat(margin);
        Self::from(MinMax::new(self.min_corner() - margin, self.max_corner() + margin))
    }

    /// Shrinks the rectangle by `margin_start` at its start and `margin_end` at its end, without any check.
    /// Negative margins grow it.
    #[inline]
    fn crop_margin_unchecked(self, margin_start: Vector<T, N>, margin_end: Vector<T, N>) -> Self {
        Self::from(MinMax::new(self.min_corner() + margin_start, self.max_corner() - margin_end))
    }

    /// Shrinks the rectangle by `margin` on every side, keeping it centered.
    /// A margin bigger than half the size collapses that axis at the center, and a negative margin is ignored:
    /// the result always stays inside `self`.
    ///
    /// See [`Self::crop_margins_intersect`] for a different margin at the start and at the end.
    #[inline]
    fn crop_margin_intersect(self, margin: Vector<T, N>) -> Self {
        let margin = margin.max(zero()).min(self.size().map(|axis| axis.take_half()));
        self.crop_margin_unchecked(margin, margin)
    }

    /// Shrinks the rectangle by `margin_start` at its start and `margin_end` at its end.
    /// The result always stays inside `self`.
    ///
    /// See [`Self::crop_margin_intersect`] for the same margin on every side.
    #[inline]
    fn crop_margins_intersect(self, margin_start: Vector<T, N>, margin_end: Vector<T, N>) -> Self {
        let cropped = Self::from(MinMax::new(self.min_corner() + margin_start, self.max_corner() - margin_end));
        self.intersect_or_empty(cropped)
    }

    /// The center of the coordinate, whatever the dimension
    #[inline]
    fn middle(&self) -> Vector<T, N> {
        self.center()
    }

    #[inline]
    fn middle_right(&self) -> Vector<T, N>
    where
        Vector<T, N>: HaveX<T>,
    {
        self.middle().with_x(self.right_value())
    }
    #[inline]
    fn middle_left(&self) -> Vector<T, N>
    where
        Vector<T, N>: HaveX<T>,
    {
        self.middle().with_x(self.left_value())
    }

    #[inline]
    fn middle_up(&self) -> Vector<T, N>
    where
        Vector<T, N>: HaveY<T>,
    {
        self.middle().with_y(self.up_value())
    }
    #[inline]
    fn middle_down(&self) -> Vector<T, N>
    where
        Vector<T, N>: HaveY<T>,
    {
        self.middle().with_y(self.down_value())
    }

    #[inline]
    fn middle_forward(&self) -> Vector<T, N>
    where
        Vector<T, N>: HaveZ<T>,
    {
        self.middle().with_z(self.forward_value())
    }
    #[inline]
    fn middle_backward(&self) -> Vector<T, N>
    where
        Vector<T, N>: HaveZ<T>,
    {
        self.middle().with_z(self.backward_value())
    }

    #[inline]
    fn middle_ana(&self) -> Vector<T, N>
    where
        Vector<T, N>: HaveW<T>,
    {
        self.middle().with_w(self.ana_value())
    }
    #[inline]
    fn middle_kata(&self) -> Vector<T, N>
    where
        Vector<T, N>: HaveW<T>,
    {
        self.middle().with_w(self.kata_value())
    }

    #[inline]
    fn right_value(&self) -> T
    where
        Vector<T, N>: HaveX<T>,
    {
        self.max_corner().x()
    }
    #[inline]
    fn left_value(&self) -> T
    where
        Vector<T, N>: HaveX<T>,
    {
        self.min_corner().x()
    }

    #[inline]
    fn up_value(&self) -> T
    where
        Vector<T, N>: HaveY<T>,
    {
        self.max_corner().y()
    }
    #[inline]
    fn down_value(&self) -> T
    where
        Vector<T, N>: HaveY<T>,
    {
        self.min_corner().y()
    }

    /// Same as up_value()
    #[inline]
    fn top_value(&self) -> T
    where
        Vector<T, N>: HaveY<T>,
    {
        self.up_value()
    }
    /// Same as down_value()
    #[inline]
    fn bottom_value(&self) -> T
    where
        Vector<T, N>: HaveY<T>,
    {
        self.down_value()
    }

    #[inline]
    fn forward_value(&self) -> T
    where
        Vector<T, N>: HaveZ<T>,
    {
        self.max_corner().z()
    }
    #[inline]
    fn backward_value(&self) -> T
    where
        Vector<T, N>: HaveZ<T>,
    {
        self.min_corner().z()
    }

    #[inline]
    fn ana_value(&self) -> T
    where
        Vector<T, N>: HaveW<T>,
    {
        self.max_corner().w()
    }
    #[inline]
    fn kata_value(&self) -> T
    where
        Vector<T, N>: HaveW<T>,
    {
        self.min_corner().w()
    }

    // 2D corners: the other axes (if any) stay on the min corner.

    #[inline]
    fn down_left(&self) -> Vector<T, N>
    where
        Vector<T, N>: HaveX<T> + HaveY<T>,
    {
        self.min_corner()
    }
    #[inline]
    fn down_right(&self) -> Vector<T, N>
    where
        Vector<T, N>: HaveX<T> + HaveY<T>,
    {
        self.min_corner().with_x(self.right_value())
    }

    /// Same as down_left()
    #[inline]
    fn bottom_left(&self) -> Vector<T, N>
    where
        Vector<T, N>: HaveX<T> + HaveY<T>,
    {
        self.down_left()
    }
    /// Same as down_right()
    #[inline]
    fn bottom_right(&self) -> Vector<T, N>
    where
        Vector<T, N>: HaveX<T> + HaveY<T>,
    {
        self.down_right()
    }

    #[inline]
    fn up_right(&self) -> Vector<T, N>
    where
        Vector<T, N>: HaveX<T> + HaveY<T>,
    {
        self.min_corner().with_x(self.right_value()).with_y(self.up_value())
    }
    #[inline]
    fn up_left(&self) -> Vector<T, N>
    where
        Vector<T, N>: HaveX<T> + HaveY<T>,
    {
        self.min_corner().with_y(self.up_value())
    }

    /// Same as up_right()
    #[inline]
    fn top_right(&self) -> Vector<T, N>
    where
        Vector<T, N>: HaveX<T> + HaveY<T>,
    {
        self.up_right()
    }
    /// Same as up_left()
    #[inline]
    fn top_left(&self) -> Vector<T, N>
    where
        Vector<T, N>: HaveX<T> + HaveY<T>,
    {
        self.up_left()
    }
}



macro_rules! impl_is_inside {
    ($rect:ty) => {
        impl<T: Number, const N: usize> IsInside<Vector<T, N>> for $rect {
            /// Check if a position is inside the rectangle (`begin` included, `end` excluded).
            /// Also work for indexing
            ///
            /// ```
            /// use hexga_math::prelude::*;
            ///
            /// // inside :
            /// assert!(rect2i(0, 0, 2, 2).is_inside(vec2i(1, 1)));
            /// assert!(rect2i(0, 0, 2, 2).is_inside(vec2i(0, 0)));
            ///
            ///
            /// // not inside :
            /// assert!(!rect2i(0, 0, 2, 2).is_inside(vec2i(2, 0)));
            /// assert!(!rect2i(0, 0, 2, 2).is_inside(vec2i(0, 2)));
            /// assert!(!rect2i(0, 0, 2, 2).is_inside(vec2i(2, 2)));
            ///
            /// assert!(!rect2i(0, 0, 2, 2).is_inside(vec2i( 3,   3)));
            /// assert!(!rect2i(0, 0, 2, 2).is_inside(vec2i(-1,  -1)));
            /// assert!(!rect2i(0, 0, 2, 2).is_inside(vec2i( 1,  10)));
            /// assert!(!rect2i(0, 0, 2, 2).is_inside(vec2i( 1, -10)));
            /// assert!(!rect2i(0, 0, 2, 2).is_inside(vec2i(-10,  1)));
            /// assert!(!rect2i(0, 0, 2, 2).is_inside(vec2i( 10,  1)));
            /// ```
            #[inline]
            fn is_inside(&self, point: Vector<T, N>) -> bool {
                self.begin().all_with(point, |min, point| point >= min)
                    && self.end().all_with(point, |max, point| point < max)
            }

            /// Both corners excluded.
            #[inline]
            fn is_inside_exclusive(&self, point: Vector<T, N>) -> bool {
                self.begin().all_with(point, |min, point| point > min)
                    && self.end().all_with(point, |max, point| point < max)
            }
        }

        impl<T: Number, const N: usize> IsInside<Rect<T, N>> for $rect {
            #[inline]
            fn is_inside(&self, other: Rect<T, N>) -> bool {
                self.is_rect_inside(other)
            }

            #[inline]
            fn is_inside_exclusive(&self, other: Rect<T, N>) -> bool {
                self.is_inside(other.begin()) && self.is_inside(other.end())
            }
        }

        impl<T: Number, const N: usize> IsInside<MinMax<T, N>> for $rect {
            #[inline]
            fn is_inside(&self, other: MinMax<T, N>) -> bool {
                self.is_rect_inside(other)
            }

            #[inline]
            fn is_inside_exclusive(&self, other: MinMax<T, N>) -> bool {
                self.is_inside(other.begin()) && self.is_inside(other.end())
            }
        }
    };
}
impl_is_inside!(Rect<T, N>);
impl_is_inside!(MinMax<T, N>);



/// Crop a selection to a sub selection, where the sub selection is contained in the selection.
///
/// `subrect` is in the coordinates of [`GetRectangle::rect`]: relative to the view for a grid view (its `pos` is zero).
///
/// Implemented for every [`GetRectangle`] + [`SetRectangle`]: cropping sets the rectangle to a sub rectangle of it,
/// through [`SetRectangle::set_rect_cropped`].
pub trait Crop<T, const N: usize>: GetRectangle<T, N> + SetRectangle<T, N> + Sized
where
    T: Number,
{
    /// Crop the current rectangle to the given sub rectangle.
    ///
    /// The sub rectangle will always be inside the current rectangle.
    /// If the sub rectangle is outside or partially outside the current view, it will be intersected with the current rectangle.
    #[inline]
    fn crop(&mut self, subrect: Rect<T, N>) {
        let current = self.rect();
        unsafe { self.set_rect_cropped(current, subrect) }
    }

    /// The same cropped to the given sub rectangle, see [`Self::crop`]: `view.cropped(area).to_grid()`.
    #[inline]
    fn cropped(mut self, subrect: Rect<T, N>) -> Self {
        self.crop(subrect);
        self
    }

    /// Crop the current rectangle to the given sub rectangle.
    ///
    /// The sub rectangle need to be inside the current rectangle.
    ///
    /// # Safety
    ///
    /// `subrect` must be inside [`GetRectangle::rect`] (see [`SetRectangle::set_rect_unchecked`]).
    #[inline]
    unsafe fn crop_unchecked(&mut self, subrect: Rect<T, N>) {
        let current = self.rect();
        unsafe { self.set_rect_cropped(current, subrect) }
    }

    /// Crop the current rectangle to the given sub rectangle.
    ///
    /// The sub rectangle must be inside the current rectangle, otherwise it return an [`Err`] with `self` unchanged.
    #[inline]
    fn try_crop(mut self, subrect: Rect<T, N>) -> Result<Self, Self>
    {
        if self.rect().is_rect_inside(subrect)
        {
            unsafe { self.crop_unchecked(subrect) };
            Ok(self)
        }
        else
        {
            Err(self)
        }
    }

    /// Crop the current rectangle to the given sub rectangle.
    ///
    /// Panics if the sub rectangle is not inside the current rectangle.
    #[track_caller]
    #[inline]
    fn crop_or_panic(&mut self, subrect: Rect<T, N>) {
        assert!(self.rect().is_rect_inside(subrect), "invalid subrect");
        unsafe { self.crop_unchecked(subrect) }
    }


    /*
    #[inline]
    fn crop_margin(self, margin_start: Vector<T, N>, margin_end: Vector<T, N>) -> Option<Self> {
        if margin_start.any(|a| a < zero()) || margin_end.any(|a| a < zero()) {
            return None;
        }

        let mut subrect = self.rect();

        let removed_size = margin_start + margin_end;
        if removed_size.any_with(subrect.size(), |a, b| a > b) {
            return None;
        }

        subrect.pos += margin_start;
        subrect.size -= removed_size;

        Some(self.crop_or_panic(subrect))
    }

    #[inline]
    unsafe fn crop_margin_unchecked(self, margin_start: Vector<T, N>, margin_end: Vector<T, N>) -> Self {
        let mut subrect = self.rect();
        subrect.pos += margin_start;
        subrect.size -= margin_start + margin_end;
        unsafe { self.crop_unchecked(subrect) }
    }

    /// Crop self by adding a margin to the start and the end of the current rectangle size.
    ///
    /// The sub self will always be inside the self.
    #[inline]
    fn crop_margins_intersect(self, margin_start: Vector<T, N>, margin_end: Vector<T, N>) -> Self {
        let size = self.size() - margin_start - margin_end;
        self.crop(Rect::new(margin_start, size))
    }
    */
}

impl<S, T, const N: usize> Crop<T, N> for S
where
    S: GetRectangle<T, N> + SetRectangle<T, N>,
    T: Number,
{
}


#[cfg(test)]
mod rect_crop_test {
    use crate::prelude::*;

    #[test]
    fn crop_margin_unchecked() {
        {
            assert_eq!(rect2i(5, 5, 10, 10).crop_margin_unchecked(2.splat2(), 2.splat2()), rect2i(7, 7, 6, 6));
            assert_eq!(rect2i(5, 5, 10, 10).crop_margin_unchecked(-1.splat2(), zero()), rect2i(4, 4, 11, 11));
        }
    }

    #[test]
    fn crop_margins_intersect() {
        assert_eq!(rect2i(5, 5, 10, 10).crop_margins_intersect(2.splat2(), 2.splat2()), rect2i(7, 7, 6, 6));
        assert_eq!(rect2i(5, 5, 10, 10).crop_margins_intersect(-1.splat2(), zero()), rect2i(5, 5, 10, 10));
    }

    #[test]
    fn crop_margin_intersect() {
        assert_eq!(rect2i(5, 5, 10, 10).crop_margin_intersect(2.splat2()), rect2i(7, 7, 6, 6));
        assert_eq!(rect2i(5, 5, 10, 10).crop_margin_intersect(-1.splat2()), rect2i(5, 5, 10, 10));
        assert_eq!(rect2(0., 0., 10., 4.).crop_margin_intersect(vec2(1., 1.)), rect2(1., 1., 8., 2.));
        // Too big: collapses at the center
        assert_eq!(rect2(0., 0., 2., 2.).crop_margin_intersect(vec2(3., 0.)), rect2(1., 0., 0., 2.));
        // Unsigned: no overflow
        assert_eq!(Rect2u::new(Vec2u::new(0, 0), Vec2u::new(4, 4)).crop_margin_intersect(Vec2u::new(10, 1)), Rect2u::new(Vec2u::new(2, 1), Vec2u::new(0, 2)));
    }
}


pub trait GetSize<T, const N: usize>
where
    T: Number,
{
    fn size(&self) -> Vector<T, N>;

    #[inline(always)]
    fn size_x(&self) -> T
    where
        Vector<T, N>: HaveX<T>,
    {
        self.size().x()
    }
    #[inline(always)]
    fn size_y(&self) -> T
    where
        Vector<T, N>: HaveY<T>,
    {
        self.size().y()
    }
    #[inline(always)]
    fn size_z(&self) -> T
    where
        Vector<T, N>: HaveZ<T>,
    {
        self.size().z()
    }
    #[inline(always)]
    fn size_w(&self) -> T
    where
        Vector<T, N>: HaveW<T>,
    {
        self.size().w()
    }

    /// Same as `.size_x()`
    #[inline(always)]
    fn width(&self) -> T
    where
        Vector<T, N>: HaveX<T>,
    {
        self.size_x()
    }
    /// Same as `.size_y()`
    #[inline(always)]
    fn height(&self) -> T
    where
        Vector<T, N>: HaveY<T>,
    {
        self.size_y()
    }
    /// Same as `.size_z()`
    #[inline(always)]
    fn depth(&self) -> T
    where
        Vector<T, N>: HaveZ<T>,
    {
        self.size_z()
    }

    #[inline(always)]
    fn area(&self) -> T {
        self.size().area()
    }
    #[inline(always)]
    fn area_usize(&self) -> usize
    where
        T: Integer,
    {
        self.size().area_usize()
    }
}

impl<S, T, const N: usize> GetRectangle<T, N> for S
where
    S: GetPosition<T, N> + GetSize<T, N>,
    T: Number,
{
}

pub trait GetRectangle<T, const N: usize>: GetPosition<T, N> + GetSize<T, N>
where
    T: Number,
{
    #[inline(always)]
    fn is_outside(&self, pos: Vector<T, N>) -> bool {
        pos.is_outside(self.size())
    }

    #[inline(always)]
    fn begin(&self) -> Vector<T, N> {
        self.pos()
    }
    #[inline(always)]
    fn end(&self) -> Vector<T, N> {
        self.pos() + self.size()
    }

    /// same as `.begin()`
    #[inline(always)]
    fn min_corner(&self) -> Vector<T, N> {
        self.begin()
    }
    /// same as `.end()`
    #[inline(always)]
    fn max_corner(&self) -> Vector<T, N> {
        self.end()
    }

    #[inline(always)]
    fn rect(&self) -> Rect<T, N> {
        Rect::new(self.begin(), self.size())
    }

    fn iter_x(&self) -> Range<T>
    where
        Vector<T, N>: HaveX<T>,
        Range<T>: IntoIterator,
    {
        self.min_corner().x()..self.max_corner().x()
    }
    fn iter_y(&self) -> Range<T>
    where
        Vector<T, N>: HaveY<T>,
        Range<T>: IntoIterator,
    {
        self.min_corner().y()..self.max_corner().y()
    }
    fn iter_z(&self) -> Range<T>
    where
        Vector<T, N>: HaveZ<T>,
        Range<T>: IntoIterator,
    {
        self.min_corner().z()..self.max_corner().z()
    }
    fn iter_w(&self) -> Range<T>
    where
        Vector<T, N>: HaveW<T>,
        Range<T>: IntoIterator,
    {
        self.min_corner().w()..self.max_corner().w()
    }

    #[inline(always)]
    fn is_inside_x(&self, x: T) -> bool
    where
        Vector<T, N>: HaveX<T>,
    {
        x >= self.min_corner().x() && x < self.max_corner().x()
    }
    #[inline(always)]
    fn is_inside_y(&self, y: T) -> bool
    where
        Vector<T, N>: HaveY<T>,
    {
        y >= self.min_corner().y() && y < self.max_corner().y()
    }
    #[inline(always)]
    fn is_inside_z(&self, z: T) -> bool
    where
        Vector<T, N>: HaveZ<T>,
    {
        z >= self.min_corner().z() && z < self.max_corner().z()
    }
    #[inline(always)]
    fn is_inside_w(&self, w: T) -> bool
    where
        Vector<T, N>: HaveW<T>,
    {
        w >= self.min_corner().w() && w < self.max_corner().w()
    }

    #[inline(always)]
    fn is_outside_x(&self, x: T) -> bool
    where
        Vector<T, N>: HaveX<T>,
    {
        !self.is_inside_x(x)
    }
    #[inline(always)]
    fn is_outside_y(&self, y: T) -> bool
    where
        Vector<T, N>: HaveY<T>,
    {
        !self.is_inside_y(y)
    }
    #[inline(always)]
    fn is_outside_z(&self, z: T) -> bool
    where
        Vector<T, N>: HaveZ<T>,
    {
        !self.is_inside_z(z)
    }
    #[inline(always)]
    fn is_outside_w(&self, w: T) -> bool
    where
        Vector<T, N>: HaveW<T>,
    {
        !self.is_inside_w(w)
    }
}

/// Changes the size of something.
///
/// Not every size can be applied (a grid view can not grow past its grid...).
/// The `set_size*` methods return `false` when the size was refused, and the `with_size*` methods ignore it.
pub trait SetSize<T, const N: usize>
where
    T: Number,
{
    /// Changes the size.
    ///
    /// Returns `false` if this size can not be applied: `self` is then left as it was.
    fn set_size(&mut self, size: Vector<T, N>) -> bool;
    /// Same as [`Self::set_size`].
    #[inline(always)]
    fn resize(&mut self, size: Vector<T, N>) -> bool {
        self.set_size(size)
    }

    /// Changes the size on the x axis only, see [`Self::set_size`].
    fn set_size_x(&mut self, x: T) -> bool
    where
        Self: GetSize<T, N>,
        Vector<T, N>: HaveX<T>,
    {
        let mut p = self.size();
        p.set_x(x);
        self.set_size(p)
    }
    /// Changes the size on the y axis only, see [`Self::set_size`].
    #[inline(always)]
    fn set_size_y(&mut self, y: T) -> bool
    where
        Self: GetSize<T, N>,
        Vector<T, N>: HaveY<T>,
    {
        let mut p = self.size();
        p.set_y(y);
        self.set_size(p)
    }
    /// Changes the size on the z axis only, see [`Self::set_size`].
    #[inline(always)]
    fn set_size_z(&mut self, z: T) -> bool
    where
        Self: GetSize<T, N>,
        Vector<T, N>: HaveZ<T>,
    {
        let mut p = self.size();
        p.set_z(z);
        self.set_size(p)
    }
    /// Changes the size on the w axis only, see [`Self::set_size`].
    #[inline(always)]
    fn set_size_w(&mut self, w: T) -> bool
    where
        Self: GetSize<T, N>,
        Vector<T, N>: HaveW<T>,
    {
        let mut p = self.size();
        p.set_w(w);
        self.set_size(p)
    }

    /// Builder version of [`Self::set_size`].
    ///
    /// If the size is refused, `self` is returned as it was, without any error:
    /// use [`Self::set_size`] to know if it was applied.
    #[inline(always)]
    fn with_size(mut self, size: Vector<T, N>) -> Self
    where
        Self: Sized,
    {
        self.set_size(size);
        self
    }
    /// Builder version of [`Self::set_size_x`].
    ///
    /// If the size is refused, `self` is returned as it was, without any error:
    /// use [`Self::set_size_x`] to know if it was applied.
    #[inline(always)]
    fn with_size_x(mut self, x: T) -> Self
    where
        Self: GetSize<T, N> + Sized,
        Vector<T, N>: HaveX<T>,
    {
        self.set_size_x(x);
        self
    }
    /// Builder version of [`Self::set_size_y`].
    ///
    /// If the size is refused, `self` is returned as it was, without any error:
    /// use [`Self::set_size_y`] to know if it was applied.
    #[inline(always)]
    fn with_size_y(mut self, y: T) -> Self
    where
        Self: GetSize<T, N> + Sized,
        Vector<T, N>: HaveY<T>,
    {
        self.set_size_y(y);
        self
    }
    /// Builder version of [`Self::set_size_z`].
    ///
    /// If the size is refused, `self` is returned as it was, without any error:
    /// use [`Self::set_size_z`] to know if it was applied.
    #[inline(always)]
    fn with_size_z(mut self, z: T) -> Self
    where
        Self: GetSize<T, N> + Sized,
        Vector<T, N>: HaveZ<T>,
    {
        self.set_size_z(z);
        self
    }
    /// Builder version of [`Self::set_size_w`].
    ///
    /// If the size is refused, `self` is returned as it was, without any error:
    /// use [`Self::set_size_w`] to know if it was applied.
    #[inline(always)]
    fn with_size_w(mut self, w: T) -> Self
    where
        Self: GetSize<T, N> + Sized,
        Vector<T, N>: HaveW<T>,
    {
        self.set_size_w(w);
        self
    }
}
/// Changes the position and the size of something at once.
pub trait SetRectangle<T, const N: usize>: /*GetRectangle<T, N> +*/ SetPosition<T, N> + SetSize<T, N>
where
    T: Number,
{
    /// Changes the position and the size.
    ///
    /// `rect` is in the coordinates of [`GetRectangle::rect`].
    /// Returns `false` if this rectangle can not be applied: `self` is then left as it was.
    fn set_rect(&mut self, rect: Rect<T, N>) -> bool;
    /// Changes the position and the size, without checking that `rect` can be applied.
    ///
    /// # Safety
    ///
    /// `rect` must be a rectangle that [`Self::set_rect`] would accept.
    unsafe fn set_rect_unchecked(&mut self, rect: Rect<T, N>) { self.set_rect(rect); }

    /// Crops the rectangle `current` to `subrect`: called by [`Crop::crop`] and [`Crop::crop_unchecked`].
    ///
    /// Sets the intersection of both by default. Override it when the intersection alone isn't enough to know what is
    /// left: with closed intervals (a spatial, where touching counts), a `subrect` outside of `current` and one touching
    /// it can give the same intersection of size zero, but only the second one still touches something.
    ///
    /// # Safety
    ///
    /// `current` must be [`GetRectangle::rect`].
    unsafe fn set_rect_cropped(&mut self, current: Rect<T, N>, subrect: Rect<T, N>) {
        unsafe { self.set_rect_unchecked(current.intersect_or_empty(subrect)) }
    }
}



/// Splits into equal parts along one axis. Each part is a copy of `self` with its rectangle set: other fields (like a depth) are kept.
pub trait RectangleSplit<U, const N: usize>: GetRectangle<U, N> + SetRectangle<U, N> + Copy
where
    U: Unit + Number,
{

    /// Splits along `axis` into `nb` equal parts. Each cut is computed from its index, so the parts never drift
    /// and the last one ends exactly at the end of `self`, even when `nb` does not divide the size.
    fn split_axis(self, nb: U, axis: usize) -> impl Iterator<Item = Self> {
        let rect = self.rect();
        let begin = rect.pos[axis];
        let size = rect.size[axis];
        let end = begin + size;

        // Multiplies before dividing, so integers are exact. Cut `nb` is `end`.
        let cut = move |i: U| {
            if i == nb { end } else { begin + (size * i.inner_value()) / nb.inner_value() }
        };

        // Post-step gives the current index before moving: the part indices `0..nb`.
        (U::ZERO..nb).into_iter_post_step_by_one().map(move |i| {
            let mut r = rect;
            let x0 = cut(i);
            r.pos[axis] = x0;
            r.size[axis] = cut(i + U::ONE) - x0;
            let mut part = self;
            // A part is inside `self`: it can always be applied
            let applied = part.set_rect(r);
            debug_assert!(applied);
            part
        })
    }

    fn split_x(self, nb: U) -> impl Iterator<Item = Self>
    where
        Vector<U, N>: HaveX<U>,
    {
        self.split_axis(nb, Vector::<U, N>::X_INDEX)
    }
    fn split_y(self, nb: U) -> impl Iterator<Item = Self>
    where
        Vector<U, N>: HaveY<U>,
    {
        self.split_axis(nb, Vector::<U, N>::Y_INDEX)
    }
    fn split_z(self, nb: U) -> impl Iterator<Item = Self>
    where
        Vector<U, N>: HaveZ<U>,
    {
        self.split_axis(nb, Vector::<U, N>::Z_INDEX)
    }
    fn split_w(self, nb: U) -> impl Iterator<Item = Self>
    where
        Vector<U, N>: HaveW<U>,
    {
        self.split_axis(nb, Vector::<U, N>::W_INDEX)
    }

    fn split_min(self, nb: U) -> impl Iterator<Item = Self> {
        self.split_axis(nb, self.size().min_element_idx())
    }
    fn split_max(self, nb: U) -> impl Iterator<Item = Self> {
        self.split_axis(nb, self.size().max_element_idx())
    }
}

impl<U, const N: usize> RectangleSplit<U, N> for Rect<U, N> where U: Unit + Number {}
impl<U, const N: usize> RectangleSplit<U, N> for MinMax<U, N> where U: Unit + Number {}
#[cfg(test)]
mod rect_split_test {
    use crate::prelude::*;

    #[test]
    fn split_even_float() {
        let parts: Vec<_> = rect2(0., 0., 10., 4.).split_x(2.).collect();
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0], rect2(0., 0., 5., 4.));
        assert_eq!(parts[1], rect2(5., 0., 5., 4.));
    }

    #[test]
    fn split_int_does_not_drop_the_end() {
        // 10 / 3: the parts are 3, 3, 4 and the last one still ends at 10
        let parts: Vec<_> = rect2i(0, 0, 10, 1).split_x(3).collect();
        let xs: Vec<_> = parts.iter().map(|r| (r.pos.x, r.size.x)).collect();
        assert_eq!(xs, vec![(0, 3), (3, 3), (6, 4)]);
    }

    #[test]
    fn split_starts_at_begin_not_zero() {
        let parts: Vec<_> = rect2i(5, 0, 6, 1).split_x(2).collect();
        let xs: Vec<_> = parts.iter().map(|r| (r.pos.x, r.size.x)).collect();
        assert_eq!(xs, vec![(5, 3), (8, 3)]);
    }

    #[test]
    fn split_zero_parts_is_empty() {
        assert_eq!(rect2(0., 0., 10., 4.).split_x(0.).count(), 0);
    }
}

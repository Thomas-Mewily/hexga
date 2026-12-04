use super::*;

pub type Rectangle<T, const N: usize> = RectangleOf<Vector<T, N>>;

/// A `N` dimension rectangle
///
#[math_vec]
#[repr(C)]
pub struct RectangleOf<T> {
    pub pos: T,
    pub size: T,
}

impl<T> Default for RectangleOf<T>
where
    T: Number,
{
    fn default() -> Self {
        Self::SIZED_ONE
    }
}

impl<T> RectangleOf<T>
where
    T: Number,
{
    pub const SIZED_ONE: Self = Self::new_sized(T::ONE);
}

impl<T> From<(T, T)> for RectangleOf<T> {
    fn from(value: (T, T)) -> Self {
        Self::new(value.0, value.1)
    }
}

impl<T> From<RectangleOf<T>> for (T, T) {
    fn from(value: RectangleOf<T>) -> Self {
        (value.pos, value.size)
    }
}

// 2D :
impl<T> Rectangle<T, 2>
where
    T: Number,
{
    pub fn down_left(&self) -> Vector<T, 2> {
        self.pos
    }
    pub fn down_right(&self) -> Vector<T, 2>
    where
        T: One + Mul<T, Output = T> + Add<T, Output = T>,
    {
        self.pos + self.size * Vector::<T, 2>::X
    }

    /// Same as down_left()
    pub fn bottom_left(&self) -> Vector<T, 2> {
        self.down_left()
    }
    /// Same as down_right()
    pub fn bottom_right(&self) -> Vector<T, 2>
    where
        T: One + Mul<T, Output = T> + Add<T, Output = T>,
    {
        self.down_right()
    }

    pub fn up_right(&self) -> Vector<T, 2>
    where
        T: Add<T, Output = T>,
    {
        self.pos + self.size
    }
    pub fn up_left(&self) -> Vector<T, 2>
    where
        T: One,
        T: Mul<T, Output = T> + Add<T, Output = T>,
    {
        self.pos + self.size * Vector::<T, 2>::Y
    }

    /// Same as up_right()
    pub fn top_right(&self) -> Vector<T, 2>
    where
        T: Add<T, Output = T>,
    {
        self.up_right()
    }
    /// Same as up_left()
    pub fn top_left(&self) -> Vector<T, 2>
    where
        T: One,
        T: Mul<T, Output = T> + Add<T, Output = T>,
    {
        self.up_left()
    }
}

impl<T, const N: usize> Rectangle<T, N>
where
    Vector<T, N>: Number,
    T: Number,
{
    pub fn new_centered(pos_middle: Vector<T, N>, size: Vector<T, N>) -> Self {
        Self::new(pos_middle - size / (Vector::<T, N>::two()), size)
    }
    pub fn new_with_center(bottom_left: Vector<T, N>, size: Vector<T, N>, center_coef: Vector<T, N>) -> Self {
        Self::new(bottom_left - center_coef * size, size)
    }

    pub fn get_coef(&self, coef: Vector<T, N>) -> Vector<T, N>
    where
        Vector<T, N>: Arithmetic,
    {
        self.pos + self.size * coef
    }

    /// The center of the coordinate, whatever the dimension
    pub fn middle(&self) -> Vector<T, N> {
        self.pos + self.size.take_half()
    }
    pub fn center(&self) -> Vector<T, N> {
        self.pos + self.size.take_half()
    }

    pub fn middle_right(&self) -> Vector<T, N>
    where
        Vector<T, N>: HaveX<T>,
    {
        self.middle().with_x(self.right_value())
    }
    pub fn middle_left(&self) -> Vector<T, N>
    where
        Vector<T, N>: HaveX<T>,
    {
        self.middle().with_x(self.left_value())
    }

    pub fn middle_up(&self) -> Vector<T, N>
    where
        Vector<T, N>: HaveY<T>,
    {
        self.middle().with_y(self.up_value())
    }
    pub fn middle_down(&self) -> Vector<T, N>
    where
        Vector<T, N>: HaveY<T>,
    {
        self.middle().with_y(self.down_value())
    }

    pub fn middle_forward(&self) -> Vector<T, N>
    where
        Vector<T, N>: HaveZ<T>,
    {
        self.middle().with_z(self.forward_value())
    }
    pub fn middle_backward(&self) -> Vector<T, N>
    where
        Vector<T, N>: HaveZ<T>,
    {
        self.middle().with_z(self.backward_value())
    }

    pub fn middle_ana(&self) -> Vector<T, N>
    where
        Vector<T, N>: HaveW<T>,
    {
        self.middle().with_w(self.ana_value())
    }
    pub fn middle_kata(&self) -> Vector<T, N>
    where
        Vector<T, N>: HaveW<T>,
    {
        self.middle().with_w(self.kata_value())
    }

    pub fn right_value(&self) -> T
    where
        Vector<T, N>: HaveX<T>,
    {
        self.pos.x() + self.size.x()
    }
    pub fn left_value(&self) -> T
    where
        Vector<T, N>: HaveX<T>,
    {
        self.pos.x()
    }

    pub fn up_value(&self) -> T
    where
        Vector<T, N>: HaveY<T>,
    {
        self.pos.y() + self.size.y()
    }
    pub fn down_value(&self) -> T
    where
        Vector<T, N>: HaveY<T>,
    {
        self.pos.y()
    }

    /// Same as up_value()
    pub fn top_value(&self) -> T
    where
        Vector<T, N>: HaveY<T>,
    {
        self.up_value()
    }
    /// Same as down_value()
    pub fn bottom_value(&self) -> T
    where
        Vector<T, N>: HaveY<T>,
    {
        self.down_value()
    }

    pub fn forward_value(&self) -> T
    where
        Vector<T, N>: HaveZ<T>,
    {
        self.pos.z() + self.size.z()
    }
    pub fn backward_value(&self) -> T
    where
        Vector<T, N>: HaveZ<T>,
    {
        self.pos.z()
    }

    pub fn ana_value(&self) -> T
    where
        Vector<T, N>: HaveW<T>,
    {
        self.pos.w() + self.size.w()
    }
    pub fn kata_value(&self) -> T
    where
        Vector<T, N>: HaveW<T>,
    {
        self.pos.w()
    }
}

impl<T, const N: usize> GetSize<T, N> for Rectangle<T, N>
where
    T: Number,
{
    #[inline(always)]
    fn size(&self) -> Vector<T, N> {
        self.size
    }
}

impl<T, const N: usize> SetSize<T, N> for Rectangle<T, N>
where
    T: Number,
{
    #[inline(always)]
    fn set_size(&mut self, size: Vector<T, N>) -> bool {
        self.size = size;
        true
    }
}

impl<T, const N: usize> SetRectangle<T, N> for Rectangle<T, N>
where
    T: Number,
{
    #[inline(always)]
    fn set_rect(&mut self, rect: Rectangle<T, N>) -> bool {
        *self = rect;
        true
    }
    #[inline(always)]
    unsafe fn set_rect_unchecked(&mut self, rect: Rectangle<T, N>) {
        *self = rect;
    }
}

/*
// Todo: make it a trait. Should work for grid view
pub trait SplitOn<T>
{
    type Item;
     fn split_axis(&self, nb:T, axis: usize)
}
*/

impl<U, const N: usize> Rectangle<U, N>
where
    U: Unit,
{
    pub fn split_axis(&self, nb: U, axis: usize) -> impl Iterator<Item = Self> {
        let begin = self.pos[axis];
        let end = begin + self.size[axis];
        let step = self.size[axis] / nb.inner_value();

        let cuts = (begin..=end).step(step);

        cuts.clone().zip(cuts.skip(1)).map(move |(x0, x1)| {
            let mut r = *self;
            r.pos[axis] = x0;
            r.size[axis] = x1 - x0;
            r
        })
    }

    pub fn split_x(&self, nb: U) -> impl Iterator<Item = Self>
    where
        Vector<U, N>: HaveX<U>,
    {
        self.split_axis(nb, Vector::<U, N>::X_INDEX)
    }
    pub fn split_y(&self, nb: U) -> impl Iterator<Item = Self>
    where
        Vector<U, N>: HaveY<U>,
    {
        self.split_axis(nb, Vector::<U, N>::Y_INDEX)
    }
    pub fn split_z(&self, nb: U) -> impl Iterator<Item = Self>
    where
        Vector<U, N>: HaveZ<U>,
    {
        self.split_axis(nb, Vector::<U, N>::Z_INDEX)
    }
    pub fn split_w(&self, nb: U) -> impl Iterator<Item = Self>
    where
        Vector<U, N>: HaveW<U>,
    {
        self.split_axis(nb, Vector::<U, N>::W_INDEX)
    }

    pub fn split_min(&self, nb: U) -> impl Iterator<Item = Self>
    where
        U: PartialOrd,
    {
        self.split_axis(nb, self.size.min_element_idx())
    }
    pub fn split_max(&self, nb: U) -> impl Iterator<Item = Self>
    where
        U: PartialOrd,
    {
        self.split_axis(nb, self.size.max_element_idx())
    }
}

impl<T, const N: usize> Rectangle<T, N>
where
    T: Number,
{
    /// Check if a position is inside the rectangle.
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
    /// assert!(!rect2i(0, 0, 2, 2).is_inside(vec2i(-1,  -1)));
    /// assert!(!rect2i(0, 0, 2, 2).is_inside(vec2i( 1,  10)));
    /// assert!(!rect2i(0, 0, 2, 2).is_inside(vec2i( 1, -10)));
    /// assert!(!rect2i(0, 0, 2, 2).is_inside(vec2i(-10,  1)));
    /// assert!(!rect2i(0, 0, 2, 2).is_inside(vec2i( 10,  1)));
    ///
    /// ```
    pub fn is_inside(&self, pos: Vector<T, N>) -> bool {
        self.bounds_min().all_with(pos, |axis, other_axis| other_axis >= axis) && self.bounds_max().all_with(pos, |axis, other_axis| other_axis < axis)
    }

    /// Check if a position is inside the rectangle.
    /// Don't work for indexing
    pub fn is_inside_inclusif(&self, pos: Vector<T, N>) -> bool {
        self.bounds_min().all_with(pos, |axis, other_axis| other_axis >= axis) && self.bounds_max().all_with(pos, |axis, other_axis| other_axis <= axis)
    }

    pub fn is_rect_inside(&self, rect: Rectangle<T, N>) -> bool {
        self.is_inside(rect.bounds_min()) && self.is_inside_inclusif(rect.bounds_max())
    }

    pub fn is_empty(&self) -> bool {
        self.size.is_empty()
    }

    pub fn clamp_vector(&self, vector: Vector<T, N>) -> Vector<T, N>
    where
        Vector<T, N>: Clamp,
    {
        vector.clamp(self.bounds_min(), self.bounds_max())
    }

    pub fn intersect_or_empty(self, other: Self) -> Self
    where
        Vector<T, N>: Max + Min,
    {
        Self::from_pos_to_pos(self.bounds_min().max(other.bounds_min()), self.bounds_max().min(other.bounds_max()))
    }
    /// None if any rectangle is empty
    pub fn intersect(self, other: Self) -> Option<Self>
    where
        Vector<T, N>: Max + Min,
    {
        let intersect = self.intersect_or_empty(other);
        if intersect.is_empty() { None } else { Some(intersect) }
    }
}

impl<T> RectangleOf<T> {
    /// assume the size is valid
    pub const fn new(pos: T, size: T) -> Self {
        Self { pos, size }
    }
    /// assume the size is valid
    pub const fn new_sized(size: T) -> Self
    where
        T: Zero,
    {
        Self::new(zero(), size)
    }
}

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
    fn crop(&mut self, subrect: Rectangle<T, N>) {
        let current = self.rect();
        unsafe { self.set_rect_cropped(current, subrect) }
    }

    /// Crop the current rectangle to the given sub rectangle.
    ///
    /// The sub rectangle need to be inside the current rectangle.
    ///
    /// # Safety
    ///
    /// `subrect` must be inside [`GetRectangle::rect`] (see [`SetRectangle::set_rect_unchecked`]).
    unsafe fn crop_unchecked(&mut self, subrect: Rectangle<T, N>) {
        let current = self.rect();
        unsafe { self.set_rect_cropped(current, subrect) }
    }

    /// Crop the current rectangle to the given sub rectangle.
    ///
    /// The sub rectangle must be inside the current rectangle, otherwise it return an [`Err`] with `self` unchanged.
    fn try_crop(mut self, subrect: Rectangle<T, N>) -> Result<Self, Self>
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
    fn crop_or_panic(&mut self, subrect: Rectangle<T, N>) {
        assert!(self.rect().is_rect_inside(subrect), "invalid subrect");
        unsafe { self.crop_unchecked(subrect) }
    }


    /*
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

    unsafe fn crop_margin_unchecked(self, margin_start: Vector<T, N>, margin_end: Vector<T, N>) -> Self {
        let mut subrect = self.rect();
        subrect.pos += margin_start;
        subrect.size -= margin_start + margin_end;
        unsafe { self.crop_unchecked(subrect) }
    }

    /// Crop self by adding a margin to the start and the end of the current rectangle size.
    ///
    /// The sub self will always be inside the self.
    fn crop_margin_intersect(self, margin_start: Vector<T, N>, margin_end: Vector<T, N>) -> Self {
        let size = self.size() - margin_start - margin_end;
        self.crop(Rectangle::new(margin_start, size))
    }
    */
}

impl<S, T, const N: usize> Crop<T, N> for S
where
    S: GetRectangle<T, N> + SetRectangle<T, N>,
    T: Number,
{
}

impl<T, const N: usize> Rectangle<T, N>
where
    T: Number,
{
    /// Moves each side outward by `margin` along every axis.
    /// A negative margin shrinks the rectangle without clamping its size.
    pub fn expand(self, margin: T) -> Self {
        Self::new(self.pos - Vector::splat(margin), self.size + Vector::splat(margin + margin))
    }

    /// Shrinks the rectangle by `margin_start` at its start and `margin_end` at its end, without any check.
    /// Negative margins grow it.
    pub fn crop_margin_unchecked(self, margin_start: Vector<T, N>, margin_end: Vector<T, N>) -> Self {
        Self::new(self.pos + margin_start, self.size - margin_start - margin_end)
    }

    /// Shrinks the rectangle by `margin_start` at its start and `margin_end` at its end.
    /// The result always stays inside `self`.
    pub fn crop_margin_intersect(self, margin_start: Vector<T, N>, margin_end: Vector<T, N>) -> Self {
        self.intersect_or_empty(self.crop_margin_unchecked(margin_start, margin_end))
    }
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
    fn crop_margin_intersect() {
        assert_eq!(rect2i(5, 5, 10, 10).crop_margin_intersect(2.splat2(), 2.splat2()), rect2i(7, 7, 6, 6));
        assert_eq!(rect2i(5, 5, 10, 10).crop_margin_intersect(-1.splat2(), zero()), rect2i(5, 5, 10, 10));
    }
}

impl<T, const N: usize> Rectangle<T, N>
where
    T: Number,
{
    pub fn from_pos_to_pos(start_pos: Vector<T, N>, end_pos: Vector<T, N>) -> Self {
        Self::new(start_pos, (end_pos - start_pos).map_with(zero(), |a, b| a.max_partial(b)))
    }
}

impl<T, const N: usize> GetPosition<T, N> for Rectangle<T, N>
where
    T: Number,
{
    #[inline(always)]
    fn pos(&self) -> Vector<T, N> {
        self.pos
    }
}
impl<T, const N: usize> SetPosition<T, N> for Rectangle<T, N>
where
    T: Number,
{
    #[inline(always)]
    fn set_pos(&mut self, pos: Vector<T, N>) -> bool {
        self.pos = pos;
        true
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

pub trait GetRectangle<T, const N: usize>: GetPosition<T, N> + GetSize<T, N>
where
    T: Number,
{
    #[inline(always)]
    fn is_inside(&self, pos: Vector<T, N>) -> bool {
        pos.is_inside(self.size())
    }
    #[inline(always)]
    fn is_outside(&self, pos: Vector<T, N>) -> bool {
        !self.is_inside(pos)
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
    fn bounds_min(&self) -> Vector<T, N> {
        self.begin()
    }
    /// same as `.end()`
    #[inline(always)]
    fn bounds_max(&self) -> Vector<T, N> {
        self.end()
    }

    #[inline(always)]
    fn rect(&self) -> Rectangle<T, N> {
        Rectangle::new(self.begin(), self.size())
    }

    fn iter_x(&self) -> Range<T>
    where
        Vector<T, N>: HaveX<T>,
        Range<T>: IntoIterator,
    {
        self.bounds_min().x()..self.bounds_max().x()
    }
    fn iter_y(&self) -> Range<T>
    where
        Vector<T, N>: HaveY<T>,
        Range<T>: IntoIterator,
    {
        self.bounds_min().y()..self.bounds_max().y()
    }
    fn iter_z(&self) -> Range<T>
    where
        Vector<T, N>: HaveZ<T>,
        Range<T>: IntoIterator,
    {
        self.bounds_min().z()..self.bounds_max().z()
    }
    fn iter_w(&self) -> Range<T>
    where
        Vector<T, N>: HaveW<T>,
        Range<T>: IntoIterator,
    {
        self.bounds_min().w()..self.bounds_max().w()
    }

    #[inline(always)]
    fn is_inside_x(&self, x: T) -> bool
    where
        Vector<T, N>: HaveX<T>,
    {
        x >= self.bounds_min().x() && x < self.bounds_max().x()
    }
    #[inline(always)]
    fn is_inside_y(&self, y: T) -> bool
    where
        Vector<T, N>: HaveY<T>,
    {
        y >= self.bounds_min().y() && y < self.bounds_max().y()
    }
    #[inline(always)]
    fn is_inside_z(&self, z: T) -> bool
    where
        Vector<T, N>: HaveZ<T>,
    {
        z >= self.bounds_min().z() && z < self.bounds_max().z()
    }
    #[inline(always)]
    fn is_inside_w(&self, w: T) -> bool
    where
        Vector<T, N>: HaveW<T>,
    {
        w >= self.bounds_min().w() && w < self.bounds_max().w()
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
impl<S, T, const N: usize> GetRectangle<T, N> for S
where
    S: GetPosition<T, N> + GetSize<T, N>,
    T: Number,
{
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
    fn set_rect(&mut self, rect: Rectangle<T, N>) -> bool;
    /// Changes the position and the size, without checking that `rect` can be applied.
    ///
    /// # Safety
    ///
    /// `rect` must be a rectangle that [`Self::set_rect`] would accept.
    unsafe fn set_rect_unchecked(&mut self, rect: Rectangle<T, N>) { self.set_rect(rect); }

    /// Crops the rectangle `current` to `subrect`: called by [`Crop::crop`] and [`Crop::crop_unchecked`].
    ///
    /// Sets the intersection of both by default. Override it when the intersection alone isn't enough to know what is
    /// left: with closed intervals (a spatial, where touching counts), a `subrect` outside of `current` and one touching
    /// it can give the same intersection of size zero, but only the second one still touches something.
    ///
    /// # Safety
    ///
    /// `current` must be [`GetRectangle::rect`].
    unsafe fn set_rect_cropped(&mut self, current: Rectangle<T, N>, subrect: Rectangle<T, N>) {
        unsafe { self.set_rect_unchecked(current.intersect_or_empty(subrect)) }
    }
}

/*

impl<T,const N: usize> Rectangle<T,N>
    where Vector<T,N>: Number,
    T: Number ,
    usize: CastInto<T>
{
    pub fn split_axis(&self, axis: Vector<T,N>, nb: usize) -> impl Iterator<Item = Rectangle<T,N>> + '_
    {
        let coef = (Vector::splat(nb.cast_into()) * axis).max(Vector::ONE);
        let size = self.size / coef;
        let offset = size * axis;
        (0..nb).map(move |i| Rectangle::new(self.pos + offset * Vector::splat(i.cast_into()), size))
    }


    pub fn split_x(&self, nb: usize) -> impl Iterator<Item = Rectangle<T,N>> + '_ where Vector<T,N>: HaveXAndOne<T> { self.split_axis(Vector::<T,N>::X, nb) }
    pub fn split_y(&self, nb: usize) -> impl Iterator<Item = Rectangle<T,N>> + '_ where Vector<T,N>: HaveYAndOne<T> { self.split_axis(Vector::<T,N>::Y, nb) }
    pub fn split_z(&self, nb: usize) -> impl Iterator<Item = Rectangle<T,N>> + '_ where Vector<T,N>: HaveZAndOne<T> { self.split_axis(Vector::<T,N>::Z, nb) }
    pub fn split_w(&self, nb: usize) -> impl Iterator<Item = Rectangle<T,N>> + '_ where Vector<T,N>: HaveWAndOne<T> { self.split_axis(Vector::<T,N>::W, nb) }

    pub fn split_min(&self, nb: usize) -> impl Iterator<Item = Rectangle<T,N>> + '_ where
    {
        self.split_axis(Vector::ZERO.with(self.size.min_element_idx(), T::ONE), nb)
    }

    pub fn split_max(&self, nb: usize) -> impl Iterator<Item = Rectangle<T,N>> + '_ where
    {
        self.split_axis(Vector::ZERO.with(self.size.max_element_idx(), T::ONE), nb)
    }

    pub fn split_on(&self, nb: usize, split_on: SplitOn) -> impl Iterator<Item = Rectangle<T,N>> + '_ where
    {
        let v = match split_on
        {
            SplitOn::Dim(x) => if x < N { Vector::ZERO.with(x, T::ONE) } else { Vector::ZERO },
            SplitOn::Min => Vector::ZERO.with(self.size.min_element_idx(), T::ONE),
            SplitOn::Max => Vector::ZERO.with(self.size.max_element_idx(), T::ONE),
        };
        self.split_axis(v, nb)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SplitOn
{
    Dim(usize),
    Min,
    Max,
}

/*
impl<T,const N: usize> Rectangle<T,N> where T: ArrayLike<N> + Copy
{
    fn map_pos(&mut self, )
    fn into_map_pos(mut self, )
}
*/
*/

impl<Idx, const N: usize> IterIndex<Idx, N> for Rectangle<Idx, N>
where
    Idx: Integer,
{
    type IterIndex = RectangleIter<Idx, N>;
    fn iter_index(&self) -> Self::IterIndex {
        RectangleIter::from_vec_iter(self.pos, self.size.iter_index())
    }
}

#[cfg(test)]
mod rect_test {
    use super::*;

    #[test]
    fn is_finite() {
        assert!(rect2(1., 2., 3., 4.).is_finite());
        assert!(!rect2(1., float::NAN, 3., 4.).is_finite());
        assert!(!rect2(1., 2., float::INFINITY, 4.).is_finite());
        assert!(rect2i(1, 2, 3, 4).is_finite());
        assert!(vec3(1., 2., 3.).is_finite());
        assert!(vec3(1., -float::INFINITY, 3.).is_not_finite());
        // Through the generic function too.
        assert!(!hexga_number::is_finite(vec2(float::NAN, 0.)));
    }

    #[test]
    fn expand() {
        let rect = rect2i(5, 6, 10, 12);
        assert_eq!(rect.expand(2), rect2i(3, 4, 14, 16));
        assert_eq!(rect.expand(0), rect);
        assert_eq!(rect.expand(-2), rect2i(7, 8, 6, 8));
    }

    #[test]
    fn crop_margin_unchecked() {
        {
            assert_eq!(rect2i(5, 5, 10, 10).crop_margin_unchecked(2.splat2(), 2.splat2()), rect2i(7, 7, 6, 6));

            assert_eq!(rect2i(5, 5, 10, 10).crop_margin_unchecked(2.splat2(), zero()), rect2i(7, 7, 8, 8));
            assert_eq!(rect2i(5, 5, 10, 10).crop_margin_unchecked(zero(), 2.splat2()), rect2i(5, 5, 8, 8));

            assert_eq!(rect2i(5, 5, 10, 10).crop_margin_unchecked(-1.splat2(), zero()), rect2i(4, 4, 11, 11));
            assert_eq!(rect2i(5, 5, 10, 10).crop_margin_unchecked(zero(), -1.splat2()), rect2i(5, 5, 11, 11));
        }
    }

    #[test]
    fn crop_margin() {
        assert_eq!(rect2i(5, 5, 10, 10).crop_margin_intersect(2.splat2(), 2.splat2()), rect2i(7, 7, 6, 6));

        assert_eq!(rect2i(5, 5, 10, 10).crop_margin_intersect(2.splat2(), zero()), rect2i(7, 7, 8, 8));
        assert_eq!(rect2i(5, 5, 10, 10).crop_margin_intersect(zero(), 2.splat2()), rect2i(5, 5, 8, 8));

        assert_eq!(rect2i(5, 5, 10, 10).crop_margin_intersect(-1.splat2(), zero()), rect2i(5, 5, 10, 10));
        assert_eq!(rect2i(5, 5, 10, 10).crop_margin_intersect(zero(), -1.splat2()), rect2i(5, 5, 10, 10));
    }

    #[test]
    fn crop_normal() {
        let rect = rect2i(0, 0, 10, 10);
        let cropped = rect.crop_margin_intersect(vec2i(1, 1), vec2i(2, 2));
        assert_eq!(cropped, rect2i(1, 1, 7, 7));
    }

    #[test]
    fn crop_to_much() {
        let rect = rect2i(0, 0, 10, 10);
        let cropped = rect.crop_margin_intersect(vec2i(0, 0), vec2i(20, 20));
        assert_eq!(cropped, zero());
    }

    #[test]
    fn crop_to_much_2() {
        let rect = rect2i(0, 0, 10, 10);
        let cropped = rect.crop_margin_intersect(vec2i(20, 20), vec2i(0, 0));
        assert_eq!(cropped, rect2i(20, 20, 0, 0));
    }

    #[test]
    fn crop_to_much_3() {
        let rect = rect2i(0, 0, 10, 10);
        let cropped = rect.crop_margin_intersect(vec2i(20, 20), vec2i(20, 20));
        assert_eq!(cropped, rect2i(20, 20, 0, 0));
    }

    #[test]
    fn crop_2() {
        let r = rect2i(0, 0, 2, 3);
        assert_eq!(r.try_crop(rect2i(0, 0, 0, 0)), Ok(rect2i(0, 0, 0, 0)));
        assert_eq!(r.try_crop(r), Ok(r));
        assert_eq!(r.try_crop(rect2i(0, 0, 2, 4)), Err(r));

        let mut r2 = rect2i(5, 5, 10, 10);
        r2.crop(rect2i(0, 0, 8, 8));
        assert_eq!(r2, rect2i(5, 5, 3, 3));

        for idx in r.iter_index() {
            assert_eq!(r.is_inside(idx), true);
        }
    }
}

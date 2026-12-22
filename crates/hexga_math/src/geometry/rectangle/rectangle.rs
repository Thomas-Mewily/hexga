use super::*;

pub type Rect<T, const N: usize> = Rectangle<Vector<T, N>>;

impl<T: MinusHalf + One + Copy, const N: usize> CenteredSizeOne for Rect<T, N> {
    const CENTERED_UNIT: Self = Rectangle::new(Vector::MINUS_HALF, Vector::ONE);
}

impl<T: MinusHalf + Half + Copy, const N: usize> CenteredSizeOne for MinMax<T, N> {
    const CENTERED_UNIT: Self = MinMaxOf::new(Vector::MINUS_HALF, Vector::HALF);
}

impl<T: MinusOne + Two + Copy, const N: usize> RectangleNDC for Rect<T, N> {
    const NDC: Self = Rectangle::new(Vector::MINUS_ONE, Vector::TWO);
}

macro_rules! impl_rectangle_aspect {
    ($rectangle:ident, $number:ident, $($name:ident: $width:literal x $height:literal),* $(,)?) => {
        impl RectangleAspect for $rectangle<$number, 2> {
            $(const $name: Self = $rectangle::new(Vector::from_array([0 as $number, 0 as $number]), Vector::from_array([$width as $number, $height as $number]));)*
        }
    };
    ($rectangle:ident, $number:ident) => {
        impl_rectangle_aspect!(
            $rectangle, $number,
            ASPECT_1_1: 1 x 1,
            ASPECT_4_3: 4 x 3,
            ASPECT_3_4: 3 x 4,
            ASPECT_16_9: 16 x 9,
            ASPECT_9_16: 9 x 16,
            ASPECT_21_9: 21 x 9,
            ASPECT_9_21: 9 x 21,
            ASPECT_2_1: 2 x 1,
            ASPECT_1_2: 1 x 2,
            ASPECT_9_5: 9 x 5,
            ASPECT_5_9: 5 x 9,
        );
    };
}
map_on_number!(($number:ident) => {
    // From the origin: the size of a `Rect` is also the max of a `MinMax`.
    impl_rectangle_aspect!(Rect, $number);
    impl_rectangle_aspect!(MinMax, $number);
});

impl<T: MinusOne + One + Copy, const N: usize> RectangleNDC for MinMax<T, N> {
    const NDC: Self = MinMaxOf::new(Vector::MINUS_ONE, Vector::ONE);
}

/// A `N` dimension rectangle
///
#[math_vec]
#[repr(C)]
pub struct Rectangle<T>(pub T, pub T);

/// The named view of a [`Rectangle`]: `rect.pos` and `rect.size` go through [`Deref`](core::ops::Deref).
///
/// Same layout as `Rectangle<T>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct PosAndSize<T> {
    pub pos: T,
    pub size: T,
}

impl<T> core::ops::Deref for Rectangle<T> {
    type Target = PosAndSize<T>;
    #[inline(always)]
    fn deref(&self) -> &PosAndSize<T> {
        // SAFETY: both are `#[repr(C)]` with two `T` fields.
        unsafe { &*(self as *const Self as *const PosAndSize<T>) }
    }
}
impl<T> core::ops::DerefMut for Rectangle<T> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut PosAndSize<T> {
        // SAFETY: both are `#[repr(C)]` with two `T` fields.
        unsafe { &mut *(self as *mut Self as *mut PosAndSize<T>) }
    }
}

impl<T, const N: usize> SizedOne for Rect<T, N>
where
    T: Number,
{
    const SIZED_ONE: Self = Rectangle::new_sized(Vector::ONE);
}

impl<T, const N: usize> IRectangle<T, N> for Rect<T, N>
where
    T: Number,
{
    #[inline]
    fn from_min_max(min: Vector<T, N>, max: Vector<T, N>) -> Self {
        let size = max.map_with(min, |end, start| if end < start { T::ZERO } else { end - start });
        Self::new(min, size)
    }
}


impl<T> Default for Rectangle<T>
where
    T: Zero + One,
{
    #[inline]
    fn default() -> Self {
        Self::new_sized(T::ONE)
    }
}

impl<T> From<(T, T)> for Rectangle<T> {
    #[inline]
    fn from(value: (T, T)) -> Self {
        Self::new(value.0, value.1)
    }
}

impl<T> From<Rectangle<T>> for (T, T) {
    #[inline]
    fn from(value: Rectangle<T>) -> Self {
        (value.0, value.1)
    }
}

impl<T, const N: usize> GetSize<T, N> for Rect<T, N>
where
    T: Number,
{
    #[inline(always)]
    fn size(&self) -> Vector<T, N> {
        self.size
    }
}

impl<T, const N: usize> SetSize<T, N> for Rect<T, N>
where
    T: Number,
{
    #[inline(always)]
    fn set_size(&mut self, size: Vector<T, N>) -> bool {
        self.size = size.max(zero());
        true
    }
}

impl<T, const N: usize> SetRectangle<T, N> for Rect<T, N>
where
    T: Number,
{
    #[inline(always)]
    fn set_rect(&mut self, mut rect: Rect<T, N>) -> bool {
        rect.size = rect.size.max(zero());
        *self = rect;
        true
    }
    #[inline(always)]
    unsafe fn set_rect_unchecked(&mut self, rect: Rect<T, N>) {
        *self = rect;
    }
}

/*
// Todo: make it a trait. Should work for grid view
pub trait SplitOn<T>
{
    type Item;
     #[inline]
     fn split_axis(&self, nb:T, axis: usize)
}
*/



impl<T> Rectangle<T> {
    /// assume the size is valid
    #[inline]
    pub const fn new(pos: T, size: T) -> Self {
        Self(pos, size)
    }
    /// assume the size is valid
    #[inline]
    pub const fn new_sized(size: T) -> Self
    where
        T: Zero,
    {
        Self::new(zero(), size)
    }
}
impl<T, const N: usize> Rect<T,N> where T: Number {
    #[inline]
    pub fn is_empty(&self) -> bool
    {
        self.size().is_empty()
    }
}


impl<T, const N: usize> GetPosition<T, N> for Rect<T, N>
where
    T: Number,
{
    #[inline(always)]
    fn pos(&self) -> Vector<T, N> {
        self.pos
    }
}
impl<T, const N: usize> SetPosition<T, N> for Rect<T, N>
where
    T: Number,
{
    #[inline(always)]
    fn set_pos(&mut self, pos: Vector<T, N>) -> bool {
        self.pos = pos;
        true
    }
}

/*

impl<T,const N: usize> Rect<T,N>
    where Vector<T,N>: Number,
    T: Number ,
    usize: CastInto<T>
{
    #[inline]
    pub fn split_axis(&self, axis: Vector<T,N>, nb: usize) -> impl Iterator<Item = Rect<T,N>> + '_
    {
        let coef = (Vector::splat(nb.cast_into()) * axis).max(Vector::ONE);
        let size = self.size / coef;
        let offset = size * axis;
        (0..nb).map(move |i| Rect::new(self.pos + offset * Vector::splat(i.cast_into()), size))
    }


    #[inline]
    fn split_x(&self, nb: usize) -> impl Iterator<Item = Rect<T,N>> + '_ where Vector<T,N>: HaveXAndOne<T> { self.split_axis(Vector::<T,N>::X, nb) }
    #[inline]
    fn split_y(&self, nb: usize) -> impl Iterator<Item = Rect<T,N>> + '_ where Vector<T,N>: HaveYAndOne<T> { self.split_axis(Vector::<T,N>::Y, nb) }
    #[inline]
    fn split_z(&self, nb: usize) -> impl Iterator<Item = Rect<T,N>> + '_ where Vector<T,N>: HaveZAndOne<T> { self.split_axis(Vector::<T,N>::Z, nb) }
    #[inline]
    fn split_w(&self, nb: usize) -> impl Iterator<Item = Rect<T,N>> + '_ where Vector<T,N>: HaveWAndOne<T> { self.split_axis(Vector::<T,N>::W, nb) }

    #[inline]
    pub fn split_min(&self, nb: usize) -> impl Iterator<Item = Rect<T,N>> + '_ where
    {
        self.split_axis(Vector::ZERO.with(self.size.min_element_idx(), T::ONE), nb)
    }

    #[inline]
    pub fn split_max(&self, nb: usize) -> impl Iterator<Item = Rect<T,N>> + '_ where
    {
        self.split_axis(Vector::ZERO.with(self.size.max_element_idx(), T::ONE), nb)
    }

    #[inline]
    pub fn split_on(&self, nb: usize, split_on: SplitOn) -> impl Iterator<Item = Rect<T,N>> + '_ where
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
impl<T,const N: usize> Rect<T,N> where T: ArrayLike<N> + Copy
{
    #[inline]
    fn map_pos(&mut self, )
    #[inline]
    fn into_map_pos(mut self, )
}
*/
*/

impl<Idx, const N: usize> IterIndex<Idx, N> for Rect<Idx, N>
where
    Idx: Integer,
{
    type IterIndex = RectangleIter<Idx, N>;
    #[inline]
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
    fn is_inside_handles_points_and_rectangles() {
        let rect = rect2i(1, 2, 3, 4);
        assert!(rect.is_inside(vec2i(1, 2)));
        assert!(!rect.is_inside(vec2i(4, 2)));
        assert!(rect.is_inside_exclusive(vec2i(2, 3)));
        assert!(!rect.is_inside_exclusive(vec2i(1, 3)));
        assert!(rect.is_inside(rect2i(1, 2, 3, 4)));
        assert!(!rect.is_inside_exclusive(rect));

        let bounds = MinMax::from(rect);
        assert!(bounds.is_inside(vec2i(1, 2)));
        assert!(!bounds.is_inside(vec2i(4, 2)));
        assert!(bounds.is_inside(rect));
        assert!(!bounds.is_inside_exclusive(rect));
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
    fn crop_margins() {
        assert_eq!(rect2i(5, 5, 10, 10).crop_margins_intersect(2.splat2(), 2.splat2()), rect2i(7, 7, 6, 6));

        assert_eq!(rect2i(5, 5, 10, 10).crop_margins_intersect(2.splat2(), zero()), rect2i(7, 7, 8, 8));
        assert_eq!(rect2i(5, 5, 10, 10).crop_margins_intersect(zero(), 2.splat2()), rect2i(5, 5, 8, 8));

        assert_eq!(rect2i(5, 5, 10, 10).crop_margins_intersect(-1.splat2(), zero()), rect2i(5, 5, 10, 10));
        assert_eq!(rect2i(5, 5, 10, 10).crop_margins_intersect(zero(), -1.splat2()), rect2i(5, 5, 10, 10));
    }

    #[test]
    fn crop_normal() {
        let rect = rect2i(0, 0, 10, 10);
        let cropped = rect.crop_margins_intersect(vec2i(1, 1), vec2i(2, 2));
        assert_eq!(cropped, rect2i(1, 1, 7, 7));
    }

    #[test]
    fn crop_to_much() {
        let rect = rect2i(0, 0, 10, 10);
        let cropped = rect.crop_margins_intersect(vec2i(0, 0), vec2i(20, 20));
        assert_eq!(cropped, zero());
    }

    #[test]
    fn crop_to_much_2() {
        let rect = rect2i(0, 0, 10, 10);
        let cropped = rect.crop_margins_intersect(vec2i(20, 20), vec2i(0, 0));
        assert_eq!(cropped, rect2i(20, 20, 0, 0));
    }

    #[test]
    fn crop_to_much_3() {
        let rect = rect2i(0, 0, 10, 10);
        let cropped = rect.crop_margins_intersect(vec2i(20, 20), vec2i(20, 20));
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

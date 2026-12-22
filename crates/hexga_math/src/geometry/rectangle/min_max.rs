use super::*;


/// An axis-aligned rectangle represented by its minimum and maximum corners.
///
/// ```
/// use hexga_math::prelude::*;
///
/// let bounds = MinMax::from(rect2(4., 1., -3., 2.));
/// assert_eq!(bounds.min, vec2(1., 1.));
/// assert_eq!(bounds.max, vec2(4., 3.));
/// assert_eq!(Rect::from(bounds), rect2(1., 1., 3., 2.));
/// assert_eq!(bounds.center(), vec2(2.5, 2.));
/// assert!(bounds.is_inside(vec2(1., 1.)));
/// assert!(!bounds.is_inside(vec2(4., 3.)));
/// ```
pub type MinMax<T, const N: usize>  = MinMaxOf<Vector<T,N>>;

#[math_vec]
#[repr(C)]
pub struct MinMaxOf<T>(pub T, pub T);

/// The named view of a [`MinMaxOf`]: `bounds.min` and `bounds.max` go through [`Deref`](Deref).
///
/// Same layout as `MinMaxOf<T>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct MinAndMax<T> {
    pub min: T,
    pub max: T,
}

impl<T> Deref for MinMaxOf<T> {
    type Target = MinAndMax<T>;
    #[inline(always)]
    fn deref(&self) -> &MinAndMax<T> {
        // SAFETY: both are `#[repr(C)]` with two `T` fields.
        unsafe { &*(self as *const Self as *const MinAndMax<T>) }
    }
}
impl<T> DerefMut for MinMaxOf<T> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut MinAndMax<T> {
        // SAFETY: both are `#[repr(C)]` with two `T` fields.
        unsafe { &mut *(self as *mut Self as *mut MinAndMax<T>) }
    }
}

impl<T, const N: usize> MinMax<T, N> {
    /// Constructs bounds from corners already ordered on every axis.
    #[inline]
    pub const fn new(min: Vector<T, N>, max: Vector<T, N>) -> Self {
        Self(min, max)
    }

    /// assume the size is valid
    #[inline]
    pub const fn new_sized(size: Vector<T, N>) -> Self
    where
        T: Zero + Copy,
    {
        Self::new(zero(), size)
    }
}
impl<T, const N: usize> MinMax<T,N> where T: Number {
    #[inline]
    pub fn is_empty(&self) -> bool
    {
        self.size().is_empty()
    }
}


impl<T: Number, const N: usize> From<Rect<T, N>> for MinMax<T, N> {
    #[inline]
    fn from(rect: Rect<T, N>) -> Self {
        let end = rect.pos + rect.size;
        Self::new(rect.pos.min(end), rect.pos.max(end))
    }
}

impl<T: Number, const N: usize> From<MinMax<T, N>> for Rect<T, N> {
    #[inline]
    fn from(bounds: MinMax<T, N>) -> Self {
        Self::new(bounds.min, bounds.max - bounds.min)
    }
}

impl<T, const N: usize> From<(Vector<T, N>, Vector<T, N>)> for MinMax<T, N> {
    #[inline]
    fn from((min, max): (Vector<T, N>, Vector<T, N>)) -> Self {
        Self::new(min, max)
    }
}

impl<T, const N: usize> From<MinMax<T, N>> for (Vector<T, N>, Vector<T, N>) {
    #[inline]
    fn from(bounds: MinMax<T, N>) -> Self {
        (bounds.0, bounds.1)
    }
}

impl<T: Number, const N: usize> Default for MinMax<T, N>
where
    T: Number
{
    #[inline]
    fn default() -> Self {
        Self::SIZED_ONE
    }
}

impl<T: Number, const N: usize> SizedOne for MinMax<T, N> {
    const SIZED_ONE: Self = Self::new(Vector::ZERO, Vector::ONE);
}

impl<T: Number, const N: usize> IRectangle<T, N> for MinMax<T, N> {
    #[inline]
    fn from_min_max(min: Vector<T, N>, max: Vector<T, N>) -> Self {
        Self::new(min, max.max(min))
    }
}

impl<T: Number, const N: usize> GetPosition<T, N> for MinMax<T, N> {
    #[inline]
    fn pos(&self) -> Vector<T, N> {
        self.min
    }
}

impl<T: Number, const N: usize> SetPosition<T, N> for MinMax<T, N> {
    #[inline]
    fn set_pos(&mut self, pos: Vector<T, N>) -> bool {
        self.max = pos + self.size();
        self.min = pos;
        true
    }
}

impl<T: Number, const N: usize> GetSize<T, N> for MinMax<T, N> {
    #[inline]
    fn size(&self) -> Vector<T, N> {
        self.max - self.min
    }
}

/// A negative size is clamped to zero: the corners stay ordered.
impl<T: Number, const N: usize> SetSize<T, N> for MinMax<T, N> {
    #[inline]
    fn set_size(&mut self, size: Vector<T, N>) -> bool {
        self.max = self.min + size.max(zero());
        true
    }
}

/// A rectangle with a negative size is refused: the corners stay ordered.
impl<T: Number, const N: usize> SetRectangle<T, N> for MinMax<T, N> {
    #[inline]
    fn set_rect(&mut self, rect: Rect<T, N>) -> bool {
        *self = Self::new(rect.pos, rect.pos + rect.size.max(zero()));
        true
    }
}

impl<T: Integer, const N: usize> IterIndex<T, N> for MinMax<T, N> {
    type IterIndex = RectangleIter<T, N>;

    #[inline]
    fn iter_index(&self) -> Self::IterIndex {
        RectangleIter::new(self.rect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_share_rectangle_traits() {
        let rect = rect2i(3, 5, 4, 6);
        let mut bounds = MinMax::from(rect);
        assert_eq!(bounds.rect(), rect);
        assert_eq!(bounds.iter_index().collect::<Vec<_>>(), rect.iter_index().collect::<Vec<_>>());
        assert_eq!(bounds.center(), rect.center());
        assert!(bounds.is_inside(rect2i(4, 6, 2, 2)));
        assert!(bounds.set_pos(vec2i(2, 3)));
        assert_eq!(bounds.max, vec2i(6, 9));
        assert!(bounds.set_rect(rect2i(0, 0, 1, -2)));
        assert_eq!(bounds.rect(), rect2i(0, 0, 1, 0));
        assert!(bounds.set_size(vec2i(-1, 2)));
        assert_eq!(bounds.rect(), rect2i(0, 0, 0, 2));
        assert!(bounds.set_size(vec2i(3, 3)));
        bounds.crop(rect2i(0, 0, 2, 2));
        assert_eq!(bounds.rect(), rect2i(0, 0, 2, 2));
    }

    #[test]
    fn rect_clamps_a_negative_size() {
        let mut rect = rect2i(3, 5, 4, 6);
        assert!(rect.set_size(vec2i(7, 8)));
        assert_eq!(rect, rect2i(3, 5, 7, 8));
        assert!(rect.set_size(vec2i(-1, 2)));
        assert_eq!(rect, rect2i(3, 5, 0, 2));
    }

    #[test]
    fn bounds_share_irectangle_methods() {
        let rect = rect2i(3, 5, 4, 6);
        let bounds = MinMax::from(rect);
        assert_eq!(MinMax::<int, 2>::default(), MinMax::from(Rect2i::default()));
        assert_eq!(bounds.up_right(), rect.up_right());
        assert_eq!(bounds.down_right(), rect.down_right());
        assert_eq!(bounds.middle_left(), rect.middle_left());
        assert_eq!(bounds.top_value(), rect.top_value());
        assert_eq!(bounds.clamp_unchecked(vec2i(1, 0)), rect.clamp_unchecked(vec2i(1, 0)));
        assert_eq!(Rect::from(bounds.expand(2)), rect.expand(2));
        assert_eq!(
            Rect::from(bounds.crop_margins_intersect(vec2i(1, 1), vec2i(1, 2))),
            rect.crop_margins_intersect(vec2i(1, 1), vec2i(1, 2))
        );
        assert_eq!(Rect::from(MinMax::from_pos_to_pos(vec2i(3, 5), vec2i(1, 9))), Rect2i::from_pos_to_pos(vec2i(3, 5), vec2i(1, 9)));
        assert!(bounds.is_rect_inside(rect2i(4, 6, 2, 2)));
    }

    #[test]
    fn from_corners_accepts_any_order() {
        let rect = rect2i(1, 5, 2, 4);
        assert_eq!(Rect2i::from_corners(vec2i(3, 5), vec2i(1, 9)), rect);
        assert_eq!(Rect2i::from_corners(vec2i(1, 9), vec2i(3, 5)), rect);
        assert_eq!(MinMax::from_corners(vec2i(3, 9), vec2i(1, 5)), MinMax::from(rect));
    }

    #[test]
    fn unsigned_disjoint_bounds_intersect_and_crop_to_empty() {
        let mut bounds = MinMax::from(rect2u(1, 1, 2, 2));
        let other = rect2u(4, 1, 2, 2);
        assert!(bounds.intersect(MinMax::from(other)).is_none());
        bounds.crop(other);
        assert!(IRectangle::is_empty(&bounds));
    }
}

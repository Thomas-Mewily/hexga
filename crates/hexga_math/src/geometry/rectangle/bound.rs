use super::*;

/// An axis-aligned rectangle represented by its minimum and maximum corners.
///
/// ```
/// use hexga_math::prelude::*;
///
/// let bounds = RectangleBound::from(rect2(4., 1., -3., 2.));
/// assert_eq!(bounds.min, vec2(1., 1.));
/// assert_eq!(bounds.max, vec2(4., 3.));
/// assert_eq!(Rectangle::from(bounds), rect2(1., 1., 3., 2.));
/// assert_eq!(bounds.center(), vec2(2.5, 2.));
/// assert!(bounds.is_inside(vec2(1., 1.)));
/// assert!(!bounds.is_inside(vec2(4., 3.)));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RectangleBound<T, const N: usize> {
    pub min: Vector<T, N>,
    pub max: Vector<T, N>,
}

impl<T, const N: usize> RectangleBound<T, N> {
    /// Constructs bounds from corners already ordered on every axis.
    pub const fn new(min: Vector<T, N>, max: Vector<T, N>) -> Self {
        Self { min, max }
    }
}

impl<T: Number, const N: usize> From<Rectangle<T, N>> for RectangleBound<T, N> {
    fn from(rect: Rectangle<T, N>) -> Self {
        let end = rect.pos + rect.size;
        Self::new(rect.pos.min(end), rect.pos.max(end))
    }
}

impl<T: Number, const N: usize> From<RectangleBound<T, N>> for Rectangle<T, N> {
    fn from(bounds: RectangleBound<T, N>) -> Self {
        Self::new(bounds.min, bounds.max - bounds.min)
    }
}

impl<T: Number, const N: usize> RectangleBound<T, N> {
    pub fn from_pos_to_pos(min: Vector<T, N>, max: Vector<T, N>) -> Self {
        Self::from_corners_or_empty(min, max)
    }

    /// Checks containment in the coordinate system of the stored corners.
    pub fn is_inside(&self, point: Vector<T, N>) -> bool {
        self.contains_point(point)
    }

    pub fn is_outside(&self, point: Vector<T, N>) -> bool {
        !self.contains_point(point)
    }

    pub fn is_inside_inclusif(&self, point: Vector<T, N>) -> bool {
        self.contains_point_inclusive(point)
    }

    pub fn is_rect_inside(&self, other: impl RectangleGeometry<T, N>) -> bool {
        self.contains_rectangle(&other)
    }

    pub fn middle(&self) -> Vector<T, N> {
        self.center()
    }
}

impl<T: Number, const N: usize> GetPosition<T, N> for RectangleBound<T, N> {
    fn pos(&self) -> Vector<T, N> {
        self.min
    }
}

impl<T: Number, const N: usize> SetPosition<T, N> for RectangleBound<T, N> {
    fn set_pos(&mut self, pos: Vector<T, N>) -> bool {
        self.max = pos + self.size();
        self.min = pos;
        true
    }
}

impl<T: Number, const N: usize> GetSize<T, N> for RectangleBound<T, N> {
    fn size(&self) -> Vector<T, N> {
        self.max - self.min
    }
}

impl<T: Number, const N: usize> SetSize<T, N> for RectangleBound<T, N> {
    fn set_size(&mut self, size: Vector<T, N>) -> bool {
        if size.any(|axis| axis < T::ZERO) {
            return false;
        }
        self.max = self.min + size;
        true
    }
}

impl<T: Number, const N: usize> SetRectangle<T, N> for RectangleBound<T, N> {
    fn set_rect(&mut self, rect: Rectangle<T, N>) -> bool {
        if rect.size.any(|axis| axis < T::ZERO) {
            return false;
        }
        *self = Self::new(rect.pos, rect.pos + rect.size);
        true
    }
}

impl<T: Number, const N: usize> RectangleGeometry<T, N> for RectangleBound<T, N> {
    fn min_corner(&self) -> Vector<T, N> {
        self.min
    }

    fn max_corner(&self) -> Vector<T, N> {
        self.max
    }

    fn from_corners_or_empty(min: Vector<T, N>, max: Vector<T, N>) -> Self {
        Self::new(min, max.max(min))
    }
}

impl<T: Integer, const N: usize> IterIndex<T, N> for RectangleBound<T, N> {
    type IterIndex = RectangleIter<T, N>;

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
        let mut bounds = RectangleBound::from(rect);
        assert_eq!(bounds.rect(), rect);
        assert_eq!(bounds.iter_index().collect::<Vec<_>>(), rect.iter_index().collect::<Vec<_>>());
        assert_eq!(bounds.center(), rect.center());
        assert!(bounds.contains_rectangle(&rect2i(4, 6, 2, 2)));
        assert!(bounds.set_pos(vec2i(2, 3)));
        assert_eq!(bounds.max, vec2i(6, 9));
        assert!(!bounds.set_size(vec2i(-1, 2)));
        assert!(!bounds.set_rect(rect2i(0, 0, 1, -2)));
        assert_eq!(bounds.rect(), rect2i(2, 3, 4, 6));
        assert!(bounds.set_size(vec2i(3, 3)));
        bounds.crop(rect2i(3, 4, 4, 2));
        assert_eq!(bounds.rect(), rect2i(3, 4, 2, 2));
    }

    #[test]
    fn unsigned_disjoint_bounds_intersect_and_crop_to_empty() {
        let mut bounds = RectangleBound::from(rect2u(1, 1, 2, 2));
        let other = rect2u(4, 1, 2, 2);
        assert!(bounds.intersect(RectangleBound::from(other)).is_none());
        bounds.crop(other);
        assert!(bounds.is_empty());
    }
}

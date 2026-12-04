use super::*;

/// Geometric operations shared by position/size rectangles and min/max bounds.
///
/// Point queries use the coordinates of the rectangle's corners.
pub trait RectangleGeometry<T: Number, const N: usize>: GetSize<T, N> + Sized {
    fn min_corner(&self) -> Vector<T, N>;
    fn max_corner(&self) -> Vector<T, N>;

    /// Builds a rectangle from its corners, collapsing reversed axes to zero width.
    fn from_corners_or_empty(min: Vector<T, N>, max: Vector<T, N>) -> Self;

    /// Tests containment with the minimum included and the maximum excluded.
    fn contains_point(&self, point: Vector<T, N>) -> bool {
        self.min_corner().all_with(point, |min, point| point >= min)
            && self.max_corner().all_with(point, |max, point| point < max)
    }

    /// Tests containment with both corners included.
    fn contains_point_inclusive(&self, point: Vector<T, N>) -> bool {
        self.min_corner().all_with(point, |min, point| point >= min)
            && self.max_corner().all_with(point, |max, point| point <= max)
    }

    fn contains_rectangle(&self, other: &impl RectangleGeometry<T, N>) -> bool {
        self.contains_point(other.min_corner()) && self.contains_point_inclusive(other.max_corner())
    }

    fn center(&self) -> Vector<T, N> {
        self.min_corner() + self.size().map(|axis| axis.take_half())
    }

    fn is_empty(&self) -> bool {
        self.size().is_empty()
    }

    fn clamp_vector(&self, point: Vector<T, N>) -> Vector<T, N>
    where
        Vector<T, N>: Clamp,
    {
        point.clamp(self.min_corner(), self.max_corner())
    }

    fn intersect_or_empty(self, other: Self) -> Self
    where
        Vector<T, N>: Max + Min,
    {
        let min = self.min_corner().max(other.min_corner());
        let max = self.max_corner().min(other.max_corner());
        Self::from_corners_or_empty(min, max)
    }

    /// Returns the intersection if it has positive size on every axis.
    fn intersect(self, other: Self) -> Option<Self>
    where
        Vector<T, N>: Max + Min,
    {
        let intersection = self.intersect_or_empty(other);
        if intersection.is_empty() {
            None
        } else {
            Some(intersection)
        }
    }
}

impl<T: Number, const N: usize> RectangleGeometry<T, N> for Rectangle<T, N> {
    fn min_corner(&self) -> Vector<T, N> {
        self.pos
    }

    fn max_corner(&self) -> Vector<T, N> {
        self.pos + self.size
    }

    fn from_corners_or_empty(min: Vector<T, N>, max: Vector<T, N>) -> Self {
        Self::from_pos_to_pos(min, max)
    }
}

//! [`ISpatial`]: the common interface of the spatial data structures.
use super::*;

/// The common interface of the spatial data structures: values placed in a `N` dimensional space
/// of `P` coordinates, found by their key or with a rectangle.
///
/// | Type                             | Key                         | Where a value is               |
/// |----------------------------------|-----------------------------|--------------------------------|
/// | [`GridOf`], [`InfiniteGridOf`]   | its position                | in its cell (sized one)        |
/// | [`SpatialRectOf`], [`SpatialOf`] | the id of its entity        | in the rectangle of its entity |
///
/// [`IGrid`] extends it for the dense grids: a vector of values with a size.
///
/// ```
/// use hexga_core::prelude::*;
/// use hexga_math::prelude::*;
/// use hexga_spatial::prelude::*;
///
/// /// Works with every spatial data structure.
/// fn count_in<S: ISpatial<int, 2>>(spatial: &S, rect: Rect2i) -> usize {
///     spatial.query(rect).count()
/// }
///
/// let grid = Grid2::from_fn(vec2i(4, 4), |p| p.x);
/// assert_eq!(count_in(&grid, rect2i(1, 1, 2, 2)), 4);
///
/// let mut infinite = InfiniteGrid2::new();
/// infinite.insert(vec2i(-100, 7), 'a');
/// assert_eq!(count_in(&infinite, rect2i(-200, 0, 200, 10)), 1);
///
/// let mut entities = SpatialRect2i::new();
/// entities.insert(rect2i(2, 2, 3, 3), "tree");
/// // Touching counts for entities.
/// assert_eq!(count_in(&entities, rect2i(0, 0, 2, 2)), 1);
/// ```
pub trait ISpatial<P, const N: usize>: Length {
    /// How a value is found: its position in a grid, the id of its entity in a spatial.
    type Key: Copy;
    type Value;

    /// The value of the key. Same as [`Get::get`].
    fn value(&self, key: Self::Key) -> Option<&Self::Value>;
    /// The value of the key. Same as [`GetMut::get_mut`].
    fn value_mut(&mut self, key: Self::Key) -> Option<&mut Self::Value>;
    /// Where the value is: its cell in a grid (sized one), the rectangle of its entity in a spatial.
    fn rect_of(&self, key: Self::Key) -> Option<Rectangle<P, N>>;

    /// Every value, with its key.
    fn entries<'a>(&'a self) -> impl Iterator<Item = (Self::Key, &'a Self::Value)>
    where
        Self::Value: 'a;
    /// Every value, with its key.
    fn entries_mut<'a>(&'a mut self) -> impl Iterator<Item = (Self::Key, &'a mut Self::Value)>
    where
        Self::Value: 'a;

    /// The values in the rectangle, with their key:
    ///
    /// - in a grid, the cells inside it (its end excluded, like [`Rectangle::is_inside`]),
    /// - in a spatial, the entities overlapping it (touching it included).
    fn query<'a>(&'a self, rect: Rectangle<P, N>) -> impl Iterator<Item = (Self::Key, &'a Self::Value)>
    where
        Self::Value: 'a;
    /// The values in the rectangle, with their key (see [`ISpatial::query`]).
    fn query_mut<'a>(&'a mut self, rect: Rectangle<P, N>) -> impl Iterator<Item = (Self::Key, &'a mut Self::Value)>
    where
        Self::Value: 'a;

    /// The smallest rectangle containing every value, `None` when there is none.
    fn bounds(&self) -> Option<Rectangle<P, N>>
    where
        P: Number,
    {
        self.entries().filter_map(|(key, _)| self.rect_of(key)).reduce(rect_union)
    }
}

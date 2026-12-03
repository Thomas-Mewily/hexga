//! The common interface of the spatial data structures:
//! [`ISpatialRef`] reads them, [`ISpatialMut`] writes their values, and [`ISpatial`] owns them.
use super::*;

/// A key of a spatial data structure: the position of a cell in a grid, the id of an entity in a spatial...
pub trait ISpatialKey: Copy + Eq + Hash + fmt::Debug {}
impl<K> ISpatialKey for K where K: Copy + Eq + Hash + fmt::Debug {}

/// A value of a spatial data structure, with its key and where it is.
///
/// [`SpatialEntryRef`] and [`SpatialEntryMut`] borrow the value.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpatialEntry<P, K, V, const N: usize> {
    /// How the value is found: the position of its cell in a grid, the id of its entity in a spatial.
    pub id: K,
    /// Where the value is: its cell in a grid (sized one), the rectangle of its entity in a spatial.
    pub bounding_box: Rectangle<P, N>,
    pub value: V,
}

/// A [`SpatialEntry`] borrowing its value.
pub type SpatialEntryRef<'a, P, K, V, const N: usize> = SpatialEntry<P, K, &'a V, N>;
/// A [`SpatialEntry`] borrowing its value mutably.
pub type SpatialEntryMut<'a, P, K, V, const N: usize> = SpatialEntry<P, K, &'a mut V, N>;

impl<P, K, V, const N: usize> SpatialEntry<P, K, V, N> {
    pub const fn new(id: K, bounding_box: Rectangle<P, N>, value: V) -> Self {
        Self { id, bounding_box, value }
    }
}

/// Maps the value, keeping the key and where it is.
impl<P, K, V, const N: usize> Map for SpatialEntry<P, K, V, N> {
    type Item = V;

    fn map<F>(self, f: F) -> Self
    where
        F: FnMut(V) -> V,
    {
        self.map_into(f)
    }
}
/// Maps the value into another type, keeping the key and where it is.
impl<P, K, V, const N: usize> MapInto for SpatialEntry<P, K, V, N> {
    type Item = V;
    type WithType<R> = SpatialEntry<P, K, R, N>;

    fn map_into<F, R>(self, mut f: F) -> Self::WithType<R>
    where
        F: FnMut(V) -> R,
    {
        SpatialEntry::new(self.id, self.bounding_box, f(self.value))
    }
}

impl<'a, P, K, V, const N: usize> SpatialEntryRef<'a, P, K, V, N> {
    /// Owns a clone of the value.
    pub fn cloned(self) -> SpatialEntry<P, K, V, N>
    where
        V: Clone,
    {
        self.map_into(V::clone)
    }
}

// trait KeyUnique = ID

/// Reads a spatial data structure: values placed in a `N` dimensional space of `P` coordinates,
/// found by their key or in a rectangle. Several values can be at the same place.
///
/// | Type                             | Key                      | Where a value is               |
/// |----------------------------------|--------------------------|--------------------------------|
/// | [`GridOf`], [`InfiniteGridOf`]   | the position of its cell | in its cell (sized one)        |
/// | [`SpatialRectOf`], [`SpatialOf`] | the id of its entity     | in the rectangle of its entity |
///
/// [`ISpatialMut`] also writes the values, and [`ISpatial`] owns them.
/// [`IGrid`] extends them for the dense grids: a vector of values with a size.
///
/// ```
/// use hexga_core::prelude::*;
/// use hexga_math::prelude::*;
/// use hexga_spatial::prelude::*;
///
/// /// Works with every spatial data structure.
/// fn count_in<S: ISpatialRef<int, 2>>(spatial: &S, rect: Rect2i) -> usize {
///     spatial.iter_rect(rect).count()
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
/// let tree = entities.insert(rect2i(2, 2, 3, 3), "tree");
/// // Touching counts for entities.
/// assert_eq!(count_in(&entities, rect2i(0, 0, 2, 2)), 1);
///
/// // An entry: the key, where the value is, and the value.
/// let entry = entities.at(tree).next().unwrap();
/// assert_eq!((entry.id, entry.bounding_box, *entry.value), (tree, rect2i(2, 2, 3, 3), "tree"));
/// ```
pub trait ISpatialRef<P, const N: usize>: Length {
    /// How a value is found: the position of its cell in a grid, the id of its entity in a spatial.
    type Key: ISpatialKey;
    type Value;

    /// The values of the key, with where they are.
    ///
    /// At most one for the data structures of this crate: their keys are unique.
    fn at<'a>(&'a self, key: Self::Key) -> impl Iterator<Item = SpatialEntryRef<'a, P, Self::Key, Self::Value, N>>
    where
        Self::Value: 'a;

    /// Where the values of the key are: its cell in a grid (sized one), the rectangle of its entity in a spatial.
    fn rect_of(&self, key: Self::Key) -> Option<Rectangle<P, N>>;

    /// Every value, with its key and where it is.
    fn entries<'a>(&'a self) -> impl Iterator<Item = SpatialEntryRef<'a, P, Self::Key, Self::Value, N>>
    where
        Self::Value: 'a;

    /// The values in the rectangle:
    ///
    /// - in a grid, the cells inside it (its end excluded, like [`Rectangle::is_inside`]),
    /// - in a spatial, the entities overlapping it (touching it included).
    fn iter_rect<'a>(&'a self, rect: Rectangle<P, N>) -> impl Iterator<Item = SpatialEntryRef<'a, P, Self::Key, Self::Value, N>>
    where
        Self::Value: 'a;

    /// The smallest rectangle containing every value, `None` when there is none.
    fn bounding_box(&self) -> Option<Rectangle<P, N>>
    where
        P: Number,
    {
        self.entries().map(|entry| entry.bounding_box).reduce(rect_union)
    }
    /// The smallest rectangle containing the values of the keys, `None` when there is none.
    fn bounding_box_of<I>(&self, keys: I) -> Option<Rectangle<P, N>>
    where
        I: IntoIterator<Item = Self::Key>,
        P: Number,
    {
        keys.into_iter().filter_map(|key| self.rect_of(key)).reduce(rect_union)
    }
}

/// Writes the values of a spatial data structure (not where they are), see [`ISpatialRef`].
pub trait ISpatialMut<P, const N: usize>: ISpatialRef<P, N> {
    /// The values of the key, with where they are (see [`ISpatialRef::at`]).
    fn at_mut<'a>(&'a mut self, key: Self::Key) -> impl Iterator<Item = SpatialEntryMut<'a, P, Self::Key, Self::Value, N>>
    where
        Self::Value: 'a;

    /// Every value, with its key and where it is.
    fn entries_mut<'a>(&'a mut self) -> impl Iterator<Item = SpatialEntryMut<'a, P, Self::Key, Self::Value, N>>
    where
        Self::Value: 'a;

    /// The values in the rectangle (see [`ISpatialRef::iter_rect`]).
    fn iter_rect_mut<'a>(&'a mut self, rect: Rectangle<P, N>) -> impl Iterator<Item = SpatialEntryMut<'a, P, Self::Key, Self::Value, N>>
    where
        Self::Value: 'a;
}

/// A spatial data structure owning its values: [`ISpatialMut`], and [`IntoIterator`] moves its entries out.
///
/// Implemented for every [`ISpatialMut`] iterating over its [`SpatialEntry`]s.
pub trait ISpatial<P, const N: usize>:
    ISpatialMut<P, N> + IntoIterator<Item = SpatialEntry<P, <Self as ISpatialRef<P, N>>::Key, <Self as ISpatialRef<P, N>>::Value, N>>
{
}

impl<S, P, const N: usize> ISpatial<P, N> for S where
    S: ISpatialMut<P, N> + IntoIterator<Item = SpatialEntry<P, <S as ISpatialRef<P, N>>::Key, <S as ISpatialRef<P, N>>::Value, N>>
{
}

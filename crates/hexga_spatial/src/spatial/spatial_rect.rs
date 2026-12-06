//! [`SpatialRectOf`]: entities with a rectangle and a value.
use super::*;

/// Entities with a rectangle and a value ([`SpatialEntityRect`]), found by their id or with a rectangle.
///
/// - `T`: the value of an entity.
/// - `P`: the coordinates, a float or an integer.
/// - `A`: how the queries are accelerated, a zero sized marker ([`SpatialAccelerationDefault`] by default, [`SpatialHashGrid`], [`SpatialTreeBi`], [`SpatialTreeR`], [`SpatialLinear`]).
///
/// For entities that move often, [`SpatialOf`] moves them less often in the index.
///
/// The default storage is [`GenVecOf`]. Supply a [`GenStorage`] implementation to change it.
/// Serialized as the entity storage only: the acceleration is an implementation detail, rebuilt when deserializing.
///
/// ```
/// use hexga_core::prelude::*;
/// use hexga_math::prelude::*;
/// use hexga_spatial::prelude::*;
///
/// let mut world = SpatialRect2::<&str>::new();
/// let player = world.insert(rect2(0., 0., 1., 2.), "player");
/// let tree = world.insert(rect2(10., 0., 2., 5.), "tree");
///
/// // A query: a view, cropped to a rectangle.
/// let mut view = world.view();
/// view.crop(rect2(-1., -1., 3., 3.));
/// let near: Vec<_> = view.into_iter().map(|entity| *entity.value()).collect();
/// assert_eq!(near, ["player"]);
///
/// world.translate(player, vec2(9., 0.));
/// // On the border of both: touching counts.
/// assert_eq!(world.query_point(vec2(10., 1.)).count(), 2);
/// assert_eq!(world.remove(tree).map(|e| e.value), Some("tree"));
/// ```
pub type SpatialRectOf<T, P, const N: usize, A = SpatialAccelerationDefault, Gen = Generation, Storage = GenVecOf<SpatialEntityRect<T, P, N>, Gen>> =
    SpatialEntitiesOf<SpatialEntityRect<T, P, N>, P, N, A, Gen, Storage>;

/// The id of an entity of a [`SpatialRectOf`]. It stays valid until the entity is removed, also after a serialization.
pub type SpatialRectID<T, P, const N: usize, Gen = Generation> = GenIDOf<SpatialEntityRect<T, P, N>, Gen>;

pub type SpatialRect<T, const N: usize, A = SpatialAccelerationDefault> = SpatialRectOf<T, float, N, A>;
pub type SpatialRect1<T> = SpatialRect<T, 1>;
pub type SpatialRect2<T> = SpatialRect<T, 2>;
pub type SpatialRect3<T> = SpatialRect<T, 3>;
pub type SpatialRect4<T> = SpatialRect<T, 4>;

/// With integer coordinates.
pub type SpatialRectInt<T, const N: usize, A = SpatialAccelerationDefault> = SpatialRectOf<T, int, N, A>;
pub type SpatialRect1i<T> = SpatialRectInt<T, 1>;
pub type SpatialRect2i<T> = SpatialRectInt<T, 2>;
pub type SpatialRect3i<T> = SpatialRectInt<T, 3>;
pub type SpatialRect4i<T> = SpatialRectInt<T, 4>;

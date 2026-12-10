//! [`SpatialOf`]: entities with a rectangle and a value.
use super::*;

/// Entities with a rectangle and a value ([`SpatialEntity`]), found by their id or with a rectangle.
///
/// - `T`: the value of an entity.
/// - `P`: the coordinates, a float or an integer.
/// - `A`: how the queries are accelerated, a zero sized marker ([`SpatialAccelerationDefault`] by default, [`SpatialHashGrid`], [`SpatialTreeBi`], [`SpatialTreeR`], [`SpatialLinear`]).
///
/// The default storage is [`GenVecOf`]. Supply a [`GenStorage`] implementation to change it.
/// Serialized as the entity storage only: the acceleration is an implementation detail, rebuilt when deserializing.
///
/// ```
/// use hexga_core::prelude::*;
/// use hexga_math::prelude::*;
/// use hexga_spatial::prelude::*;
///
/// let mut world = Spatial2::<&str>::new();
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
pub type SpatialOf<T, P, const N: usize, A = SpatialAccelerationDefault, Gen = Generation, Storage = GenVecOf<SpatialEntity<T, P, N>, Gen>, Edit = ()> =
    SpatialEntitiesOf<T, P, N, A, Gen, Storage, Edit>;

/// The id of an entity of a [`SpatialOf`]. It stays valid until the entity is removed, also after a serialization.
pub type SpatialID<T, P, const N: usize, Gen = Generation> = GenIDOf<SpatialEntity<T, P, N>, Gen>;

/// With a custom precision `P`.
pub type Spatial1Of<T, P, A = SpatialAccelerationDefault> = SpatialOf<T, P, 1, A>;
pub type Spatial2Of<T, P, A = SpatialAccelerationDefault> = SpatialOf<T, P, 2, A>;
pub type Spatial3Of<T, P, A = SpatialAccelerationDefault> = SpatialOf<T, P, 3, A>;
pub type Spatial4Of<T, P, A = SpatialAccelerationDefault> = SpatialOf<T, P, 4, A>;

pub type Spatial<T, const N: usize, A = SpatialAccelerationDefault> = SpatialOf<T, float, N, A>;
pub type Spatial1<T> = Spatial<T, 1>;
pub type Spatial2<T> = Spatial<T, 2>;
pub type Spatial3<T> = Spatial<T, 3>;
pub type Spatial4<T> = Spatial<T, 4>;

/// With integer coordinates.
pub type SpatialInt<T, const N: usize, A = SpatialAccelerationDefault> = SpatialOf<T, int, N, A>;
pub type Spatial1i<T> = SpatialInt<T, 1>;
pub type Spatial2i<T> = SpatialInt<T, 2>;
pub type Spatial3i<T> = SpatialInt<T, 3>;
pub type Spatial4i<T> = SpatialInt<T, 4>;

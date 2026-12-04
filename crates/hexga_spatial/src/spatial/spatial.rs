//! [`SpatialOf`]: entities with a rectangle, a value and a speed, for entities that move often.
use super::*;

/// Entities with a rectangle, a value and a speed ([`SpatialEntity`]): a [`SpatialRectOf`] for entities that move often.
///
/// The index keeps a margin of `speed` around the rectangle of each entity (`speed` is about the distance it moves per second, `0` by default).
/// Moving an entity inside its margin doesn't move it in the index, which costs a bit:
/// a larger margin means fewer moves in the index, but more candidates to check in a query.
///
/// ```
/// use hexga_core::prelude::*;
/// use hexga_math::prelude::*;
/// use hexga_spatial::prelude::*;
///
/// let mut world = Spatial2::<&str>::new();
/// world.insert(rect2(5., -1., 1., 2.), "wall");
/// // Moves about 30 units per second.
/// let bullet = world.insert_with_speed(rect2(0., 0., 0.1, 0.1), 30., "bullet");
///
/// let mut frames = 0;
/// // The entities overlapping the bullet: a view, cropped.
/// let alone = |world: &Spatial2<&str>| {
///     let mut view = world.view();
///     view.crop(world.rect(bullet).unwrap());
///     view.into_iter().all(|entity| entity.key == bullet)
/// };
/// while alone(&world) {
///     world.translate(bullet, vec2(0.5, 0.));
///     frames += 1;
/// }
/// assert_eq!(frames, 10);
/// ```
pub type SpatialOf<T, P, const N: usize, A = SpatialAccelerationDefault, Gen = Generation, Storage = GenVecOf<SpatialEntity<T, P, N>, Gen>> =
    SpatialEntitiesOf<SpatialEntity<T, P, N>, P, N, A, Gen, Storage>;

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

impl<T, P, const N: usize, A, Gen, Storage> SpatialOf<T, P, N, A, Gen, Storage>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<T, P, N>, Gen>,
{
    /// Inserts an entity moving about `speed` per second: the margin kept around it in the index.
    pub fn insert_with_speed(&mut self, rect: Rectangle<P, N>, speed: P, value: T) -> SpatialID<T, P, N, Gen> {
        self.insert_entity(SpatialEntity::new(rect, value).with_speed(speed))
    }
    pub fn speed(&self, id: SpatialID<T, P, N, Gen>) -> Option<P> {
        self.entity(id).map(|entity| entity.speed)
    }
    /// Changes the speed of the entity, and its margin in the index. Returns `false` if there is no such entity.
    pub fn set_speed(&mut self, id: SpatialID<T, P, N, Gen>, speed: P) -> bool {
        self.update(id, |entity| entity.speed = speed)
    }
}

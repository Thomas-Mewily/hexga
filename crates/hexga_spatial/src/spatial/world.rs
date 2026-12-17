//! [`SpatialWorld`]: a spatial structure changed only through a [`SpatialPolicy`] that decides how an
//! entity is inserted, moved and removed, and when it fails.
use super::*;

/// Decides how the entities of a spatial `S` are inserted, moved and removed, and when it fails, in a [`SpatialWorld`].
///
/// The policy is also the context: it keeps any data it needs (settings, counters, events...), read and changed
/// with [`SpatialWorld::policy`] and [`SpatialWorld::policy_mut`].
///
/// A policy can refuse a change (an overlap, a full world...) with its [`SpatialPolicy::Error`], change it (snap to a
/// grid, clamp in bounds...), or update its own data (a counter, an event list...). [`SpatialPolicyDefault`] does what
/// the spatial does.
pub trait SpatialPolicy<S> {
    /// Identifies an entity.
    type Key;
    type Value;
    /// Where an entity is.
    type Hitbox;
    type Error;

    /// Inserts a value at `hitbox`. On a failure, the value is given back with the error.
    fn insert(&mut self, spatial: &mut S, hitbox: Self::Hitbox, value: Self::Value) -> Result<Self::Key, (Self::Error, Self::Value)>;
    /// Moves the entity `key` to `hitbox`.
    fn move_to(&mut self, spatial: &mut S, key: Self::Key, hitbox: Self::Hitbox) -> Result<(), Self::Error>;
    /// Removes the entity `key`, and gives its value.
    fn remove(&mut self, spatial: &mut S, key: Self::Key) -> Result<Self::Value, Self::Error>;
}

/// The error of [`SpatialPolicyDefault`] (and of the policies built on it): the entity doesn't exist.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum SpatialPolicyError {
    /// No entity with this key.
    NotFound,
}

/// Does what the spatial does: never refuses an insertion, fails only on a missing entity.
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash, Debug)]
pub struct SpatialPolicyDefault;

impl<E, P, const N: usize, A, Gen, Storage, Edit> SpatialPolicy<SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>> for SpatialPolicyDefault
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    type Key = GenIDOf<SpatialEntity<E, P, N>, Gen>;
    type Value = E;
    type Hitbox = RectOf<P, N>;
    type Error = SpatialPolicyError;

    fn insert(&mut self, spatial: &mut SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>, hitbox: RectOf<P, N>, value: E) -> Result<Self::Key, (Self::Error, E)> {
        Ok(spatial.insert(hitbox, value))
    }
    fn move_to(&mut self, spatial: &mut SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>, key: Self::Key, hitbox: RectOf<P, N>) -> Result<(), Self::Error> {
        spatial.set_rect(key, hitbox).then_some(()).ok_or(SpatialPolicyError::NotFound)
    }
    fn remove(&mut self, spatial: &mut SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>, key: Self::Key) -> Result<E, Self::Error> {
        spatial.remove(key).map(SpatialEntity::into_value).ok_or(SpatialPolicyError::NotFound)
    }
}

/// Refuses an insertion or a move overlapping another entity (touching is allowed): no two entities ever overlap,
/// and an entity can't take the place of another.
///
/// Checks the destination only: a move jumping over an entity is allowed (move in small steps to prevent it).
///
/// ```rust
/// use hexga_core::prelude::*;
/// use hexga_math::prelude::*;
/// use hexga_spatial::prelude::*;
/// use hexga_spatial::{SpatialPolicyNoOverlap, SpatialPolicyNoOverlapError, SpatialWorld};
///
/// let mut world = SpatialWorld::new(SpatialInt::<char, 2>::new(), SpatialPolicyNoOverlap);
/// let a = world.insert(rect2i(0, 0, 2, 2), 'a').unwrap();
/// let b = world.insert(rect2i(2, 0, 2, 2), 'b').unwrap(); // touching: allowed
/// assert!(world.insert(rect2i(1, 1, 2, 2), 'c').is_err());
/// assert_eq!(world.move_to(a, rect2i(1, 0, 2, 2)), Err(SpatialPolicyNoOverlapError::Overlap(b)));
/// assert_eq!(world.move_to(a, rect2i(0, 5, 2, 2)), Ok(()));
/// ```
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash, Debug)]
pub struct SpatialPolicyNoOverlap;

/// The error of [`SpatialPolicyNoOverlap`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum SpatialPolicyNoOverlapError<K> {
    /// No entity with this key.
    NotFound,
    /// The destination overlaps this entity.
    Overlap(K),
}

/// An entry other than `except` whose bounding box overlaps `rect` (touching is not overlapping), the first one found.
pub(crate) fn first_overlapping<S, K, V, H, P, const N: usize>(spatial: &S, rect: RectOf<P, N>, except: Option<K>) -> Option<K>
where
    S: ISpatialGetView<K, V, H, P, N>,
    K: SpatialKey,
    H: SpatialHitbox<P, N>,
    P: Number,
{
    let mut view = spatial.view();
    view.crop(rect);
    let mut entries = view.iter_non_determinist().map(|entry| (entry.key(), entry.bounding_box()));
    let found = entries.find(|&(key, other)| {
        Some(key) != except && (0..N).all(|axis| rect.pos[axis] < other.pos[axis] + other.size[axis] && other.pos[axis] < rect.pos[axis] + rect.size[axis])
    });
    found.map(|(key, _)| key)
}

impl<E, P, const N: usize, A, Gen, Storage, Edit> SpatialPolicy<SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>> for SpatialPolicyNoOverlap
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    type Key = GenIDOf<SpatialEntity<E, P, N>, Gen>;
    type Value = E;
    type Hitbox = RectOf<P, N>;
    type Error = SpatialPolicyNoOverlapError<GenIDOf<SpatialEntity<E, P, N>, Gen>>;

    fn insert(&mut self, spatial: &mut SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>, hitbox: RectOf<P, N>, value: E) -> Result<Self::Key, (Self::Error, E)> {
        match first_overlapping(spatial, hitbox, None) {
            Some(other) => Err((SpatialPolicyNoOverlapError::Overlap(other), value)),
            None => Ok(spatial.insert(hitbox, value)),
        }
    }
    fn move_to(&mut self, spatial: &mut SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>, key: Self::Key, hitbox: RectOf<P, N>) -> Result<(), Self::Error> {
        if spatial.entity(key).is_none() {
            return Err(SpatialPolicyNoOverlapError::NotFound);
        }
        if let Some(other) = first_overlapping(spatial, hitbox, Some(key)) {
            return Err(SpatialPolicyNoOverlapError::Overlap(other));
        }
        spatial.set_rect(key, hitbox);
        Ok(())
    }
    fn remove(&mut self, spatial: &mut SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>, key: Self::Key) -> Result<E, Self::Error> {
        spatial.remove(key).map(SpatialEntity::into_value).ok_or(SpatialPolicyNoOverlapError::NotFound)
    }
}

/// A spatial structure `S` changed only through its [`SpatialPolicy`] (which keeps any data it needs: settings,
/// counters, events...): [`Self::insert`], [`Self::move_to`] and [`Self::remove`] can be
/// refused or adapted by it.
///
/// The spatial is read only from outside ([`Self::spatial`]): every change goes through the policy. The policy
/// can be read and changed freely.
#[derive(Clone, Default, Debug)]
pub struct SpatialWorld<S, Policy = SpatialPolicyDefault> {
    spatial: S,
    policy: Policy,
}

impl<S, Policy> SpatialWorld<S, Policy> {
    pub const fn new(spatial: S, policy: Policy) -> Self {
        Self { spatial, policy }
    }

    /// The spatial, read only: it changes through the policy.
    pub fn spatial(&self) -> &S {
        &self.spatial
    }
    pub fn policy(&self) -> &Policy {
        &self.policy
    }
    pub fn policy_mut(&mut self) -> &mut Policy {
        &mut self.policy
    }
    /// The spatial and the policy.
    pub fn into_parts(self) -> (S, Policy) {
        (self.spatial, self.policy)
    }

    /// Inserts a value at `hitbox`, if the policy accepts it: else the value is given back with the error.
    pub fn insert(&mut self, hitbox: Policy::Hitbox, value: Policy::Value) -> Result<Policy::Key, (Policy::Error, Policy::Value)>
    where
        Policy: SpatialPolicy<S>,
    {
        self.policy.insert(&mut self.spatial, hitbox, value)
    }
    /// Moves the entity `key` to `hitbox`, if the policy accepts it.
    pub fn move_to(&mut self, key: Policy::Key, hitbox: Policy::Hitbox) -> Result<(), Policy::Error>
    where
        Policy: SpatialPolicy<S>,
    {
        self.policy.move_to(&mut self.spatial, key, hitbox)
    }
    /// Removes the entity `key`, if the policy accepts it, and gives its value.
    pub fn remove(&mut self, key: Policy::Key) -> Result<Policy::Value, Policy::Error>
    where
        Policy: SpatialPolicy<S>,
    {
        self.policy.remove(&mut self.spatial, key)
    }
}

impl<S, Policy> Deref for SpatialWorld<S, Policy> {
    type Target = S;
    /// The spatial, read only.
    fn deref(&self) -> &S {
        &self.spatial
    }
}

/// The views of the spatial. Changing a value can't move its entity, so it doesn't go through the policy: but there is no
/// moving view ([`ISpatialGetViewMove`]), use [`SpatialWorld::move_to`].
impl<S, Policy, K, V, H, T, const N: usize> ISpatialGetView<K, V, H, T, N> for SpatialWorld<S, Policy>
where
    S: ISpatialGetView<K, V, H, T, N>,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type View<'a>
        = S::View<'a>
    where
        Self: 'a,
        V: 'a,
        H: 'a;
    fn view<'a>(&'a self) -> Self::View<'a> {
        self.spatial.view()
    }
}
impl<S, Policy, K, V, H, T, const N: usize> ISpatialGetViewMut<K, V, H, T, N> for SpatialWorld<S, Policy>
where
    S: ISpatialGetViewMut<K, V, H, T, N>,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type ViewMut<'a>
        = S::ViewMut<'a>
    where
        Self: 'a,
        V: 'a,
        H: 'a;
    fn view_mut<'a>(&'a mut self) -> Self::ViewMut<'a> {
        self.spatial.view_mut()
    }
}
/// The entries moved out.
impl<S, Policy> IntoIterator for SpatialWorld<S, Policy>
where
    S: IntoIterator,
{
    type Item = S::Item;
    type IntoIter = S::IntoIter;
    fn into_iter(self) -> Self::IntoIter {
        self.spatial.into_iter()
    }
}

/// The values, by key: changing a value can't move its entity, so it doesn't go through the policy.
impl<K, S, Policy> CollectionIndex<K> for SpatialWorld<S, Policy>
where
    S: CollectionIndex<K>,
{
    type Output = S::Output;
    type Ref<'a>
        = S::Ref<'a>
    where
        Self: 'a,
        Self::Output: 'a;
}
impl<K, S, Policy> CollectionIndexMut<K> for SpatialWorld<S, Policy>
where
    S: CollectionIndexMut<K>,
{
    type OutputMut = S::OutputMut;
    type RefMut<'a>
        = S::RefMut<'a>
    where
        Self: 'a,
        Self::OutputMut: 'a;
}
impl<K, S, Policy> Get<K> for SpatialWorld<S, Policy>
where
    S: Get<K>,
{
    fn get<'a>(&'a self, key: K) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        self.spatial.get(key)
    }
}
impl<K, S, Policy> GetMut<K> for SpatialWorld<S, Policy>
where
    S: GetMut<K>,
{
    fn get_mut<'a>(&'a mut self, key: K) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        self.spatial.get_mut(key)
    }
}
impl<K, S, Policy> Index<K> for SpatialWorld<S, Policy>
where
    S: Index<K>,
{
    type Output = S::Output;
    fn index(&self, key: K) -> &S::Output {
        &self.spatial[key]
    }
}
impl<K, S, Policy> IndexMut<K> for SpatialWorld<S, Policy>
where
    S: IndexMut<K>,
{
    fn index_mut(&mut self, key: K) -> &mut S::Output {
        &mut self.spatial[key]
    }
}

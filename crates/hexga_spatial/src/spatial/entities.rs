//! [`SpatialEntitiesOf`]: entities with an id, and quick queries of the ones in a rectangle.
use super::*;

// TODO: review it

mod ispatial;
pub use ispatial::{SpatialEntitiesIter, SpatialEntitiesIterMut, SpatialEntitiesView, SpatialEntitiesViewMove, SpatialEntitiesViewMut};

mod nearest;
pub use nearest::{SpatialEntitiesIntoNearest, SpatialEntitiesNearestMut, SpatialEntitiesNearestRef};

/// Entities ([`SpatialEntity`]: a rectangle and a value) with an id: quickly finds the ones in a rectangle, even when they move.
///
/// The base of [`SpatialOf`]: use it instead.
///
/// - `E`: the value of an entity.
/// - `P`: the coordinates, a float or an integer.
/// - `A`: how the queries are accelerated, a zero sized marker ([`SpatialAccelerationDefault`] by default, [`SpatialHashGrid`], [`SpatialTreeBi`], [`SpatialTreeR`], [`SpatialLinear`]).
/// - `Gen`: the generation of the ids ([`Generation`] by default).
///
/// - `Storage`: a [`GenStorage`] implementation. Defaults to [`GenVecOf`].
///
/// The acceleration is rebuilt from the stored entities when deserializing.
///
/// ```
/// use hexga_generational::prelude::GenSeqDense;
/// use hexga_math::prelude::*;
/// use hexga_spatial::{prelude::*, spatial::SpatialLinear};
///
/// type Entity = SpatialEntity<&'static str, float, 2>;
/// type World = SpatialEntitiesOf<&'static str, float, 2, SpatialLinear, u32, GenSeqDense<Entity>>;
/// let mut world = World::new();
/// let id = world.insert(rect2(0., 0., 2., 2.), "entity");
/// assert_eq!(world.query_point(vec2(1., 1.)).next().unwrap().key(), id);
/// ```
pub struct SpatialEntitiesOf<E, P, const N: usize, A = SpatialAccelerationDefault, Gen = Generation, Storage = GenVecOf<SpatialEntity<E, P, N>, Gen>>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    entities: Storage,
    entity_type: PhantomData<(SpatialEntity<E, P, N>, Gen)>,
    index: A::Index<P, N>,
}

/// Moves the entity at `slot` in the index, if its rectangle changed from `old` to `rect`.
///
/// The one rule shared by [`SpatialEntitiesOf::set_rect`] and the entries of a moving view.
fn reindex<P, const N: usize, I>(index: &mut I, slot: usize, old: Rectangle<P, N>, rect: Rectangle<P, N>)
where
    P: Number,
    I: SpatialIndexMove<usize, P, N>,
{
    if old != rect {
        index.move_to(slot, old, rect);
    }
}

impl<E, P, const N: usize, A, Gen, Storage> SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    pub fn new() -> Self {
        Self::from_entities(Storage::default())
    }

    /// Without entity, with this acceleration index: its settings, like the size of the cells of a
    /// [`SpatialHashGridRuntime`].
    pub fn with_index(index: A::Index<P, N>) -> Self {
        Self::from_entities_with_index(Storage::default(), index)
    }

    /// Builds the acceleration for the entities, keeping their ids.
    pub fn from_entities(entities: Storage) -> Self {
        Self::from_entities_with_index(entities, Default::default())
    }

    /// Builds the acceleration for the entities in this index (emptied first), keeping their ids.
    pub fn from_entities_with_index(entities: Storage, mut index: A::Index<P, N>) -> Self {
        index.clear();
        let mut spatial = Self {
            entities,
            entity_type: PhantomData,
            index,
        };
        for (id, entity) in spatial.entities.iter_mut() {
            spatial.index.insert(id.index(), entity.rect());
        }
        spatial
    }
    pub fn into_entities(self) -> Storage {
        self.entities
    }

    /// The acceleration index, read only.
    pub fn index(&self) -> &A::Index<P, N> {
        &self.index
    }
    /// Replaces the acceleration index (to change its settings, like the size of the cells of a
    /// [`SpatialHashGridRuntime`]), and puts every entity in it. The ids don't change.
    pub fn set_index(&mut self, index: A::Index<P, N>) {
        let entities = std::mem::take(&mut self.entities);
        *self = Self::from_entities_with_index(entities, index);
    }
    /// The entities, read only: their rectangle changes with [`Self::set_rect`].
    pub fn entities(&self) -> &Storage {
        &self.entities
    }

    pub fn insert(&mut self, rect: Rectangle<P, N>, value: E) -> GenIDOf<SpatialEntity<E, P, N>, Gen> {
        self.insert_entity(SpatialEntity::new(rect, value))
    }
    pub fn insert_entity(&mut self, entity: SpatialEntity<E, P, N>) -> GenIDOf<SpatialEntity<E, P, N>, Gen> {
        let rect = entity.rect();
        let id = self.entities.push(entity);
        self.index.insert(id.index(), rect);
        id
    }
    pub fn remove(&mut self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>) -> Option<SpatialEntity<E, P, N>> {
        let entity = self.entities.remove(id)?;
        self.index.remove(id.index(), entity.rect());
        Some(entity)
    }

    pub fn entity(&self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>) -> Option<&SpatialEntity<E, P, N>> {
        self.entities.get_value(id)
    }
    pub fn rect(&self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>) -> Option<Rectangle<P, N>> {
        self.entity(id).map(|entity| entity.rect())
    }

    /// Moves and/or resizes the entity. Returns `false` if there is no such entity.
    pub fn set_rect(&mut self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>, rect: Rectangle<P, N>) -> bool {
        let Some(entity) = self.entities.get_value_mut(id) else {
            return false;
        };
        let old = std::mem::replace(&mut entity.rect, rect);
        reindex(&mut self.index, id.index(), old, rect);
        true
    }
    /// Moves the entity to `pos`, keeping its size. Returns `false` if there is no such entity.
    pub fn set_pos(&mut self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>, pos: Vector<P, N>) -> bool {
        match self.rect(id) {
            Some(rect) => self.set_rect(id, Rectangle::new(pos, rect.size)),
            None => false,
        }
    }
    /// Moves the entity by `delta`. Returns `false` if there is no such entity.
    pub fn translate(&mut self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>, delta: Vector<P, N>) -> bool {
        match self.rect(id) {
            Some(rect) => self.set_rect(id, Rectangle::new(rect.pos + delta, rect.size)),
            None => false,
        }
    }

    /// The slots that can overlap the rectangle, sorted and without duplicate.
    fn candidates(&self, rect: Rectangle<P, N>) -> Vec<usize> {
        let mut slots: Vec<usize> = self.index.query_intersect_rect_non_determinist(rect).collect();
        slots.sort_unstable();
        slots.dedup();
        slots
    }

    /// The entities containing the point (their border included), ordered by slot.
    pub fn query_point(&self, pos: Vector<P, N>) -> SpatialEntitiesIter<'_, E, P, N, Gen, Storage> {
        let mut view = self.view();
        view.crop(Rectangle::new(pos, Vector::ZERO));
        view.into_iter()
    }

    pub fn ids(&self) -> impl Iterator<Item = GenIDOf<SpatialEntity<E, P, N>, Gen>> {
        self.entities.iter().map(|(id, _)| id)
    }

    /// The smallest rectangle containing every entity, `None` when there is none.
    pub fn bounding_box(&self) -> Option<Rectangle<P, N>> {
        self.entities.iter().map(|(_, entity)| entity.rect()).reduce(rect_union)
    }

    /// Removes the entities whose value matches `filter`, and gives them (with their id and rectangle), lazily:
    /// like [`Vec::extract_if`]. The value can be changed by `filter`, whether removed or not (its rectangle can't).
    ///
    /// The entities are visited in storage order. An entity not visited yet when the iterator is dropped stays.
    ///
    /// ```rust
    /// use hexga_core::prelude::*;
    /// use hexga_math::prelude::*;
    /// use hexga_spatial::prelude::*;
    ///
    /// let mut world: SpatialInt<i32, 2> = (0..6).map(|i| (rect2i(i, 0, 1, 1), i)).collect();
    /// let odd: Vec<i32> = world.extract_if(|value| *value % 2 == 1).map(|entry| entry.value).collect();
    /// assert_eq!(odd, [1, 3, 5]);
    /// assert_eq!(world.len(), 3);
    /// ```
    pub fn extract_if<F>(&mut self, filter: F) -> SpatialExtractIf<'_, E, P, N, A, Gen, Storage, F>
    where
        F: FnMut(&mut E) -> bool,
    {
        let ids = self.ids().collect::<Vec<_>>().into_iter();
        SpatialExtractIf { spatial: self, ids, filter }
    }

    /// Keeps only the entities whose value matches `keep`, which can change it: like [`Vec::retain_mut`].
    pub fn retain_mut<F>(&mut self, mut keep: F)
    where
        F: FnMut(&mut E) -> bool,
    {
        self.extract_if(|value| !keep(value)).for_each(drop);
    }
    /// Keeps only the entities whose value matches `keep`: like [`Vec::retain`].
    pub fn retain<F>(&mut self, mut keep: F)
    where
        F: FnMut(&E) -> bool,
    {
        self.retain_mut(|value| keep(value));
    }
}

/// The entry of an entity: its id, its value, its rectangle (its hitbox and its bounding box).
fn entry_ref<E, P, const N: usize, Gen>((id, entity): (GenIDOf<SpatialEntity<E, P, N>, Gen>, &SpatialEntity<E, P, N>)) -> SpatialEntryRef<'_, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Rectangle<P, N>, P, N>
where
    P: Number,
    Gen: GenerationalIndex,
{
    let rect = entity.hitbox();
    SpatialEntryOf::new_with_bounding_box(id, entity.value(), rect, *rect)
}
fn entry_mut<E, P, const N: usize, Gen>((id, entity): (GenIDOf<SpatialEntity<E, P, N>, Gen>, &mut SpatialEntity<E, P, N>)) -> SpatialEntryMut<'_, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Rectangle<P, N>, P, N>
where
    P: Number,
    Gen: GenerationalIndex,
{
    let (rect, value) = entity.rect_and_value_mut();
    let rect: &Rectangle<P, N> = rect;
    SpatialEntryOf::new_with_bounding_box(id, value, rect, *rect)
}
fn entry_owned<E, P, const N: usize, Gen>((id, entity): (GenIDOf<SpatialEntity<E, P, N>, Gen>, SpatialEntity<E, P, N>)) -> SpatialEntry<GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Rectangle<P, N>, P, N>
where
    P: Number,
    Gen: GenerationalIndex,
{
    let rect = entity.rect();
    SpatialEntry::new_with_bounding_box(id, entity.into_value(), rect, rect)
}
/// The entry of an entity of a moving view: moved in the index (see [`reindex`]) when dropped, if its rectangle changed.
fn entry_move<'a, E, P, const N: usize, I, Gen>(
    index: &'a mut I,
    id: GenIDOf<SpatialEntity<E, P, N>, Gen>,
    entity: &'a mut SpatialEntity<E, P, N>,
) -> SpatialEntryMove<'a, I, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Rectangle<P, N>, P, N>
where
    P: Number,
    I: SpatialIndexMove<GenIDOf<SpatialEntity<E, P, N>, Gen>, P, N>,
    Gen: GenerationalIndex,
{
    let old = entity.rect();
    let (rect, value) = entity.rect_and_value_mut();
    SpatialEntryMove::with_indexed(id, value, rect, old, index)
}

/// An index of the slots of the entities moves an entity by its id.
impl<I, E, Gen, P, const N: usize> SpatialIndexMove<GenIDOf<SpatialEntity<E, P, N>, Gen>, P, N> for I
where
    I: SpatialIndexMove<usize, P, N>,
    Gen: GenerationalIndex,
    P: Number,
{
    fn move_to<H>(&mut self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>, old: H, to: H)
    where
        H: GetRectangle<P, N>,
    {
        SpatialIndexMove::<usize, P, N>::move_to(self, id.index(), old, to);
    }
}

/// Every entity with its id, in storage order.
impl<'a, E, P, const N: usize, A, Gen, Storage> IntoIterator for &'a SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    type Item = SpatialEntryRef<'a, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Rectangle<P, N>, P, N>;
    type IntoIter = std::iter::Map<Storage::Iter<'a>, fn((GenIDOf<SpatialEntity<E, P, N>, Gen>, &'a SpatialEntity<E, P, N>)) -> Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.entities.iter().map(entry_ref as fn((GenIDOf<SpatialEntity<E, P, N>, Gen>, &'a SpatialEntity<E, P, N>)) -> Self::Item)
    }
}
/// Every entity with its id, in storage order. Its rectangle is read only (see [`SpatialEntitiesOf::set_rect`]).
impl<'a, E, P, const N: usize, A, Gen, Storage> IntoIterator for &'a mut SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    type Item = SpatialEntryMut<'a, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Rectangle<P, N>, P, N>;
    type IntoIter = std::iter::Map<Storage::IterMut<'a>, fn((GenIDOf<SpatialEntity<E, P, N>, Gen>, &'a mut SpatialEntity<E, P, N>)) -> Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.entities.iter_mut().map(entry_mut as fn((GenIDOf<SpatialEntity<E, P, N>, Gen>, &'a mut SpatialEntity<E, P, N>)) -> Self::Item)
    }
}
/// Every entity moved out, with its id and hitbox, in storage order.
impl<E, P, const N: usize, A, Gen, Storage> IntoIterator for SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    type Item = SpatialEntry<GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Rectangle<P, N>, P, N>;
    type IntoIter = std::iter::Map<Storage::IntoIter, fn((GenIDOf<SpatialEntity<E, P, N>, Gen>, SpatialEntity<E, P, N>)) -> Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.entities.into_iter().map(entry_owned as fn((GenIDOf<SpatialEntity<E, P, N>, Gen>, SpatialEntity<E, P, N>)) -> Self::Item)
    }
}

impl<E, P, const N: usize, A, Gen, Storage> Default for SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    fn default() -> Self {
        Self {
            entities: Storage::default(),
            entity_type: PhantomData,
            index: Default::default(),
        }
    }
}

impl<E, P, const N: usize, A, Gen, Storage> Clone for SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen> + Clone,
{
    fn clone(&self) -> Self {
        Self {
            entities: self.entities.clone(),
            entity_type: PhantomData,
            index: self.index.clone(),
        }
    }
}

/// Compares the entities and their id, not how they are accelerated.
impl<E, P, const N: usize, A, Gen, Storage> PartialEq for SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    SpatialEntity<E, P, N>: PartialEq,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    fn eq(&self, other: &Self) -> bool {
        self.entities.len() == other.entities.len() && self.entities.iter().all(|(id, entity)| other.entities.get_value(id) == Some(entity))
    }
}

impl<E, P, const N: usize, A, Gen, Storage> fmt::Debug for SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    SpatialEntity<E, P, N>: fmt::Debug,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.entities.iter()).finish()
    }
}

impl<E, P, const N: usize, A, Gen, Storage> FromIterator<(Rectangle<P, N>, E)> for SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    fn from_iter<I: IntoIterator<Item = (Rectangle<P, N>, E)>>(iter: I) -> Self {
        let mut spatial = Self::new();
        spatial.extend(iter);
        spatial
    }
}
impl<E, P, const N: usize, A, Gen, Storage> Extend<(Rectangle<P, N>, E)> for SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    fn extend<I: IntoIterator<Item = (Rectangle<P, N>, E)>>(&mut self, iter: I) {
        for (rect, value) in iter {
            self.insert(rect, value);
        }
    }
}

impl<E, P, const N: usize, A, Gen, Storage> Length for SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    fn len(&self) -> usize {
        self.entities.len()
    }
}
impl<E, P, const N: usize, A, Gen, Storage> Clear for SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    fn clear(&mut self) {
        self.entities.clear();
        self.index.clear();
    }
}

impl<E, P, const N: usize, A, Gen, Storage> CollectionIndex<GenIDOf<SpatialEntity<E, P, N>, Gen>> for SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    type Output = E;
    type Ref<'a>
        = &'a E
    where
        Self: 'a,
        Self::Output: 'a;
}
impl<E, P, const N: usize, A, Gen, Storage> CollectionIndexMut<GenIDOf<SpatialEntity<E, P, N>, Gen>> for SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    type OutputMut = Self::Output;
    type RefMut<'a>
        = &'a mut E
    where
        Self: 'a,
        Self::OutputMut: 'a;
}
/// The value of the entity: its rectangle changes with [`SpatialEntitiesOf::set_rect`].
impl<E, P, const N: usize, A, Gen, Storage> Get<GenIDOf<SpatialEntity<E, P, N>, Gen>> for SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    fn get<'a>(&'a self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        self.entities.get_value(id).map(|entity| entity.value())
    }
}
/// The value of the entity: its rectangle changes with [`SpatialEntitiesOf::set_rect`].
impl<E, P, const N: usize, A, Gen, Storage> GetMut<GenIDOf<SpatialEntity<E, P, N>, Gen>> for SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    fn get_mut<'a>(&'a mut self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        self.entities.get_value_mut(id).map(|entity| entity.value_mut())
    }
}
impl<E, P, const N: usize, A, Gen, Storage> GetManyMut<GenIDOf<SpatialEntity<E, P, N>, Gen>> for SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    fn try_get_many_mut<'a, const K: usize>(&'a mut self, ids: [GenIDOf<SpatialEntity<E, P, N>, Gen>; K]) -> Result<[Self::RefMut<'a>; K], ManyMutError>
    where
        Self::OutputMut: 'a,
    {
        let entities = self.entities.try_get_many_values_mut(ids)?;
        Ok(entities.map(|entity| entity.value_mut()))
    }
}
/// Panics if there is no such entity.
impl<E, P, const N: usize, A, Gen, Storage> Index<GenIDOf<SpatialEntity<E, P, N>, Gen>> for SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    type Output = E;
    #[track_caller]
    fn index(&self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>) -> &E {
        self.get_or_panic(id)
    }
}
/// Panics if there is no such entity.
impl<E, P, const N: usize, A, Gen, Storage> IndexMut<GenIDOf<SpatialEntity<E, P, N>, Gen>> for SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    #[track_caller]
    fn index_mut(&mut self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>) -> &mut E {
        self.get_mut_or_panic(id)
    }
}
impl<E, P, const N: usize, A, Gen, Storage> Remove<GenIDOf<SpatialEntity<E, P, N>, Gen>> for SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    type Output = SpatialEntity<E, P, N>;
    fn remove(&mut self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>) -> Option<SpatialEntity<E, P, N>> {
        Self::remove(self, id)
    }
}

/// Serializes the storage. The acceleration does not affect the format.
#[cfg(feature = "serde")]
impl<E, P, const N: usize, A, Gen, Storage> Serialize for SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen> + Serialize,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.entities.serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de, E, P, const N: usize, A, Gen, Storage> Deserialize<'de> for SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen> + Deserialize<'de>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Storage::deserialize(deserializer).map(Self::from_entities)
    }
}

/// Merges the entries of another spatial structure ([`ISpatialMerge`]): each one inserted with its hitbox and its
/// value, under a new id (its key is dropped).
impl<K, E, P, const N: usize, A, Gen, Storage> Extend<SpatialEntry<K, E, Rectangle<P, N>, P, N>> for SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    fn extend<I: IntoIterator<Item = SpatialEntry<K, E, Rectangle<P, N>, P, N>>>(&mut self, iter: I) {
        self.extend(iter.into_iter().map(|entry| (entry.hitbox, entry.value)));
    }
}

/// The entities removed by [`SpatialEntitiesOf::extract_if`], with their id and rectangle.
pub struct SpatialExtractIf<'a, E, P, const N: usize, A, Gen, Storage, F>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    spatial: &'a mut SpatialEntitiesOf<E, P, N, A, Gen, Storage>,
    /// The entities not visited yet.
    ids: std::vec::IntoIter<GenIDOf<SpatialEntity<E, P, N>, Gen>>,
    filter: F,
}

impl<'a, E, P, const N: usize, A, Gen, Storage, F> Iterator for SpatialExtractIf<'a, E, P, N, A, Gen, Storage, F>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
    F: FnMut(&mut E) -> bool,
{
    type Item = SpatialEntry<GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Rectangle<P, N>, P, N>;

    fn next(&mut self) -> Option<Self::Item> {
        for id in self.ids.by_ref() {
            let Some(entity) = self.spatial.entities.get_value_mut(id) else {
                continue;
            };
            if (self.filter)(entity.value_mut()) {
                let entity = self.spatial.remove(id).expect("the entity is there");
                return Some(entry_owned((id, entity)));
            }
        }
        None
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(self.ids.len()))
    }
}

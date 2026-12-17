//! [`SpatialEntitiesOf`]: entities with an id, and quick queries of the ones in a rectangle.
use super::*;

// TODO: review it

use crate::ispatial::HitboxMut;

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
pub struct SpatialEntitiesOf<E, P, const N: usize, A = SpatialAccelerationDefault, Gen = Generation, Storage = GenVecOf<SpatialEntity<E, P, N>, Gen>, Edit = ()>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    entities: Storage,
    entity_type: PhantomData<(SpatialEntity<E, P, N>, Gen)>,
    index: A::Index<P, N>,
    /// Told what changes, never serialized.
    edit: Edit,
}

/// What a spatial structure of entities needs from its [`EditPolicy`]: told what changes in it, and built from nothing in a
/// structure made from scratch.
pub trait SpatialEntitiesPolicy<E, P, const N: usize, Gen>: EditPolicy<GenIDOf<SpatialEntity<E, P, N>, Gen>, RectOf<P, N>> + Default
where
    P: Number,
    Gen: GenerationalIndex,
{
}
impl<Edit, E, P, const N: usize, Gen> SpatialEntitiesPolicy<E, P, N, Gen> for Edit
where
    Edit: EditPolicy<GenIDOf<SpatialEntity<E, P, N>, Gen>, RectOf<P, N>> + Default,
    P: Number,
    Gen: GenerationalIndex,
{
}

/// Moves the entity at `slot` in the index, if its rectangle changed from `old` to `rect`.
///
/// The one rule shared by [`SpatialEntitiesOf::set_rect`] and the entries of a moving view.
fn reindex<P, const N: usize, I>(index: &mut I, slot: usize, old: RectOf<P, N>, rect: RectOf<P, N>)
where
    P: Number,
    I: SpatialIndexMove<usize, P, N>,
{
    if old != rect {
        index.move_to(slot, old, rect);
    }
}

impl<E, P, const N: usize, A, Gen, Storage, Edit> SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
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
            edit: Edit::default(),
        };
        for (id, entity) in spatial.entities.iter_mut() {
            spatial.index.insert(id.index(), entity.rect());
        }
        spatial
    }
    pub fn into_entities(self) -> Storage {
        self.entities
    }

    /// The policy told what changes in the structure.
    pub fn policy(&self) -> &Edit {
        &self.edit
    }
    pub fn policy_mut(&mut self) -> &mut Edit {
        &mut self.edit
    }
    /// The same entities, with another policy told what changes in them.
    pub fn with_policy<Edit2>(self, policy: Edit2) -> SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit2> {
        SpatialEntitiesOf {
            entities: self.entities,
            entity_type: PhantomData,
            index: self.index,
            edit: policy,
        }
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

    pub fn insert(&mut self, rect: RectOf<P, N>, value: E) -> GenIDOf<SpatialEntity<E, P, N>, Gen> {
        self.insert_entity(SpatialEntity::new(rect, value))
    }
    pub fn insert_entity(&mut self, entity: SpatialEntity<E, P, N>) -> GenIDOf<SpatialEntity<E, P, N>, Gen> {
        let rect = entity.rect();
        let id = self.entities.push(entity);
        self.index.insert(id.index(), rect);
        self.edit.inserted(id, &rect);
        id
    }
    pub fn remove(&mut self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>) -> Option<SpatialEntity<E, P, N>> {
        let entity = self.entities.remove(id)?;
        self.index.remove(id.index(), entity.rect());
        self.edit.removed(id, &entity.rect());
        Some(entity)
    }

    pub fn entity(&self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>) -> Option<&SpatialEntity<E, P, N>> {
        self.entities.get_value(id)
    }
    pub fn rect(&self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>) -> Option<RectOf<P, N>> {
        self.entity(id).map(|entity| entity.rect())
    }

    /// Moves and/or resizes the entity. Returns `false` if there is no such entity.
    pub fn set_rect(&mut self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>, rect: RectOf<P, N>) -> bool {
        let Some(entity) = self.entities.get_value_mut(id) else {
            return false;
        };
        let old = std::mem::replace(&mut entity.rect, rect);
        reindex(&mut self.index, id.index(), old, rect);
        if old != rect {
            self.edit.moved(id, &old, &rect);
        }
        true
    }
    /// Moves the entity to `pos`, keeping its size. Returns `false` if there is no such entity.
    pub fn set_pos(&mut self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>, pos: Vector<P, N>) -> bool {
        match self.rect(id) {
            Some(rect) => self.set_rect(id, RectOf::new(pos, rect.size)),
            None => false,
        }
    }
    /// Moves the entity by `delta`. Returns `false` if there is no such entity.
    pub fn translate(&mut self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>, delta: Vector<P, N>) -> bool {
        match self.rect(id) {
            Some(rect) => self.set_rect(id, RectOf::new(rect.pos + delta, rect.size)),
            None => false,
        }
    }

    /// The slots that can overlap the rectangle, sorted and without duplicate.
    fn candidates(&self, rect: RectOf<P, N>) -> Vec<usize> {
        let mut slots: Vec<usize> = self.index.query_intersect_rect_non_determinist(rect).collect();
        slots.sort_unstable();
        slots.dedup();
        slots
    }

    /// The entities containing the point (their border included), ordered by slot.
    pub fn query_point(&self, pos: Vector<P, N>) -> SpatialEntitiesIter<'_, E, P, N, Gen, Storage> {
        let mut view = self.view();
        view.crop(RectOf::new(pos, Vector::ZERO));
        view.into_iter()
    }

    pub fn ids(&self) -> impl Iterator<Item = GenIDOf<SpatialEntity<E, P, N>, Gen>> {
        self.entities.iter().map(|(id, _)| id)
    }

    /// The smallest rectangle containing every entity, `None` when there is none.
    pub fn bounding_box(&self) -> Option<RectOf<P, N>> {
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
    pub fn extract_if<F>(&mut self, filter: F) -> SpatialExtractIf<'_, E, P, N, A, Gen, Storage, Edit, F>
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
fn entry_ref<E, P, const N: usize, Gen>((id, entity): (GenIDOf<SpatialEntity<E, P, N>, Gen>, &SpatialEntity<E, P, N>)) -> SpatialEntryRef<'_, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, RectOf<P, N>, P, N>
where
    P: Number,
    Gen: GenerationalIndex,
{
    let rect = entity.hitbox();
    SpatialEntryOf::new_with_bounding_box(id, entity.value(), rect, *rect)
}
fn entry_mut<E, P, const N: usize, Gen>((id, entity): (GenIDOf<SpatialEntity<E, P, N>, Gen>, &mut SpatialEntity<E, P, N>)) -> SpatialEntryMut<'_, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, RectOf<P, N>, P, N>
where
    P: Number,
    Gen: GenerationalIndex,
{
    let (rect, value) = entity.rect_and_value_mut();
    let rect: &RectOf<P, N> = rect;
    SpatialEntryOf::new_with_bounding_box(id, value, rect, *rect)
}
fn entry_owned<E, P, const N: usize, Gen>((id, entity): (GenIDOf<SpatialEntity<E, P, N>, Gen>, SpatialEntity<E, P, N>)) -> SpatialEntry<GenIDOf<SpatialEntity<E, P, N>, Gen>, E, RectOf<P, N>, P, N>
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
) -> SpatialEntryMove<'a, SpatialMoveInIndex<I>, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, RectOf<P, N>, P, N>
where
    P: Number,
    I: SpatialIndexMove<GenIDOf<SpatialEntity<E, P, N>, Gen>, P, N>,
    Gen: GenerationalIndex,
{
    let old = entity.rect();
    let (rect, value) = entity.rect_and_value_mut();
    SpatialEntryMove::with_indexed(id, value, HitboxMut::Borrowed(rect), old, index)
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
impl<'a, E, P, const N: usize, A, Gen, Storage, Edit> IntoIterator for &'a SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    type Item = SpatialEntryRef<'a, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, RectOf<P, N>, P, N>;
    type IntoIter = std::iter::Map<Storage::Iter<'a>, fn((GenIDOf<SpatialEntity<E, P, N>, Gen>, &'a SpatialEntity<E, P, N>)) -> Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.entities.iter().map(entry_ref as fn((GenIDOf<SpatialEntity<E, P, N>, Gen>, &'a SpatialEntity<E, P, N>)) -> Self::Item)
    }
}
/// Every entity with its id, in storage order. Its rectangle is read only (see [`SpatialEntitiesOf::set_rect`]).
impl<'a, E, P, const N: usize, A, Gen, Storage, Edit> IntoIterator for &'a mut SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    type Item = SpatialEntryMut<'a, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, RectOf<P, N>, P, N>;
    type IntoIter = std::iter::Map<Storage::IterMut<'a>, fn((GenIDOf<SpatialEntity<E, P, N>, Gen>, &'a mut SpatialEntity<E, P, N>)) -> Self::Item>;

    /// The policy is told everything changed: the values can be changed through the entries.
    fn into_iter(self) -> Self::IntoIter {
        self.edit.changed_all();
        self.entities.iter_mut().map(entry_mut as fn((GenIDOf<SpatialEntity<E, P, N>, Gen>, &'a mut SpatialEntity<E, P, N>)) -> Self::Item)
    }
}
/// Every entity moved out, with its id and hitbox, in storage order.
impl<E, P, const N: usize, A, Gen, Storage, Edit> IntoIterator for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    type Item = SpatialEntry<GenIDOf<SpatialEntity<E, P, N>, Gen>, E, RectOf<P, N>, P, N>;
    type IntoIter = std::iter::Map<Storage::IntoIter, fn((GenIDOf<SpatialEntity<E, P, N>, Gen>, SpatialEntity<E, P, N>)) -> Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.entities.into_iter().map(entry_owned as fn((GenIDOf<SpatialEntity<E, P, N>, Gen>, SpatialEntity<E, P, N>)) -> Self::Item)
    }
}

impl<E, P, const N: usize, A, Gen, Storage, Edit> Default for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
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
            edit: Edit::default(),
        }
    }
}

impl<E, P, const N: usize, A, Gen, Storage, Edit> Clone for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen> + Clone,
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
            edit: self.edit.clone(),
        }
    }
}

/// Compares the entities and their id, not how they are accelerated.
impl<E, P, const N: usize, A, Gen, Storage, Edit> PartialEq for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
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

impl<E, P, const N: usize, A, Gen, Storage, Edit> fmt::Debug for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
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

impl<E, P, const N: usize, A, Gen, Storage, Edit> FromIterator<(RectOf<P, N>, E)> for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    fn from_iter<I: IntoIterator<Item = (RectOf<P, N>, E)>>(iter: I) -> Self {
        let mut spatial = Self::new();
        spatial.extend(iter);
        spatial
    }
}
impl<E, P, const N: usize, A, Gen, Storage, Edit> Extend<(RectOf<P, N>, E)> for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    fn extend<I: IntoIterator<Item = (RectOf<P, N>, E)>>(&mut self, iter: I) {
        for (rect, value) in iter {
            self.insert(rect, value);
        }
    }
}

impl<E, P, const N: usize, A, Gen, Storage, Edit> Length for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    fn len(&self) -> usize {
        self.entities.len()
    }
}
impl<E, P, const N: usize, A, Gen, Storage, Edit> Clear for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    fn clear(&mut self) {
        self.entities.clear();
        self.index.clear();
        self.edit.changed_all();
    }
}

impl<E, P, const N: usize, A, Gen, Storage, Edit> CollectionIndex<GenIDOf<SpatialEntity<E, P, N>, Gen>> for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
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
impl<E, P, const N: usize, A, Gen, Storage, Edit> CollectionIndexMut<GenIDOf<SpatialEntity<E, P, N>, Gen>> for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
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
impl<E, P, const N: usize, A, Gen, Storage, Edit> Get<GenIDOf<SpatialEntity<E, P, N>, Gen>> for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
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
impl<E, P, const N: usize, A, Gen, Storage, Edit> GetMut<GenIDOf<SpatialEntity<E, P, N>, Gen>> for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    fn get_mut<'a>(&'a mut self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        let entity = self.entities.get_value_mut(id)?;
        self.edit.edited(id, &entity.rect());
        Some(entity.value_mut())
    }
}
impl<E, P, const N: usize, A, Gen, Storage, Edit> GetManyMut<GenIDOf<SpatialEntity<E, P, N>, Gen>> for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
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
        let edit = &mut self.edit;
        let mut ids = ids.into_iter();
        Ok(entities.map(|entity| {
            edit.edited(ids.next().expect("as many ids as entities"), &entity.rect());
            entity.value_mut()
        }))
    }
}
/// Panics if there is no such entity.
impl<E, P, const N: usize, A, Gen, Storage, Edit> Index<GenIDOf<SpatialEntity<E, P, N>, Gen>> for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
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
impl<E, P, const N: usize, A, Gen, Storage, Edit> IndexMut<GenIDOf<SpatialEntity<E, P, N>, Gen>> for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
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
impl<E, P, const N: usize, A, Gen, Storage, Edit> Remove<GenIDOf<SpatialEntity<E, P, N>, Gen>> for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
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
impl<E, P, const N: usize, A, Gen, Storage, Edit> Serialize for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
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
impl<'de, E, P, const N: usize, A, Gen, Storage, Edit> Deserialize<'de> for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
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

// Todo: maybe should return the updated ID ?

/// [`Merge`]s the entries of another spatial structure: each one inserted with its hitbox and its value, under a new id
/// (its key is dropped).
///
/// ```rust
/// use hexga_core::prelude::*;
/// use hexga_spatial::prelude::*;
/// use hexga_math::prelude::*;
///
/// let mut a: SpatialInt<&str, 2> = [(rect2i(0, 0, 1, 1), "a")].into_iter().collect();
/// let b: SpatialInt<&str, 2> = [(rect2i(5, 5, 1, 1), "b")].into_iter().collect();
/// a.merge(b);
/// assert_eq!(a.len(), 2);
/// ```
impl<O, K, E, P, const N: usize, A, Gen, Storage, Edit> Merge<O> for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    O: IntoIterator<Item = SpatialEntry<K, E, RectOf<P, N>, P, N>>,
    Self: Extend<SpatialEntry<K, E, RectOf<P, N>, P, N>>,
    // The bounds of the struct.
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    type Output = ();
    fn merge(&mut self, other: O) {
        self.extend(other);
    }
}

/// Each entry is inserted with its hitbox and its value, under a new id (its key is dropped).
impl<K, E, P, const N: usize, A, Gen, Storage, Edit> Extend<SpatialEntry<K, E, RectOf<P, N>, P, N>> for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    fn extend<I: IntoIterator<Item = SpatialEntry<K, E, RectOf<P, N>, P, N>>>(&mut self, iter: I) {
        self.extend(iter.into_iter().map(|entry| (entry.hitbox, entry.value)));
    }
}

/// The entities removed by [`SpatialEntitiesOf::extract_if`], with their id and rectangle.
pub struct SpatialExtractIf<'a, E, P, const N: usize, A, Gen, Storage, Edit, F>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    spatial: &'a mut SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>,
    /// The entities not visited yet.
    ids: std::vec::IntoIter<GenIDOf<SpatialEntity<E, P, N>, Gen>>,
    filter: F,
}

impl<'a, E, P, const N: usize, A, Gen, Storage, F, Edit> Iterator for SpatialExtractIf<'a, E, P, N, A, Gen, Storage, Edit, F>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
    F: FnMut(&mut E) -> bool,
{
    type Item = SpatialEntry<GenIDOf<SpatialEntity<E, P, N>, Gen>, E, RectOf<P, N>, P, N>;

    fn next(&mut self) -> Option<Self::Item> {
        for id in self.ids.by_ref() {
            let Some(entity) = self.spatial.entities.get_value_mut(id) else {
                continue;
            };
            self.spatial.edit.edited(id, &entity.rect());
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

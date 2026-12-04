//! [`SpatialEntitiesOf`]: entities with an id, and quick queries of the ones in a rectangle.
use super::*;

mod ispatial;
pub use ispatial::{SpatialEntitiesIter, SpatialEntitiesIterMove, SpatialEntitiesIterMut, SpatialEntitiesView, SpatialEntitiesViewMove, SpatialEntitiesViewMut};

mod nearest;
pub use nearest::{SpatialEntitiesIntoNearest, SpatialEntitiesNearest, SpatialEntitiesNearestMove, SpatialEntitiesNearestMut};

/// Entities ([`ISpatialEntity`]: a rectangle and a value) with an id: quickly finds the ones in a rectangle, even when they move.
///
/// The base of [`SpatialRectOf`] and [`SpatialOf`]: use them instead.
///
/// - `E`: the entities.
/// - `P`: the coordinates, a float or an integer.
/// - `A`: how the queries are accelerated, a zero sized marker ([`SpatialAccelerationDefault`] by default, [`SpatialHashGrid`], [`SpatialTreeBi`], [`SpatialTreeR`], [`SpatialLinear`]).
/// - `Gen`: the generation of the ids ([`Generation`] by default).
///
/// The entities are stored in a [`GenVecOf`]: their id is a generational index.
/// Serialized as this [`GenVecOf`] only: the acceleration is an implementation detail, rebuilt when deserializing.
pub struct SpatialEntitiesOf<E, P, const N: usize, A = SpatialAccelerationDefault, Gen = Generation>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    entities: GenVecOf<E, Gen>,
    /// The rectangle of each slot in the index, when the entities have a margin ([`ISpatialEntity::HAS_MARGIN`]).
    indexed: Vec<Rectangle<P, N>>,
    index: A::Index<P, N>,
}

/// The rectangle of the entity in the index: grown by its margin.
fn indexed_rect<E, P, const N: usize>(entity: &E) -> Rectangle<P, N>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
{
    let rect = entity.rect();
    if !E::HAS_MARGIN {
        return rect;
    }
    grown(rect, entity.margin())
}

/// The rectangle grown by the margin on each side.
fn grown<P, const N: usize>(rect: Rectangle<P, N>, margin: P) -> Rectangle<P, N>
where
    P: SpatialScalar,
{
    // No margin for 0, a negative or a NaN speed.
    if !(margin > P::ZERO) {
        return rect;
    }
    Rectangle::new(rect.pos - Vector::splat(margin), rect.size + Vector::splat(margin + margin))
}

fn set_slot<P, const N: usize>(indexed: &mut Vec<Rectangle<P, N>>, slot: usize, rect: Rectangle<P, N>)
where
    P: Copy,
{
    if slot >= indexed.len() {
        indexed.resize(slot + 1, rect);
    }
    indexed[slot] = rect;
}

/// Moves the entity at `slot` in the index, after its rectangle changed to `rect`.
///
/// `old` is its rectangle in the index: grown by its margin when `has_margin`. With a margin, the entity isn't moved
/// in the index while it stays inside it, unless `force` (its margin changed).
///
/// The one rule shared by [`SpatialEntitiesOf::set_rect`], [`SpatialEntitiesOf::update`] and the entries of a moving view.
#[allow(clippy::too_many_arguments)]
fn reindex<P, const N: usize, I>(
    has_margin: bool,
    indexed: &mut [Rectangle<P, N>],
    index: &mut I,
    slot: usize,
    old: Rectangle<P, N>,
    rect: Rectangle<P, N>,
    margin: P,
    force: bool,
) where
    P: SpatialScalar,
    I: SpatialIndex<P, N>,
{
    if has_margin {
        if !force && contains(&old, &rect) {
            return;
        }
        let new = grown(rect, margin);
        indexed[slot] = new;
        index.moved(slot, old, new);
    } else if force || old != rect {
        index.moved(slot, old, rect);
    }
}

impl<E, P, const N: usize, A, Gen> SpatialEntitiesOf<E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    pub fn new() -> Self {
        Self::from_entities(GenVecOf::new())
    }

    /// Without entity, with this acceleration index: its settings, like the size of the cells of a
    /// [`SpatialHashGridRuntime`].
    pub fn with_index(index: A::Index<P, N>) -> Self {
        Self::from_entities_with_index(GenVecOf::new(), index)
    }

    /// Builds the acceleration for the entities, keeping their ids.
    pub fn from_entities(entities: GenVecOf<E, Gen>) -> Self {
        Self::from_entities_with_index(entities, Default::default())
    }

    /// Builds the acceleration for the entities in this index (emptied first), keeping their ids.
    pub fn from_entities_with_index(entities: GenVecOf<E, Gen>, mut index: A::Index<P, N>) -> Self {
        index.clear();
        let mut spatial = Self {
            entities,
            indexed: Vec::new(),
            index,
        };
        for (id, entity) in spatial.entities.iter() {
            let rect = indexed_rect(entity);
            if E::HAS_MARGIN {
                set_slot(&mut spatial.indexed, id.index(), rect);
            }
            spatial.index.insert(id.index(), rect);
        }
        spatial
    }
    pub fn into_entities(self) -> GenVecOf<E, Gen> {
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
    pub fn entities(&self) -> &GenVecOf<E, Gen> {
        &self.entities
    }

    pub fn insert(&mut self, rect: Rectangle<P, N>, value: E::Value) -> GenIDOf<E, Gen> {
        self.insert_entity(E::new(rect, value))
    }
    pub fn insert_entity(&mut self, entity: E) -> GenIDOf<E, Gen> {
        let rect = indexed_rect(&entity);
        let id = self.entities.insert(entity);
        if E::HAS_MARGIN {
            set_slot(&mut self.indexed, id.index(), rect);
        }
        self.index.insert(id.index(), rect);
        id
    }
    pub fn remove(&mut self, id: GenIDOf<E, Gen>) -> Option<E> {
        let entity = self.entities.remove(id)?;
        let rect = if E::HAS_MARGIN { self.indexed[id.index()] } else { entity.rect() };
        self.index.remove(id.index(), rect);
        Some(entity)
    }

    pub fn entity(&self, id: GenIDOf<E, Gen>) -> Option<&E> {
        self.entities.get(id)
    }
    pub fn rect(&self, id: GenIDOf<E, Gen>) -> Option<Rectangle<P, N>> {
        self.entity(id).map(|entity| entity.rect())
    }

    /// Moves and/or resizes the entity. Returns `false` if there is no such entity.
    pub fn set_rect(&mut self, id: GenIDOf<E, Gen>, rect: Rectangle<P, N>) -> bool {
        self.update_with(id, false, |entity| entity.set_rect(rect))
    }
    /// Moves the entity to `pos`, keeping its size. Returns `false` if there is no such entity.
    pub fn set_pos(&mut self, id: GenIDOf<E, Gen>, pos: Vector<P, N>) -> bool {
        match self.rect(id) {
            Some(rect) => self.set_rect(id, Rectangle::new(pos, rect.size)),
            None => false,
        }
    }
    /// Moves the entity by `delta`. Returns `false` if there is no such entity.
    pub fn translate(&mut self, id: GenIDOf<E, Gen>, delta: Vector<P, N>) -> bool {
        match self.rect(id) {
            Some(rect) => self.set_rect(id, Rectangle::new(rect.pos + delta, rect.size)),
            None => false,
        }
    }

    /// Changes the entity with `f` (its margin included), and updates its place in the index. Returns `false` if there is no such entity.
    pub(super) fn update(&mut self, id: GenIDOf<E, Gen>, f: impl FnOnce(&mut E)) -> bool {
        self.update_with(id, true, f)
    }

    /// Changes the entity with `f`, and updates its place in the index (see [`reindex`]). Returns `false` if there is no such entity.
    fn update_with(&mut self, id: GenIDOf<E, Gen>, force: bool, f: impl FnOnce(&mut E)) -> bool {
        let Some(entity) = self.entities.get_mut(id) else {
            return false;
        };
        let slot = id.index();
        let old = if E::HAS_MARGIN { self.indexed[slot] } else { entity.rect() };
        f(entity);
        reindex(E::HAS_MARGIN, &mut self.indexed, &mut self.index, slot, old, entity.rect(), entity.margin(), force);
        true
    }

    /// The slots that can overlap the rectangle, sorted and without duplicate.
    fn candidates(&self, rect: Rectangle<P, N>) -> Vec<usize> {
        let mut slots = Vec::new();
        self.index.query(rect, &mut |slot| slots.push(slot));
        slots.sort_unstable();
        slots.dedup();
        slots
    }

    /// The entities containing the point (their border included), ordered by their slot in the [`GenVecOf`].
    pub fn query_point(&self, pos: Vector<P, N>) -> SpatialEntitiesIter<'_, E, P, N, Gen> {
        let mut view = self.view();
        view.crop(Rectangle::new(pos, Vector::ZERO));
        view.into_iter()
    }

    /// Every entity, the nearest to `point` first (see [`SpatialEntitiesView::into_nearest`]).
    pub fn nearest(&self, point: Vector<P, N>) -> SpatialEntitiesNearest<'_, E, P, N, A, Gen> {
        self.view().into_nearest(point)
    }
    /// Every entity, the nearest to `point` first: their value can change (see [`SpatialEntitiesViewMut::into_nearest`]).
    pub fn nearest_mut(&mut self, point: Vector<P, N>) -> SpatialEntitiesNearestMut<'_, E, P, N, A, Gen> {
        self.view_mut().into_nearest(point)
    }
    /// Every entity, the nearest to `point` first: their value and their rectangle can change
    /// (see [`SpatialEntitiesViewMove::into_nearest`]).
    pub fn nearest_move(&mut self, point: Vector<P, N>) -> SpatialEntitiesNearestMove<'_, E, P, N, A, Gen> {
        self.view_move().into_nearest(point)
    }
    /// Every entity moved out, the nearest to `point` first (by the distance to its rectangle, `0` inside it, then by
    /// slot). Lazy: only the entities given are looked for.
    pub fn into_nearest(self, point: Vector<P, N>) -> SpatialEntitiesIntoNearest<E, P, N, A, Gen> {
        SpatialEntitiesIntoNearest::new(self, point)
    }

    pub fn ids(&self) -> impl Iterator<Item = GenIDOf<E, Gen>> {
        self.entities.ids()
    }

    /// The smallest rectangle containing every entity, `None` when there is none.
    pub fn bounding_box(&self) -> Option<Rectangle<P, N>> {
        self.entities.values().map(|entity| entity.rect()).reduce(rect_union)
    }
}

/// The entry of an entity: its id, its rectangle and its value.
fn entry_ref<E, P, const N: usize, Gen>((id, entity): (GenIDOf<E, Gen>, &E)) -> SpatialEntryRef<'_, GenIDOf<E, Gen>, E::Value, Rectangle<P, N>, P, N>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    Gen: GenerationalIndex,
{
    let rect = entity.rect();
    SpatialEntryRef::with_bounding_box(id, entity.value(), rect, rect)
}
fn entry_mut<E, P, const N: usize, Gen>((id, entity): (GenIDOf<E, Gen>, &mut E)) -> SpatialEntryMut<'_, GenIDOf<E, Gen>, E::Value, Rectangle<P, N>, P, N>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    Gen: GenerationalIndex,
{
    let rect = entity.rect();
    SpatialEntryMut::with_bounding_box(id, entity.value_mut(), rect, rect)
}
fn entry_owned<E, P, const N: usize, Gen>((id, entity): (GenIDOf<E, Gen>, E)) -> SpatialEntry<GenIDOf<E, Gen>, E::Value, Rectangle<P, N>, P, N>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    Gen: GenerationalIndex,
{
    let rect = entity.rect();
    SpatialEntry::with_bounding_box(id, entity.into_value(), rect, rect)
}

/// Every entity with its id, by slot.
impl<'a, E, P, const N: usize, A, Gen> IntoIterator for &'a SpatialEntitiesOf<E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    type Item = SpatialEntryRef<'a, GenIDOf<E, Gen>, E::Value, Rectangle<P, N>, P, N>;
    type IntoIter = std::iter::Map<<&'a GenVecOf<E, Gen> as IntoIterator>::IntoIter, fn((GenIDOf<E, Gen>, &'a E)) -> Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        (&self.entities).into_iter().map(entry_ref as fn((GenIDOf<E, Gen>, &'a E)) -> Self::Item)
    }
}
/// Every entity with its id, by slot. Its rectangle is read only (see [`SpatialEntitiesOf::set_rect`]).
impl<'a, E, P, const N: usize, A, Gen> IntoIterator for &'a mut SpatialEntitiesOf<E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    type Item = SpatialEntryMut<'a, GenIDOf<E, Gen>, E::Value, Rectangle<P, N>, P, N>;
    type IntoIter = std::iter::Map<<&'a mut GenVecOf<E, Gen> as IntoIterator>::IntoIter, fn((GenIDOf<E, Gen>, &'a mut E)) -> Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        (&mut self.entities).into_iter().map(entry_mut as fn((GenIDOf<E, Gen>, &'a mut E)) -> Self::Item)
    }
}
/// Every entity moved out, with its id and its rectangle (its hitbox), by slot.
impl<E, P, const N: usize, A, Gen> IntoIterator for SpatialEntitiesOf<E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    type Item = SpatialEntry<GenIDOf<E, Gen>, E::Value, Rectangle<P, N>, P, N>;
    type IntoIter = std::iter::Map<<GenVecOf<E, Gen> as IntoIterator>::IntoIter, fn((GenIDOf<E, Gen>, E)) -> Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.entities.into_iter().map(entry_owned as fn((GenIDOf<E, Gen>, E)) -> Self::Item)
    }
}

impl<E, P, const N: usize, A, Gen> Default for SpatialEntitiesOf<E, P, N, A, Gen>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    fn default() -> Self {
        Self {
            entities: GenVecOf::new(),
            indexed: Vec::new(),
            index: Default::default(),
        }
    }
}

impl<E, P, const N: usize, A, Gen> Clone for SpatialEntitiesOf<E, P, N, A, Gen>
where
    E: Clone,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    fn clone(&self) -> Self {
        Self {
            entities: self.entities.clone(),
            indexed: self.indexed.clone(),
            index: self.index.clone(),
        }
    }
}

/// Compares the entities and their id, not how they are accelerated.
impl<E, P, const N: usize, A, Gen> PartialEq for SpatialEntitiesOf<E, P, N, A, Gen>
where
    E: PartialEq,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    fn eq(&self, other: &Self) -> bool {
        self.entities.iter().eq(other.entities.iter())
    }
}

impl<E, P, const N: usize, A, Gen> fmt::Debug for SpatialEntitiesOf<E, P, N, A, Gen>
where
    E: fmt::Debug,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.entities.iter()).finish()
    }
}

impl<E, P, const N: usize, A, Gen> FromIterator<(Rectangle<P, N>, E::Value)> for SpatialEntitiesOf<E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    fn from_iter<I: IntoIterator<Item = (Rectangle<P, N>, E::Value)>>(iter: I) -> Self {
        let mut spatial = Self::new();
        spatial.extend(iter);
        spatial
    }
}
impl<E, P, const N: usize, A, Gen> Extend<(Rectangle<P, N>, E::Value)> for SpatialEntitiesOf<E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    fn extend<I: IntoIterator<Item = (Rectangle<P, N>, E::Value)>>(&mut self, iter: I) {
        for (rect, value) in iter {
            self.insert(rect, value);
        }
    }
}

impl<E, P, const N: usize, A, Gen> Length for SpatialEntitiesOf<E, P, N, A, Gen>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    fn len(&self) -> usize {
        self.entities.len()
    }
}
impl<E, P, const N: usize, A, Gen> Clear for SpatialEntitiesOf<E, P, N, A, Gen>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    fn clear(&mut self) {
        self.entities.clear();
        self.indexed.clear();
        self.index.clear();
    }
}

impl<E, P, const N: usize, A, Gen> CollectionIndex<GenIDOf<E, Gen>> for SpatialEntitiesOf<E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    type Output = E::Value;
    type Ref<'a>
        = &'a E::Value
    where
        Self: 'a,
        Self::Output: 'a;
}
impl<E, P, const N: usize, A, Gen> CollectionIndexMut<GenIDOf<E, Gen>> for SpatialEntitiesOf<E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    type RefMut<'a>
        = &'a mut E::Value
    where
        Self: 'a,
        Self::Output: 'a;
}
/// The value of the entity: its rectangle changes with [`SpatialEntitiesOf::set_rect`].
impl<E, P, const N: usize, A, Gen> Get<GenIDOf<E, Gen>> for SpatialEntitiesOf<E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    fn get<'a>(&'a self, id: GenIDOf<E, Gen>) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        self.entities.get(id).map(|entity| entity.value())
    }
}
/// The value of the entity: its rectangle changes with [`SpatialEntitiesOf::set_rect`].
impl<E, P, const N: usize, A, Gen> GetMut<GenIDOf<E, Gen>> for SpatialEntitiesOf<E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    fn get_mut<'a>(&'a mut self, id: GenIDOf<E, Gen>) -> Option<Self::RefMut<'a>>
    where
        Self::Output: 'a,
    {
        self.entities.get_mut(id).map(|entity| entity.value_mut())
    }
}
impl<E, P, const N: usize, A, Gen> GetManyMut<GenIDOf<E, Gen>> for SpatialEntitiesOf<E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    fn try_get_many_mut<'a, const K: usize>(&'a mut self, ids: [GenIDOf<E, Gen>; K]) -> Result<[Self::RefMut<'a>; K], ManyMutError>
    where
        Self::Output: 'a,
    {
        let entities = GetManyMut::try_get_many_mut(&mut self.entities, ids)?;
        Ok(entities.map(|entity| entity.value_mut()))
    }
}
/// Panics if there is no such entity.
impl<E, P, const N: usize, A, Gen> Index<GenIDOf<E, Gen>> for SpatialEntitiesOf<E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    type Output = E::Value;
    #[track_caller]
    fn index(&self, id: GenIDOf<E, Gen>) -> &E::Value {
        self.get_or_panic(id)
    }
}
/// Panics if there is no such entity.
impl<E, P, const N: usize, A, Gen> IndexMut<GenIDOf<E, Gen>> for SpatialEntitiesOf<E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    #[track_caller]
    fn index_mut(&mut self, id: GenIDOf<E, Gen>) -> &mut E::Value {
        self.get_mut_or_panic(id)
    }
}
impl<E, P, const N: usize, A, Gen> Remove<GenIDOf<E, Gen>> for SpatialEntitiesOf<E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    type Output = E;
    fn remove(&mut self, id: GenIDOf<E, Gen>) -> Option<E> {
        Self::remove(self, id)
    }
}

/// Serialized as its [`GenVecOf`] of entities only: how it is accelerated doesn't change the format.
#[cfg(feature = "serde")]
impl<E, P, const N: usize, A, Gen> Serialize for SpatialEntitiesOf<E, P, N, A, Gen>
where
    E: Serialize,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    GenVecOf<E, Gen>: Serialize,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.entities.serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de, E, P, const N: usize, A, Gen> Deserialize<'de> for SpatialEntitiesOf<E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N> + Deserialize<'de>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    GenVecOf<E, Gen>: Deserialize<'de>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        GenVecOf::deserialize(deserializer).map(Self::from_entities)
    }
}

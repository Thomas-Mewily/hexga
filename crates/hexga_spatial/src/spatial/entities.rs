//! [`SpatialEntitiesOf`]: entities with an id, and quick queries of the ones in a rectangle.
use super::*;

/// Entities ([`ISpatialEntity`]: a rectangle and a value) with an id: quickly finds the ones in a rectangle, even when they move.
///
/// The base of [`SpatialRectOf`] and [`SpatialOf`]: use them instead.
///
/// - `E`: the entities.
/// - `P`: the coordinates, a float or an integer.
/// - `A`: how the queries are accelerated, a zero sized marker ([`SpatialHashGrid`] by default, [`SpatialLinear`]).
///
/// The entities are stored in a [`GenVec`]: their id is a generational index.
/// Serialized as this [`GenVec`] only: the acceleration is an implementation detail, rebuilt when deserializing.
pub struct SpatialEntitiesOf<E, P, const N: usize, A = SpatialHashGrid>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    entities: GenVec<E>,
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
    let margin = entity.margin();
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

impl<E, P, const N: usize, A> SpatialEntitiesOf<E, P, N, A>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    pub fn new() -> Self {
        Self::from_entities(GenVec::new())
    }

    /// Builds the acceleration for the entities, keeping their ids.
    pub fn from_entities(entities: GenVec<E>) -> Self {
        let mut spatial = Self {
            entities,
            indexed: Vec::new(),
            index: Default::default(),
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
    pub fn into_entities(self) -> GenVec<E> {
        self.entities
    }
    /// The entities, read only: their rectangle changes with [`Self::set_rect`].
    pub fn entities(&self) -> &GenVec<E> {
        &self.entities
    }

    pub fn insert(&mut self, rect: Rectangle<P, N>, value: E::Value) -> GenID<E> {
        self.insert_entity(E::new(rect, value))
    }
    pub fn insert_entity(&mut self, entity: E) -> GenID<E> {
        let rect = indexed_rect(&entity);
        let id = self.entities.insert(entity);
        if E::HAS_MARGIN {
            set_slot(&mut self.indexed, id.index(), rect);
        }
        self.index.insert(id.index(), rect);
        id
    }
    pub fn remove(&mut self, id: GenID<E>) -> Option<E> {
        let entity = self.entities.remove(id)?;
        let rect = if E::HAS_MARGIN { self.indexed[id.index()] } else { entity.rect() };
        self.index.remove(id.index(), rect);
        Some(entity)
    }

    pub fn entity(&self, id: GenID<E>) -> Option<&E> {
        self.entities.get(id)
    }
    pub fn rect(&self, id: GenID<E>) -> Option<Rectangle<P, N>> {
        self.entity(id).map(|entity| entity.rect())
    }

    /// Moves and/or resizes the entity. Returns `false` if there is no such entity.
    pub fn set_rect(&mut self, id: GenID<E>, rect: Rectangle<P, N>) -> bool {
        let Some(entity) = self.entities.get_mut(id) else {
            return false;
        };
        let slot = id.index();
        if E::HAS_MARGIN {
            entity.set_rect(rect);
            let old = self.indexed[slot];
            // Still inside its margin: nothing to move in the index.
            if contains(&old, &rect) {
                return true;
            }
            let new = indexed_rect(&*entity);
            self.indexed[slot] = new;
            self.index.moved(slot, old, new);
        } else {
            let old = entity.rect();
            entity.set_rect(rect);
            self.index.moved(slot, old, rect);
        }
        true
    }
    /// Moves the entity to `pos`, keeping its size. Returns `false` if there is no such entity.
    pub fn set_pos(&mut self, id: GenID<E>, pos: Vector<P, N>) -> bool {
        match self.rect(id) {
            Some(rect) => self.set_rect(id, Rectangle::new(pos, rect.size)),
            None => false,
        }
    }
    /// Moves the entity by `delta`. Returns `false` if there is no such entity.
    pub fn translate(&mut self, id: GenID<E>, delta: Vector<P, N>) -> bool {
        match self.rect(id) {
            Some(rect) => self.set_rect(id, Rectangle::new(rect.pos + delta, rect.size)),
            None => false,
        }
    }

    /// Changes the entity with `f`, and updates its place in the index. Returns `false` if there is no such entity.
    pub(super) fn update(&mut self, id: GenID<E>, f: impl FnOnce(&mut E)) -> bool {
        let Some(entity) = self.entities.get_mut(id) else {
            return false;
        };
        let slot = id.index();
        let old = if E::HAS_MARGIN { self.indexed[slot] } else { entity.rect() };
        f(entity);
        let new = indexed_rect(&*entity);
        if E::HAS_MARGIN {
            self.indexed[slot] = new;
        }
        self.index.moved(slot, old, new);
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

    /// The entities containing the point (their border included), ordered by their slot in the [`GenVec`].
    pub fn query_point(&self, pos: Vector<P, N>) -> impl Iterator<Item = SpatialEntryRef<'_, P, GenID<E>, E::Value, N>> {
        self.iter_rect(Rectangle::new(pos, Vector::ZERO))
    }

    pub fn ids(&self) -> impl Iterator<Item = GenID<E>> {
        self.entities.ids()
    }
}

/// The entry of an entity: its id, its rectangle and its value.
fn entry_ref<E, P, const N: usize>((id, entity): (GenID<E>, &E)) -> SpatialEntryRef<'_, P, GenID<E>, E::Value, N>
where
    E: ISpatialEntity<P, N>,
{
    SpatialEntry::new(id, entity.rect(), entity.value())
}
fn entry_mut<E, P, const N: usize>((id, entity): (GenID<E>, &mut E)) -> SpatialEntryMut<'_, P, GenID<E>, E::Value, N>
where
    E: ISpatialEntity<P, N>,
{
    let bounding_box = entity.rect();
    SpatialEntry::new(id, bounding_box, entity.value_mut())
}
fn entry_owned<E, P, const N: usize>((id, entity): (GenID<E>, E)) -> SpatialEntry<P, GenID<E>, E::Value, N>
where
    E: ISpatialEntity<P, N>,
{
    let bounding_box = entity.rect();
    SpatialEntry::new(id, bounding_box, entity.into_value())
}

/// Every entity with its id, by slot.
impl<'a, E, P, const N: usize, A> IntoIterator for &'a SpatialEntitiesOf<E, P, N, A>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    type Item = SpatialEntryRef<'a, P, GenID<E>, E::Value, N>;
    type IntoIter = std::iter::Map<<&'a GenVec<E> as IntoIterator>::IntoIter, fn((GenID<E>, &'a E)) -> Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        (&self.entities).into_iter().map(entry_ref as fn((GenID<E>, &'a E)) -> Self::Item)
    }
}
/// Every entity with its id, by slot. Its rectangle is read only (see [`SpatialEntitiesOf::set_rect`]).
impl<'a, E, P, const N: usize, A> IntoIterator for &'a mut SpatialEntitiesOf<E, P, N, A>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    type Item = SpatialEntryMut<'a, P, GenID<E>, E::Value, N>;
    type IntoIter = std::iter::Map<<&'a mut GenVec<E> as IntoIterator>::IntoIter, fn((GenID<E>, &'a mut E)) -> Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        (&mut self.entities).into_iter().map(entry_mut as fn((GenID<E>, &'a mut E)) -> Self::Item)
    }
}
/// Every entity moved out, with its id, by slot.
impl<E, P, const N: usize, A> IntoIterator for SpatialEntitiesOf<E, P, N, A>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    type Item = SpatialEntry<P, GenID<E>, E::Value, N>;
    type IntoIter = std::iter::Map<<GenVec<E> as IntoIterator>::IntoIter, fn((GenID<E>, E)) -> Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.entities.into_iter().map(entry_owned as fn((GenID<E>, E)) -> Self::Item)
    }
}

impl<E, P, const N: usize, A> Default for SpatialEntitiesOf<E, P, N, A>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    fn default() -> Self {
        Self {
            entities: GenVec::new(),
            indexed: Vec::new(),
            index: Default::default(),
        }
    }
}

impl<E, P, const N: usize, A> Clone for SpatialEntitiesOf<E, P, N, A>
where
    E: Clone,
    P: SpatialScalar,
    A: SpatialAcceleration,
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
impl<E, P, const N: usize, A> PartialEq for SpatialEntitiesOf<E, P, N, A>
where
    E: PartialEq,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    fn eq(&self, other: &Self) -> bool {
        self.entities.iter().eq(other.entities.iter())
    }
}

impl<E, P, const N: usize, A> fmt::Debug for SpatialEntitiesOf<E, P, N, A>
where
    E: fmt::Debug,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.entities.iter()).finish()
    }
}

impl<E, P, const N: usize, A> FromIterator<(Rectangle<P, N>, E::Value)> for SpatialEntitiesOf<E, P, N, A>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    fn from_iter<I: IntoIterator<Item = (Rectangle<P, N>, E::Value)>>(iter: I) -> Self {
        let mut spatial = Self::new();
        spatial.extend(iter);
        spatial
    }
}
impl<E, P, const N: usize, A> Extend<(Rectangle<P, N>, E::Value)> for SpatialEntitiesOf<E, P, N, A>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    fn extend<I: IntoIterator<Item = (Rectangle<P, N>, E::Value)>>(&mut self, iter: I) {
        for (rect, value) in iter {
            self.insert(rect, value);
        }
    }
}

impl<E, P, const N: usize, A> Length for SpatialEntitiesOf<E, P, N, A>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    fn len(&self) -> usize {
        self.entities.len()
    }
}
impl<E, P, const N: usize, A> Clear for SpatialEntitiesOf<E, P, N, A>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    fn clear(&mut self) {
        self.entities.clear();
        self.indexed.clear();
        self.index.clear();
    }
}

impl<E, P, const N: usize, A> CollectionIndex<GenID<E>> for SpatialEntitiesOf<E, P, N, A>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    type Output = E::Value;
    type Ref<'a>
        = &'a E::Value
    where
        Self: 'a,
        Self::Output: 'a;
}
impl<E, P, const N: usize, A> CollectionIndexMut<GenID<E>> for SpatialEntitiesOf<E, P, N, A>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    type RefMut<'a>
        = &'a mut E::Value
    where
        Self: 'a,
        Self::Output: 'a;
}
/// The value of the entity: its rectangle changes with [`SpatialEntitiesOf::set_rect`].
impl<E, P, const N: usize, A> Get<GenID<E>> for SpatialEntitiesOf<E, P, N, A>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    fn get<'a>(&'a self, id: GenID<E>) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        self.entities.get(id).map(|entity| entity.value())
    }
}
/// The value of the entity: its rectangle changes with [`SpatialEntitiesOf::set_rect`].
impl<E, P, const N: usize, A> GetMut<GenID<E>> for SpatialEntitiesOf<E, P, N, A>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    fn get_mut<'a>(&'a mut self, id: GenID<E>) -> Option<Self::RefMut<'a>>
    where
        Self::Output: 'a,
    {
        self.entities.get_mut(id).map(|entity| entity.value_mut())
    }
}
impl<E, P, const N: usize, A> GetManyMut<GenID<E>> for SpatialEntitiesOf<E, P, N, A>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    fn try_get_many_mut<'a, const K: usize>(&'a mut self, ids: [GenID<E>; K]) -> Result<[Self::RefMut<'a>; K], ManyMutError>
    where
        Self::Output: 'a,
    {
        let entities = GetManyMut::try_get_many_mut(&mut self.entities, ids)?;
        Ok(entities.map(|entity| entity.value_mut()))
    }
}
/// Panics if there is no such entity.
impl<E, P, const N: usize, A> Index<GenID<E>> for SpatialEntitiesOf<E, P, N, A>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    type Output = E::Value;
    #[track_caller]
    fn index(&self, id: GenID<E>) -> &E::Value {
        self.get_or_panic(id)
    }
}
/// Panics if there is no such entity.
impl<E, P, const N: usize, A> IndexMut<GenID<E>> for SpatialEntitiesOf<E, P, N, A>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    #[track_caller]
    fn index_mut(&mut self, id: GenID<E>) -> &mut E::Value {
        self.get_mut_or_panic(id)
    }
}
impl<E, P, const N: usize, A> Remove<GenID<E>> for SpatialEntitiesOf<E, P, N, A>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    type Output = E;
    fn remove(&mut self, id: GenID<E>) -> Option<E> {
        Self::remove(self, id)
    }
}

/// The values are the ones of the entities, found by their id.
impl<E, P, const N: usize, A> ISpatialRef<P, N> for SpatialEntitiesOf<E, P, N, A>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    type Key = GenID<E>;
    type Value = E::Value;

    fn at<'a>(&'a self, id: GenID<E>) -> impl Iterator<Item = SpatialEntryRef<'a, P, GenID<E>, E::Value, N>>
    where
        E::Value: 'a,
    {
        self.entities.get(id).map(|entity| entry_ref((id, entity))).into_iter()
    }
    fn rect_of(&self, id: GenID<E>) -> Option<Rectangle<P, N>> {
        self.rect(id)
    }

    fn entries<'a>(&'a self) -> impl Iterator<Item = SpatialEntryRef<'a, P, GenID<E>, E::Value, N>>
    where
        E::Value: 'a,
    {
        self.into_iter()
    }

    /// Ordered by their slot in the [`GenVec`].
    fn iter_rect<'a>(&'a self, rect: Rectangle<P, N>) -> impl Iterator<Item = SpatialEntryRef<'a, P, GenID<E>, E::Value, N>>
    where
        E::Value: 'a,
    {
        self.candidates(rect).into_iter().filter_map(move |slot| {
            let entity = self.entities.get_from_index(slot)?;
            if !overlaps(&entity.rect(), &rect) {
                return None;
            }
            Some(entry_ref((self.entities.index_to_id(slot), entity)))
        })
    }
}

impl<E, P, const N: usize, A> ISpatialMut<P, N> for SpatialEntitiesOf<E, P, N, A>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    fn at_mut<'a>(&'a mut self, id: GenID<E>) -> impl Iterator<Item = SpatialEntryMut<'a, P, GenID<E>, E::Value, N>>
    where
        E::Value: 'a,
    {
        self.entities.get_mut(id).map(|entity| entry_mut((id, entity))).into_iter()
    }

    fn entries_mut<'a>(&'a mut self) -> impl Iterator<Item = SpatialEntryMut<'a, P, GenID<E>, E::Value, N>>
    where
        E::Value: 'a,
    {
        self.into_iter()
    }

    /// Ordered by their slot in the [`GenVec`]. The entities are checked in order up to the last candidate
    /// given by the acceleration (the [`GenVec`] has no access to several values by slot).
    fn iter_rect_mut<'a>(&'a mut self, rect: Rectangle<P, N>) -> impl Iterator<Item = SpatialEntryMut<'a, P, GenID<E>, E::Value, N>>
    where
        E::Value: 'a,
    {
        let candidates = self.candidates(rect);
        let last = candidates.last().copied();
        let mut candidates = candidates.into_iter().peekable();
        self.entities
            .iter_mut()
            .take_while(move |(id, _)| last.is_some_and(|last| id.index() <= last))
            .filter_map(move |(id, entity)| {
                while candidates.next_if(|slot| *slot < id.index()).is_some() {}
                candidates.next_if_eq(&id.index())?;
                if !overlaps(&entity.rect(), &rect) {
                    return None;
                }
                Some(entry_mut((id, entity)))
            })
    }
}

/// Serialized as its [`GenVec`] of entities only: how it is accelerated doesn't change the format.
#[cfg(feature = "serde")]
impl<E, P, const N: usize, A> Serialize for SpatialEntitiesOf<E, P, N, A>
where
    E: Serialize,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.entities.serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de, E, P, const N: usize, A> Deserialize<'de> for SpatialEntitiesOf<E, P, N, A>
where
    E: ISpatialEntity<P, N> + Deserialize<'de>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        GenVec::deserialize(deserializer).map(Self::from_entities)
    }
}

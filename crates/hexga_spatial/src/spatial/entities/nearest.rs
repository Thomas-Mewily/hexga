//! Where the nearest searches ([`ISpatialIterNearestId`]...) of the spatials find the entities: by ref
//! ([`SpatialEntitiesNearestRef`]), by mut ([`SpatialEntitiesNearestMut`]) and by value ([`SpatialEntitiesIntoNearest`]).
//!
//! The keys are the ids of the entities. By mut and by value, an entity is read only while it isn't given.
use super::ispatial::{get_in_area, ViewArea};
use super::*;

/// The hitbox of an entity: its rectangle.
type Hitbox<P, const N: usize> = RectOf<P, N>;

/// The largest side of the first stored entity, to choose the size of the first search.
fn first_radius<E, P, const N: usize, Gen>(entities: &impl GenStorage<SpatialEntity<E, P, N>, Gen>) -> Option<P>
where
    P: Number,
    Gen: GenerationalIndex,
{
    let (_, entity) = entities.iter().next()?;
    let size = entity.rect().size;
    (0..N).map(|axis| size[axis]).reduce(|a, b| if b > a { b } else { a })
}

/// The slots of the entities whose rectangle in the index can overlap the area, or every slot for `None`.
fn query_slots<'b, P, const N: usize, I>(index: &'b I, slot_count: usize, area: Option<RectOf<P, N>>) -> EitherIter<impl Iterator<Item = usize> + 'b, std::ops::Range<usize>>
where
    P: Number,
    I: SpatialIndexQuery<usize, P, N>,
{
    match area {
        Some(area) => EitherIter::Left(index.query_intersect_rect_non_determinist(area)),
        None => EitherIter::Right(0..slot_count),
    }
}

/// The distance from the entity to the target, and its rectangle.
fn entity_distance<E, P, const N: usize, Q>(entity: &SpatialEntity<E, P, N>, target: &Q) -> (P, RectOf<P, N>)
where
    P: Number,
    Hitbox<P, N>: Distance<Q, Output = P>,
{
    (entity.hitbox().distance_to(target), entity.rect())
}

/// The entities of a view or of a spatial, by ref: their keys are their ids.
pub struct SpatialEntitiesNearestRef<'b, E, P, const N: usize, A = SpatialAccelerationDefault, Gen = Generation, Storage = GenVecOf<SpatialEntity<E, P, N>, Gen>, Edit = ()>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    spatial: &'b SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>,
    area: ViewArea<P, N>,
}

impl<'b, E, P, const N: usize, A, Gen, Storage, Edit> SpatialEntitiesNearestRef<'b, E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    pub(super) fn new(spatial: &'b SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>, area: ViewArea<P, N>) -> Self {
        Self { spatial, area }
    }
}

impl<'b, E, P, const N: usize, A, Gen, Storage, Edit> SpatialNearestSource<GenIDOf<SpatialEntity<E, P, N>, Gen>, Hitbox<P, N>, P, N> for SpatialEntitiesNearestRef<'b, E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    fn nearest_len(&self) -> usize {
        if self.area.is_nothing() { 0 } else { self.spatial.entities.len() }
    }
    fn nearest_first_radius(&self) -> Option<P> {
        first_radius(&self.spatial.entities)
    }
    fn nearest_view(&self) -> Option<RectOf<P, N>> {
        self.area.view()
    }
    fn nearest_query(&self, area: Option<RectOf<P, N>>) -> impl Iterator<Item = GenIDOf<SpatialEntity<E, P, N>, Gen>> {
        let entities = &self.spatial.entities;
        query_slots(&self.spatial.index, entities.slot_count(), area).filter_map(move |slot| entities.get_from_index(slot).map(|_| entities.index_to_id(slot)))
    }
    fn nearest_distance<Q>(&self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>, target: &Q) -> Option<(P, RectOf<P, N>)>
    where
        Hitbox<P, N>: Distance<Q, Output = P>,
    {
        self.spatial.entities.get_value(id).map(|entity| entity_distance(entity, target))
    }
}

/// By ref: every entry is given once, nothing is removed.
impl<'b, E, P, const N: usize, A, Gen, Storage, Edit> SpatialNearestTake<GenIDOf<SpatialEntity<E, P, N>, Gen>> for SpatialEntitiesNearestRef<'b, E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    type Item = SpatialEntryRef<'b, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>;

    fn nearest_take(&mut self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>) -> Option<Self::Item> {
        let spatial = self.spatial;
        get_in_area(spatial, self.area, id)
    }
}

/// The entities of a view or of a spatial, read only. A step of a moving search.
pub(super) struct SlotSource<'b, E, P, const N: usize, I, Gen, Storage> {
    entities: &'b Storage,
    index: &'b I,
    area: ViewArea<P, N>,
    entity: PhantomData<fn() -> (SpatialEntity<E, P, N>, Gen)>,
}

impl<'b, E, P, const N: usize, I, Gen, Storage> SlotSource<'b, E, P, N, I, Gen, Storage> {
    pub(super) fn new(entities: &'b Storage, index: &'b I, area: ViewArea<P, N>) -> Self {
        Self { entities, index, area, entity: PhantomData }
    }
}

impl<'b, E, P, const N: usize, I, Gen, Storage> SpatialNearestSource<GenIDOf<SpatialEntity<E, P, N>, Gen>, Hitbox<P, N>, P, N> for SlotSource<'b, E, P, N, I, Gen, Storage>
where
    P: Number,
    I: SpatialIndexQuery<usize, P, N>,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    fn nearest_len(&self) -> usize {
        if self.area.is_nothing() { 0 } else { self.entities.len() }
    }
    fn nearest_first_radius(&self) -> Option<P> {
        first_radius(self.entities)
    }
    fn nearest_view(&self) -> Option<RectOf<P, N>> {
        self.area.view()
    }
    fn nearest_query(&self, area: Option<RectOf<P, N>>) -> impl Iterator<Item = GenIDOf<SpatialEntity<E, P, N>, Gen>> {
        let entities = self.entities;
        query_slots(self.index, entities.slot_count(), area).filter_map(move |slot| entities.get_from_index(slot).map(|_| entities.index_to_id(slot)))
    }
    fn nearest_distance<Q>(&self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>, target: &Q) -> Option<(P, RectOf<P, N>)>
    where
        Hitbox<P, N>: Distance<Q, Output = P>,
    {
        self.entities.get_value(id).map(|entity| entity_distance(entity, target))
    }
}

/// The entities of a mutable view or of a spatial, by mut.
pub struct SpatialEntitiesNearestMut<'b, E: 'b, P, const N: usize, A = SpatialAccelerationDefault, Gen = Generation, Storage = GenVecOf<SpatialEntity<E, P, N>, Gen>, Edit = ()>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen> + 'b,
{
    entities: Storage::DisjointMut<'b>,
    index: &'b A::Index<P, N>,
    area: ViewArea<P, N>,
    len: usize,
    slot_count: usize,
    first_radius: Option<P>,
    /// The policy of the spatial it comes from.
    edit: PhantomData<fn() -> Edit>,
}

impl<'b, E, P, const N: usize, A, Gen, Storage, Edit> SpatialEntitiesNearestMut<'b, E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    SpatialEntity<E, P, N>: 'b,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen> + 'b,
{
    pub(super) fn new(spatial: &'b mut SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>, area: ViewArea<P, N>) -> Self {
        let (len, slot_count, first_radius) = (spatial.entities.len(), spatial.entities.slot_count(), first_radius(&spatial.entities));
        let SpatialEntitiesOf { entities, index, .. } = spatial;
        Self {
            entities: entities.disjoint_mut(),
            index,
            area,
            len: if area.is_nothing() { 0 } else { len },
            slot_count,
            first_radius,
            edit: PhantomData,
        }
    }
}

impl<'b, E, P, const N: usize, A, Gen, Storage, Edit> SpatialNearestSource<GenIDOf<SpatialEntity<E, P, N>, Gen>, Hitbox<P, N>, P, N> for SpatialEntitiesNearestMut<'b, E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    SpatialEntity<E, P, N>: 'b,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen> + 'b,
{
    fn nearest_len(&self) -> usize {
        self.len
    }
    fn nearest_first_radius(&self) -> Option<P> {
        self.first_radius
    }
    fn nearest_view(&self) -> Option<RectOf<P, N>> {
        self.area.view()
    }
    fn nearest_query(&self, area: Option<RectOf<P, N>>) -> impl Iterator<Item = GenIDOf<SpatialEntity<E, P, N>, Gen>> {
        query_slots(self.index, self.slot_count, area).filter_map(|slot| self.entities.get_id_from_index(slot))
    }
    fn nearest_distance<Q>(&self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>, target: &Q) -> Option<(P, RectOf<P, N>)>
    where
        Hitbox<P, N>: Distance<Q, Output = P>,
    {
        // Never given yet: no entry borrows it.
        if self.entities.get_id_from_index(id.index()) != Some(id) {
            return None;
        }
        self.entities.get_from_index(id.index()).map(|entity| entity_distance(entity, target))
    }
}
impl<'b, E, P, const N: usize, A, Gen, Storage, Edit> SpatialNearestTake<GenIDOf<SpatialEntity<E, P, N>, Gen>> for SpatialEntitiesNearestMut<'b, E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    SpatialEntity<E, P, N>: 'b,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen> + 'b,
{
    type Item = SpatialEntryMut<'b, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>;

    fn nearest_take(&mut self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>) -> Option<Self::Item> {
        self.entities.get_mut_from_index(id.index()).map(entry_mut)
    }
}

/// The entities of a spatial, moved out.
pub struct SpatialEntitiesIntoNearest<E, P, const N: usize, A = SpatialAccelerationDefault, Gen = Generation, Storage = GenVecOf<SpatialEntity<E, P, N>, Gen>, Edit = ()>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    spatial: SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>,
}

impl<E, P, const N: usize, A, Gen, Storage, Edit> SpatialEntitiesIntoNearest<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    pub(super) fn new(spatial: SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>) -> Self {
        Self { spatial }
    }
}

impl<E, P, const N: usize, A, Gen, Storage, Edit> SpatialNearestSource<GenIDOf<SpatialEntity<E, P, N>, Gen>, Hitbox<P, N>, P, N> for SpatialEntitiesIntoNearest<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    fn nearest_len(&self) -> usize {
        self.spatial.entities.len()
    }
    fn nearest_first_radius(&self) -> Option<P> {
        first_radius(&self.spatial.entities)
    }
    fn nearest_view(&self) -> Option<RectOf<P, N>> {
        None
    }
    fn nearest_query(&self, area: Option<RectOf<P, N>>) -> impl Iterator<Item = GenIDOf<SpatialEntity<E, P, N>, Gen>> {
        let entities = &self.spatial.entities;
        query_slots(&self.spatial.index, entities.slot_count(), area).filter_map(move |slot| entities.get_from_index(slot).map(|_| entities.index_to_id(slot)))
    }
    fn nearest_distance<Q>(&self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>, target: &Q) -> Option<(P, RectOf<P, N>)>
    where
        Hitbox<P, N>: Distance<Q, Output = P>,
    {
        self.spatial.entities.get_value(id).map(|entity| entity_distance(entity, target))
    }
}
impl<E, P, const N: usize, A, Gen, Storage, Edit> SpatialNearestTake<GenIDOf<SpatialEntity<E, P, N>, Gen>> for SpatialEntitiesIntoNearest<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    type Item = SpatialEntry<GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>;

    fn nearest_take(&mut self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>) -> Option<Self::Item> {
        // The index still has it, but it is never given twice.
        let entity = self.spatial.entities.remove(id)?;
        Some(entry_owned((id, entity)))
    }
}

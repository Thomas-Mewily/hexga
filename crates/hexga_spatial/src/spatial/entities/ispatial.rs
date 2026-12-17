//! The spatial interface ([`ispatial`]) of the spatials: a view, a mutable view, and a moving view.
use super::nearest::{SlotSource, SpatialEntitiesIntoNearest, SpatialEntitiesNearestMut, SpatialEntitiesNearestRef};
use super::*;
use crate::ispatial::whole_space;
use std::ops::ControlFlow;

/// The hitbox of an entity: its rectangle.
type Hitbox<P, const N: usize> = RectOf<P, N>;
/// The acceleration index of a spatial.
type Index<A, P, const N: usize> = <A as SpatialAcceleration>::Index<P, N>;
/// How an entity is moved: in this index.
type Moved<A, P, const N: usize> = SpatialMoveInIndex<Index<A, P, N>>;

/// What a view looks at.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum ViewArea<P, const N: usize> {
    /// Every entity: the rectangle of the view is the whole space.
    All,
    /// The entities overlapping the rectangle (touching it included).
    Rect(RectOf<P, N>),
    /// No entity: cropped outside of the view. The rectangle of the view is still the (empty) intersection.
    ///
    /// Needed because the intervals are closed: an empty intersection is a rectangle of size zero, which is a point
    /// touching some entities.
    Nothing(RectOf<P, N>),
}

impl<P, const N: usize> ViewArea<P, N>
where
    P: Number,
{
    fn rect(&self) -> RectOf<P, N> {
        match self {
            Self::All => whole_space(),
            Self::Rect(rect) | Self::Nothing(rect) => *rect,
        }
    }

    /// What to look for: [`ViewArea::All`] also for a rectangle that is the whole space.
    pub(super) fn query(&self) -> Self {
        match self {
            Self::Rect(rect) if *rect == whole_space() => Self::All,
            area => *area,
        }
    }

    /// The rectangle the entities overlap, `None` for every entity (or none).
    pub(super) fn view(&self) -> Option<RectOf<P, N>> {
        match self.query() {
            Self::Rect(rect) => Some(rect),
            _ => None,
        }
    }

    /// No entity is inside it.
    pub(super) fn is_nothing(&self) -> bool {
        matches!(self, Self::Nothing(_))
    }

    /// An entity whose rectangle is `rect` is inside the view.
    pub(super) fn sees(&self, rect: &RectOf<P, N>) -> bool {
        match self {
            Self::All => true,
            Self::Rect(view) => overlaps(rect, view),
            Self::Nothing(_) => false,
        }
    }

    fn crop(&mut self, subrect: RectOf<P, N>) {
        *self = match *self {
            // Not intersected with the whole space: it can't hold the whole range of a signed integer.
            Self::All => Self::Rect(subrect),
            Self::Rect(rect) if overlaps(&rect, &subrect) => Self::Rect(rect.intersect_or_empty(subrect)),
            Self::Rect(rect) | Self::Nothing(rect) => Self::Nothing(rect.intersect_or_empty(subrect)),
        };
    }
}

/// A read only view of the entities overlapping a rectangle (touching it included).
///
/// Every entity before a crop: its rectangle is then the whole space. No entity after a crop outside of it.
pub struct SpatialEntitiesView<'a, E, P, const N: usize, A = SpatialAccelerationDefault, Gen = Generation, Storage = GenVecOf<SpatialEntity<E, P, N>, Gen>, Edit = ()>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    spatial: &'a SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>,
    area: ViewArea<P, N>,
}
/// A mutable view of the entities overlapping a rectangle (touching it included): their value can change.
///
/// Every entity before a crop: its rectangle is then the whole space. No entity after a crop outside of it.
pub struct SpatialEntitiesViewMut<'a, E, P, const N: usize, A = SpatialAccelerationDefault, Gen = Generation, Storage = GenVecOf<SpatialEntity<E, P, N>, Gen>, Edit = ()>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    spatial: &'a mut SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>,
    area: ViewArea<P, N>,
}
/// A moving view of the entities overlapping a rectangle (touching it included): their value and their rectangle can
/// change ([`ISpatialIterMove::for_each_move`]...).
///
/// Every entity before a crop: its rectangle is then the whole space. No entity after a crop outside of it.
pub struct SpatialEntitiesViewMove<'a, E, P, const N: usize, A = SpatialAccelerationDefault, Gen = Generation, Storage = GenVecOf<SpatialEntity<E, P, N>, Gen>, Edit = ()>
where
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    spatial: &'a mut SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>,
    area: ViewArea<P, N>,
}

impl<'a, E, P, const N: usize, A, Gen, Storage, Edit> Clone for SpatialEntitiesView<'a, E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    fn clone(&self) -> Self {
        *self
    }
}
impl<'a, E, P, const N: usize, A, Gen, Storage, Edit> Copy for SpatialEntitiesView<'a, E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
}

macro_rules! impl_view {
    ($view:ident) => {
        impl<'a, E, P, const N: usize, A, Gen, Storage, Edit> GetPosition<P, N> for $view<'a, E, P, N, A, Gen, Storage, Edit>
        where
            Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
            P: Number,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
        {
            fn pos(&self) -> Vector<P, N> {
                self.area.rect().pos
            }
        }
        impl<'a, E, P, const N: usize, A, Gen, Storage, Edit> GetSize<P, N> for $view<'a, E, P, N, A, Gen, Storage, Edit>
        where
            Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
            P: Number,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
        {
            fn size(&self) -> Vector<P, N> {
                self.area.rect().size
            }
        }
        /// Moves the view: never refused.
        impl<'a, E, P, const N: usize, A, Gen, Storage, Edit> SetPosition<P, N> for $view<'a, E, P, N, A, Gen, Storage, Edit>
        where
            Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
            P: Number,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
        {
            fn set_pos(&mut self, pos: Vector<P, N>) -> bool {
                self.set_rect(RectOf::new(pos, self.size()))
            }
        }
        /// Resizes the view from its start: never refused.
        impl<'a, E, P, const N: usize, A, Gen, Storage, Edit> SetSize<P, N> for $view<'a, E, P, N, A, Gen, Storage, Edit>
        where
            Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
            P: Number,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
        {
            fn set_size(&mut self, size: Vector<P, N>) -> bool {
                self.set_rect(RectOf::new(self.pos(), size))
            }
        }
        /// Never refused: the space has no bounds. The view then looks at this rectangle, also after an empty crop.
        impl<'a, E, P, const N: usize, A, Gen, Storage, Edit> SetRectangle<P, N> for $view<'a, E, P, N, A, Gen, Storage, Edit>
        where
            Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
            P: Number,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
        {
            fn set_rect(&mut self, rect: RectOf<P, N>) -> bool {
                self.area = ViewArea::Rect(rect);
                true
            }
            unsafe fn set_rect_unchecked(&mut self, rect: RectOf<P, N>) {
                self.area = ViewArea::Rect(rect);
            }
            /// A crop outside of the view (not even touching it) leaves no entity.
            unsafe fn set_rect_cropped(&mut self, _current: RectOf<P, N>, subrect: RectOf<P, N>) {
                self.area.crop(subrect);
            }
        }
    };
}
impl_view!(SpatialEntitiesView);
impl_view!(SpatialEntitiesViewMut);
impl_view!(SpatialEntitiesViewMove);

/// The entities of a [`SpatialEntitiesView`]. Cropped candidates are ordered by slot.
pub struct SpatialEntitiesIter<'a, E, P, const N: usize, Gen = Generation, Storage = GenVecOf<SpatialEntity<E, P, N>, Gen>>
where
    SpatialEntity<E, P, N>: 'a,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    entities: &'a Storage,
    slots: Slots<'a, E, P, N, Gen, Storage>,
}
enum Slots<'a, E, P, const N: usize, Gen, Storage>
where
    SpatialEntity<E, P, N>: 'a,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen> + 'a,
{
    All(Storage::Iter<'a>),
    /// The candidates of the index, to check against the rectangle.
    Rect(std::vec::IntoIter<usize>, RectOf<P, N>),
    Nothing,
}

impl<'a, E, P, const N: usize, Gen, Storage> Iterator for SpatialEntitiesIter<'a, E, P, N, Gen, Storage>
where
    E: 'a,
    P: Number,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    type Item = SpatialEntryRef<'a, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>;

    fn next(&mut self) -> Option<Self::Item> {
        let (id, entity) = match &mut self.slots {
            Slots::All(entities) => entities.next()?,
            Slots::Rect(candidates, rect) => loop {
                let slot = candidates.next()?;
                let Some(entity) = self.entities.get_from_index(slot) else {
                    continue;
                };
                if overlaps(&entity.rect(), rect) {
                    break (self.entities.index_to_id(slot), entity);
                }
            },
            Slots::Nothing => return None,
        };
        Some(entry_ref((id, entity)))
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        match &self.slots {
            Slots::All(entities) => entities.size_hint(),
            Slots::Rect(candidates, _) => (0, Some(candidates.len())),
            Slots::Nothing => (0, Some(0)),
        }
    }
}

/// The entities of a mutable or moving view. Cropped candidates are ordered by slot.
enum SlotsMut<'a, E, P, const N: usize, Gen, Storage>
where
    SpatialEntity<E, P, N>: 'a,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen> + 'a,
{
    All(Storage::IterMut<'a>),
    /// The candidates of the index (sorted, without duplicate), to check against the rectangle.
    Rect(Storage::DisjointMut<'a>, std::vec::IntoIter<usize>, RectOf<P, N>),
    Nothing,
}

impl<'a, E, P, const N: usize, Gen, Storage> SlotsMut<'a, E, P, N, Gen, Storage>
where
    P: Number,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen> + 'a,
{
    /// `candidates`: the candidates of the index for a [`ViewArea::Rect`].
    fn new(entities: &'a mut Storage, area: ViewArea<P, N>, candidates: Vec<usize>) -> Self {
        match area {
            ViewArea::All => Self::All(entities.iter_mut()),
            ViewArea::Rect(rect) => Self::Rect(entities.disjoint_mut(), candidates.into_iter(), rect),
            ViewArea::Nothing(_) => Self::Nothing,
        }
    }

    fn next(&mut self) -> Option<(GenIDOf<SpatialEntity<E, P, N>, Gen>, &'a mut SpatialEntity<E, P, N>)> {
        match self {
            Self::All(entities) => entities.next(),
            Self::Rect(entities, candidates, rect) => loop {
                let slot = candidates.next()?;
                if entities.get_from_index(slot).is_some_and(|entity| overlaps(&entity.rect(), rect)) {
                    break entities.get_mut_from_index(slot);
                }
            },
            Self::Nothing => None,
        }
    }
}

/// The entities of a [`SpatialEntitiesViewMut`] (or of a moving view). Cropped candidates are ordered by slot.
pub struct SpatialEntitiesIterMut<'a, E, P, const N: usize, Gen = Generation, Storage = GenVecOf<SpatialEntity<E, P, N>, Gen>>
where
    SpatialEntity<E, P, N>: 'a,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen> + 'a,
{
    slots: SlotsMut<'a, E, P, N, Gen, Storage>,
}

impl<'a, E, P, const N: usize, Gen, Storage> Iterator for SpatialEntitiesIterMut<'a, E, P, N, Gen, Storage>
where
    E: 'a,
    P: Number,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen> + 'a,
{
    type Item = SpatialEntryMut<'a, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>;

    fn next(&mut self) -> Option<Self::Item> {
        self.slots.next().map(entry_mut)
    }
}

/// The candidates of the index for the area, sorted and without duplicate (empty if it isn't a rectangle).
fn area_candidates<E, P, const N: usize, A, Gen, Storage, Edit>(spatial: &SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>, area: ViewArea<P, N>) -> Vec<usize>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    match area {
        ViewArea::Rect(rect) => spatial.candidates(rect),
        _ => Vec::new(),
    }
}

/// The entities of the area, read only.
fn iter_area<'a, E, P, const N: usize, A, Gen, Storage, Edit>(spatial: &'a SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>, area: ViewArea<P, N>) -> SpatialEntitiesIter<'a, E, P, N, Gen, Storage>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    let entities = &spatial.entities;
    let slots = match area.query() {
        ViewArea::All => Slots::All(entities.iter()),
        ViewArea::Rect(rect) => Slots::Rect(spatial.candidates(rect).into_iter(), rect),
        ViewArea::Nothing(_) => Slots::Nothing,
    };
    SpatialEntitiesIter { entities, slots }
}
/// The entities of the area: their value can change.
fn iter_area_mut<'a, E, P, const N: usize, A, Gen, Storage, Edit>(
    spatial: &'a mut SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>,
    area: ViewArea<P, N>,
) -> SpatialEntitiesIterMut<'a, E, P, N, Gen, Storage>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    let area = area.query();
    let candidates = area_candidates(spatial, area);
    SpatialEntitiesIterMut {
        slots: SlotsMut::new(&mut spatial.entities, area, candidates),
    }
}

/// The entities overlapping the view (touching it included). A full view follows storage order.
impl<'a, E, P, const N: usize, A, Gen, Storage, Edit> IntoIterator for SpatialEntitiesView<'a, E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    type Item = SpatialEntryRef<'a, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>;
    type IntoIter = SpatialEntitiesIter<'a, E, P, N, Gen, Storage>;

    fn into_iter(self) -> Self::IntoIter {
        iter_area(self.spatial, self.area)
    }
}
/// The entities overlapping the view (touching it included). A full view follows storage order.
impl<'b, 'a, E, P, const N: usize, A, Gen, Storage, Edit> IntoIterator for &'b SpatialEntitiesView<'a, E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    type Item = SpatialEntryRef<'b, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>;
    type IntoIter = SpatialEntitiesIter<'b, E, P, N, Gen, Storage>;

    fn into_iter(self) -> Self::IntoIter {
        iter_area(self.spatial, self.area)
    }
}

macro_rules! impl_into_iter_mut {
    ($view:ident) => {
        /// The entities overlapping the view (touching it included): their value can change. A full view follows
        /// storage order.
        impl<'a, E, P, const N: usize, A, Gen, Storage, Edit> IntoIterator for $view<'a, E, P, N, A, Gen, Storage, Edit>
        where
            Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
            P: Number,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
        {
            type Item = SpatialEntryMut<'a, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>;
            type IntoIter = SpatialEntitiesIterMut<'a, E, P, N, Gen, Storage>;

            fn into_iter(self) -> Self::IntoIter {
                iter_area_mut(self.spatial, self.area)
            }
        }
        /// The entities overlapping the view (touching it included): their value can change. A full view follows
        /// storage order.
        impl<'b, 'a, E, P, const N: usize, A, Gen, Storage, Edit> IntoIterator for &'b mut $view<'a, E, P, N, A, Gen, Storage, Edit>
        where
            Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
            P: Number,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
        {
            type Item = SpatialEntryMut<'b, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>;
            type IntoIter = SpatialEntitiesIterMut<'b, E, P, N, Gen, Storage>;

            fn into_iter(self) -> Self::IntoIter {
                iter_area_mut(self.spatial, self.area)
            }
        }
        /// The entities overlapping the view (touching it included). A full view follows storage order.
        impl<'b, 'a, E, P, const N: usize, A, Gen, Storage, Edit> IntoIterator for &'b $view<'a, E, P, N, A, Gen, Storage, Edit>
        where
            Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
            P: Number,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
        {
            type Item = SpatialEntryRef<'b, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>;
            type IntoIter = SpatialEntitiesIter<'b, E, P, N, Gen, Storage>;

            fn into_iter(self) -> Self::IntoIter {
                iter_area(self.spatial, self.area)
            }
        }
    };
}
impl_into_iter_mut!(SpatialEntitiesViewMut);
impl_into_iter_mut!(SpatialEntitiesViewMove);

/// The parts of a view or of the spatial itself (a view of every entity).
impl<'a, E, P, const N: usize, A, Gen, Storage, Edit> SpatialEntitiesView<'a, E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    fn parts(&self) -> (&SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>, ViewArea<P, N>) {
        (self.spatial, self.area)
    }
}
macro_rules! impl_parts_mut {
    ($view:ident) => {
        impl<'a, E, P, const N: usize, A, Gen, Storage, Edit> $view<'a, E, P, N, A, Gen, Storage, Edit>
        where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
            P: Number,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
        {
            fn parts(&self) -> (&SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>, ViewArea<P, N>) {
                (self.spatial, self.area)
            }
            /// The policy is told everything changed: what is changed through a mutable view can't be located.
            fn parts_mut(&mut self) -> (&mut SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>, ViewArea<P, N>) {
                self.spatial.edit.changed_all();
                (self.spatial, self.area)
            }
        }
    };
}
impl_parts_mut!(SpatialEntitiesViewMut);
impl_parts_mut!(SpatialEntitiesViewMove);
impl<E, P, const N: usize, A, Gen, Storage, Edit> SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    fn parts(&self) -> (&Self, ViewArea<P, N>) {
        (self, ViewArea::All)
    }
    /// The policy is told everything changed: what is changed through a mutable view can't be located.
    fn parts_mut(&mut self) -> (&mut Self, ViewArea<P, N>) {
        self.edit.changed_all();
        (self, ViewArea::All)
    }
}

/// The entry of an entity, if it is inside the area.
pub(super) fn get_in_area<E, P, const N: usize, A, Gen, Storage, Edit>(
    spatial: &SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>,
    area: ViewArea<P, N>,
    id: GenIDOf<SpatialEntity<E, P, N>, Gen>,
) -> Option<SpatialEntryRef<'_, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    let entity = spatial.entities.get_value(id)?;
    area.sees(&entity.rect()).then(|| entry_ref((id, entity)))
}

/// Every view, and the spatial itself (every entity): by key, the hitbox of a key, and the keys nearest to a target.
macro_rules! impl_read {
    ([$($lt:lifetime)?] $ty:ty) => {
        /// Any entity of the spatial, also outside the view.
        impl<$($lt, )? E, P, const N: usize, A, Gen, Storage, Edit> ISpatialGetHitbox<GenIDOf<SpatialEntity<E, P, N>, Gen>, Hitbox<P, N>> for $ty
        where
            Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
            P: Number,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
        {
            fn get_hitbox(&self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>) -> Option<Hitbox<P, N>> {
                self.parts().0.rect(id)
            }
        }
        impl<$($lt, )? E, P, const N: usize, A, Gen, Storage, Edit> ISpatialIterNearestId<GenIDOf<SpatialEntity<E, P, N>, Gen>, Hitbox<P, N>, P, N> for $ty
        where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
            P: Number,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
        {
            type IterNearestId<'b, Q, W>
                = SpatialNearestIds<GenIDOf<SpatialEntity<E, P, N>, Gen>, Hitbox<P, N>, P, N, Q, SpatialEntitiesNearestRef<'b, E, P, N, A, Gen, Storage, Edit>, W>
            where
                Self: 'b,
                Hitbox<P, N>: 'b + Distance<Q, Output = P>,
                Q: 'b,
                W: BorrowMut<SpatialNearestSearch<GenIDOf<SpatialEntity<E, P, N>, Gen>, P, N>>;

            fn iter_nearest_id_in<'b, Q, W>(&'b self, buffer: W, search: SpatialNearest<GenIDOf<SpatialEntity<E, P, N>, Gen>, Q, P, N>) -> Self::IterNearestId<'b, Q, W>
            where
                Hitbox<P, N>: 'b + Distance<Q, Output = P>,
                Q: 'b,
                W: BorrowMut<SpatialNearestSearch<GenIDOf<SpatialEntity<E, P, N>, Gen>, P, N>>,
            {
                let (spatial, area) = self.parts();
                SpatialNearestIds::new_in(buffer, SpatialEntitiesNearestRef::new(spatial, area), search)
            }
        }
    };
}
impl_read!(['a] SpatialEntitiesView<'a, E, P, N, A, Gen, Storage, Edit>);
impl_read!(['a] SpatialEntitiesViewMut<'a, E, P, N, A, Gen, Storage, Edit>);
impl_read!(['a] SpatialEntitiesViewMove<'a, E, P, N, A, Gen, Storage, Edit>);
impl_read!([] SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>);

/// Every view, by id: the reference is the entry of the entity ([`SpatialEntryRef`]), which derefs to its value.
macro_rules! impl_get {
    ($view:ident) => {
        /// By id, only the entities inside the view: the reference is the entry of the entity ([`SpatialEntryRef`]),
        /// which derefs to its value.
        impl<'a, E, P, const N: usize, A, Gen, Storage, Edit> CollectionIndex<GenIDOf<SpatialEntity<E, P, N>, Gen>> for $view<'a, E, P, N, A, Gen, Storage, Edit>
        where
            Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
            P: Number,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
        {
            type Output = E;
            type Ref<'b>
                = SpatialEntryRef<'b, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>
            where
                Self: 'b,
                Self::Output: 'b;
        }
        impl<'a, E, P, const N: usize, A, Gen, Storage, Edit> Get<GenIDOf<SpatialEntity<E, P, N>, Gen>> for $view<'a, E, P, N, A, Gen, Storage, Edit>
        where
            Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
            P: Number,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
        {
            fn get<'b>(&'b self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>) -> Option<Self::Ref<'b>>
            where
                Self::Output: 'b,
            {
                let (spatial, area) = self.parts();
                get_in_area(spatial, area, id)
            }
        }
        /// Only the entities inside the view ([`Get`]).
        impl<'a, E, P, const N: usize, A, Gen, Storage, Edit> ISpatialGetValue<GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N> for $view<'a, E, P, N, A, Gen, Storage, Edit>
        where
            Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
            P: Number,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
        {
            fn to_entry<'b>(entry: Self::Ref<'b>) -> SpatialEntryRef<'b, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>
            where
                Self: 'b,
            {
                entry
            }
        }
        /// By [`Get`]: the entries of the keys of [`ISpatialIterNearestId`].
        impl<'a, E, P, const N: usize, A, Gen, Storage, Edit> ISpatialIterNearest<GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N> for $view<'a, E, P, N, A, Gen, Storage, Edit>
        where
            Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
            P: Number,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
        {
            type IterNearest<'b, Q, W>
                = SpatialNearestRefs<'b, Self, <Self as ISpatialIterNearestId<GenIDOf<SpatialEntity<E, P, N>, Gen>, Hitbox<P, N>, P, N>>::IterNearestId<'b, Q, W>, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>
            where
                Self: 'b,
                E: 'b,
                Hitbox<P, N>: 'b + Distance<Q, Output = P>,
                Q: 'b,
                W: BorrowMut<SpatialNearestSearch<GenIDOf<SpatialEntity<E, P, N>, Gen>, P, N>>;

            fn iter_nearest_in<'b, Q, W>(&'b self, buffer: W, search: SpatialNearest<GenIDOf<SpatialEntity<E, P, N>, Gen>, Q, P, N>) -> Self::IterNearest<'b, Q, W>
            where
                E: 'b,
                Hitbox<P, N>: 'b + Distance<Q, Output = P>,
                Q: 'b,
                W: BorrowMut<SpatialNearestSearch<GenIDOf<SpatialEntity<E, P, N>, Gen>, P, N>>,
            {
                SpatialNearestRefs::new(self, self.iter_nearest_id_in(buffer, search))
            }
        }
    };
}
impl_get!(SpatialEntitiesView);
impl_get!(SpatialEntitiesViewMut);
impl_get!(SpatialEntitiesViewMove);

/// The mutable views, by id: the reference is the entry of the entity ([`SpatialEntryMut`]), which derefs to its value.
macro_rules! impl_get_mut {
    ($view:ident) => {
        /// By id, only the entities inside the view: the reference is the entry of the entity ([`SpatialEntryMut`]),
        /// which derefs to its value.
        impl<'a, E, P, const N: usize, A, Gen, Storage, Edit> CollectionIndexMut<GenIDOf<SpatialEntity<E, P, N>, Gen>> for $view<'a, E, P, N, A, Gen, Storage, Edit>
        where
            Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
            P: Number,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
        {
            type OutputMut = E;
            type RefMut<'b>
                = SpatialEntryMut<'b, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>
            where
                Self: 'b,
                Self::OutputMut: 'b;
        }
        impl<'a, E, P, const N: usize, A, Gen, Storage, Edit> GetMut<GenIDOf<SpatialEntity<E, P, N>, Gen>> for $view<'a, E, P, N, A, Gen, Storage, Edit>
        where
            Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
            P: Number,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
        {
            fn get_mut<'b>(&'b mut self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>) -> Option<Self::RefMut<'b>>
            where
                Self::OutputMut: 'b,
            {
                let (spatial, area) = self.parts_mut();
                let entity = spatial.entities.get_value_mut(id)?;
                area.sees(&entity.rect()).then(|| entry_mut((id, entity)))
            }
        }
        /// [`ManyMutError::IndexOutOfBounds`] for a missing entity, or an entity outside of the view.
        impl<'a, E, P, const N: usize, A, Gen, Storage, Edit> GetManyMut<GenIDOf<SpatialEntity<E, P, N>, Gen>> for $view<'a, E, P, N, A, Gen, Storage, Edit>
        where
            Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
            P: Number,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
        {
            fn try_get_many_mut<'b, const M: usize>(&'b mut self, ids: [GenIDOf<SpatialEntity<E, P, N>, Gen>; M]) -> Result<[Self::RefMut<'b>; M], ManyMutError>
            where
                Self::OutputMut: 'b,
            {
                let (spatial, area) = self.parts_mut();
                let entities = spatial.entities.try_get_many_values_mut(ids).map_err(|_| ManyMutError::IndexOutOfBounds)?;
                if !entities.iter().all(|entity| area.sees(&entity.rect())) {
                    return Err(ManyMutError::IndexOutOfBounds);
                }
                let mut ids = ids.into_iter();
                Ok(entities.map(|entity| entry_mut((ids.next().expect("as many ids as entities"), entity))))
            }
        }
        /// Only the entities inside the view ([`GetMut`], [`GetManyMut`]).
        impl<'a, E, P, const N: usize, A, Gen, Storage, Edit> ISpatialGetValueMut<GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N> for $view<'a, E, P, N, A, Gen, Storage, Edit>
        where
            Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
            P: Number,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
        {
            fn to_entry_mut<'b>(entry: Self::RefMut<'b>) -> SpatialEntryMut<'b, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>
            where
                Self: 'b,
            {
                entry
            }
        }
    };
}
impl_get_mut!(SpatialEntitiesViewMut);
impl_get_mut!(SpatialEntitiesViewMove);

/// Every entity, the nearest to a target first. The spatial itself isn't a view: its [`Get`] gives the value, not the
/// entry.
impl<E, P, const N: usize, A, Gen, Storage, Edit> ISpatialIterNearest<GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N> for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    type IterNearest<'b, Q, W>
        = SpatialNearestIter<GenIDOf<SpatialEntity<E, P, N>, Gen>, Hitbox<P, N>, P, N, Q, SpatialEntitiesNearestRef<'b, E, P, N, A, Gen, Storage, Edit>, W>
    where
        Self: 'b,
        E: 'b,
        Hitbox<P, N>: 'b + Distance<Q, Output = P>,
        Q: 'b,
        W: BorrowMut<SpatialNearestSearch<GenIDOf<SpatialEntity<E, P, N>, Gen>, P, N>>;

    fn iter_nearest_in<'b, Q, W>(&'b self, buffer: W, search: SpatialNearest<GenIDOf<SpatialEntity<E, P, N>, Gen>, Q, P, N>) -> Self::IterNearest<'b, Q, W>
    where
        E: 'b,
        Hitbox<P, N>: 'b + Distance<Q, Output = P>,
        Q: 'b,
        W: BorrowMut<SpatialNearestSearch<GenIDOf<SpatialEntity<E, P, N>, Gen>, P, N>>,
    {
        SpatialNearestIter::new_in(buffer, SpatialEntitiesNearestRef::new(self, ViewArea::All), search)
    }
}

/// The mutable views, and the spatial itself (every entity): by key, and the entries nearest to a target.
macro_rules! impl_write {
    ([$($lt:lifetime)?] $ty:ty) => {
        impl<$($lt, )? E, P, const N: usize, A, Gen, Storage, Edit> ISpatialIterNearestMut<GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N> for $ty
        where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
            P: Number,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
        {
            type IterNearestMut<'b, Q, W>
                = SpatialNearestIter<GenIDOf<SpatialEntity<E, P, N>, Gen>, Hitbox<P, N>, P, N, Q, SpatialEntitiesNearestMut<'b, E, P, N, A, Gen, Storage, Edit>, W>
            where
                Self: 'b,
                E: 'b,
                Hitbox<P, N>: 'b + Distance<Q, Output = P>,
                Q: 'b,
                W: BorrowMut<SpatialNearestSearch<GenIDOf<SpatialEntity<E, P, N>, Gen>, P, N>>;

            fn iter_nearest_mut_in<'b, Q, W>(&'b mut self, buffer: W, search: SpatialNearest<GenIDOf<SpatialEntity<E, P, N>, Gen>, Q, P, N>) -> Self::IterNearestMut<'b, Q, W>
            where
                E: 'b,
                Hitbox<P, N>: 'b + Distance<Q, Output = P>,
                Q: 'b,
                W: BorrowMut<SpatialNearestSearch<GenIDOf<SpatialEntity<E, P, N>, Gen>, P, N>>,
            {
                let (spatial, area) = self.parts_mut();
                SpatialNearestIter::new_in(buffer, SpatialEntitiesNearestMut::new(spatial, area), search)
            }
        }
    };
}
impl_write!(['a] SpatialEntitiesViewMut<'a, E, P, N, A, Gen, Storage, Edit>);
impl_write!(['a] SpatialEntitiesViewMove<'a, E, P, N, A, Gen, Storage, Edit>);
impl_write!([] SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>);

/// [`for_each_move_in`], sorted by id.
fn for_each_move_sorted<E, P, const N: usize, A, Gen, Storage, F, Edit>(spatial: &mut SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>, area: ViewArea<P, N>, mut f: F)
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
    F: FnMut(SpatialEntryMove<'_, Moved<A, P, N>, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>),
{
    // Taken before any move: the entities of the area don't change while they are given.
    let mut ids: Vec<_> = iter_area(spatial, area).map(|entry| entry.key()).collect();
    ids.sort_unstable();
    let SpatialEntitiesOf { entities, index, .. } = spatial;
    for id in ids {
        if let Some(entity) = entities.get_value_mut(id) {
            f(entry_move(index, id, entity));
        }
    }
}

/// The entities of the area, one at a time: their value and their rectangle can change.
fn for_each_move_in<E, P, const N: usize, A, Gen, Storage, F, Edit>(spatial: &mut SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>, area: ViewArea<P, N>, mut f: F)
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
    F: FnMut(SpatialEntryMove<'_, Moved<A, P, N>, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>),
{
    let area = area.query();
    let candidates = area_candidates(spatial, area);
    let SpatialEntitiesOf { entities, index, .. } = spatial;
    let mut slots = SlotsMut::new(entities, area, candidates);
    while let Some((id, entity)) = slots.next() {
        f(entry_move(index, id, entity));
    }
}

/// The entities of the area, the nearest first, one at a time: their value and their rectangle can change.
fn for_each_nearest_move_of<E, P, const N: usize, A, Gen, Storage, Q, F, W, Edit>(
    mut buffer: W,
    spatial: &mut SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>,
    area: ViewArea<P, N>,
    search: SpatialNearest<GenIDOf<SpatialEntity<E, P, N>, Gen>, Q, P, N>,
    mut f: F,
) where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
    Hitbox<P, N>: Distance<Q, Output = P>,
    F: FnMut(SpatialEntryMove<'_, Moved<A, P, N>, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>) -> ControlFlow<()>,
    W: BorrowMut<SpatialNearestSearch<GenIDOf<SpatialEntity<E, P, N>, Gen>, P, N>>,
{
    let SpatialEntitiesOf { entities, index, .. } = spatial;
    let state = BorrowMut::borrow_mut(&mut buffer);
    state.reset_from_source(&search, &SlotSource::new(entities, index, area));
    let target = search.into_target();
    // The source only lives during a step of the search: the entry then borrows the entities and the index.
    loop {
        let Some(id) = state.next_from(&SlotSource::new(entities, index, area), &target) else {
            break;
        };
        let Some(entity) = entities.get_value_mut(id) else {
            continue;
        };
        if f(entry_move(index, id, entity)).is_break() {
            break;
        }
    }
}

/// The nearest entity of the area, its value and its rectangle can change.
fn nearest_move_in<E, P, const N: usize, A, Gen, Storage, Q, Edit>(
    spatial: &mut SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>,
    area: ViewArea<P, N>,
    search: SpatialNearest<GenIDOf<SpatialEntity<E, P, N>, Gen>, Q, P, N>,
) -> Option<SpatialEntryMove<'_, Moved<A, P, N>, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
    Hitbox<P, N>: Distance<Q, Output = P>,
{
    let id = SpatialNearestIds::new(SpatialEntitiesNearestRef::new(spatial, area), search).next()?;
    let SpatialEntitiesOf { entities, index, .. } = spatial;
    Some(entry_move(index, id, entities.get_value_mut(id)?))
}

/// The moving view, and the spatial itself (every entity): the entities, given one at a time.
macro_rules! impl_move {
    ([$($lt:lifetime)?] $ty:ty) => {
        impl<$($lt, )? E, P, const N: usize, A, Gen, Storage, Edit> ISpatialIterMove<Moved<A, P, N>, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N> for $ty
        where
            Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
            P: Number,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
        {
            fn for_each_move_non_determinist<F>(&mut self, f: F)
            where
                F: FnMut(SpatialEntryMove<'_, Moved<A, P, N>, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>),
            {
                let (spatial, area) = self.parts_mut();
                for_each_move_in(spatial, area, f);
            }
            fn for_each_move<F>(&mut self, f: F)
            where
                F: FnMut(SpatialEntryMove<'_, Moved<A, P, N>, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>),
            {
                let (spatial, area) = self.parts_mut();
                for_each_move_sorted(spatial, area, f);
            }
        }
        impl<$($lt, )? E, P, const N: usize, A, Gen, Storage, Edit> ISpatialIterNearestMove<Moved<A, P, N>, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N> for $ty
        where
            Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
            P: Number,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
        {
            fn for_each_nearest_move_in<Q, F, W>(&mut self, buffer: W, search: SpatialNearest<GenIDOf<SpatialEntity<E, P, N>, Gen>, Q, P, N>, f: F)
            where
                Hitbox<P, N>: Distance<Q, Output = P>,
                F: FnMut(SpatialEntryMove<'_, Moved<A, P, N>, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>) -> ControlFlow<()>,
                W: BorrowMut<SpatialNearestSearch<GenIDOf<SpatialEntity<E, P, N>, Gen>, P, N>>,
            {
                let (spatial, area) = self.parts_mut();
                for_each_nearest_move_of(buffer, spatial, area, search, f);
            }
            fn nearest_move_with<Q>(
                &mut self,
                search: SpatialNearest<GenIDOf<SpatialEntity<E, P, N>, Gen>, Q, P, N>,
            ) -> Option<SpatialEntryMove<'_, Moved<A, P, N>, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>>
            where
                Hitbox<P, N>: Distance<Q, Output = P>,
            {
                let (spatial, area) = self.parts_mut();
                nearest_move_in(spatial, area, search)
            }
        }
    };
}
impl_move!(['a] SpatialEntitiesViewMove<'a, E, P, N, A, Gen, Storage, Edit>);
impl_move!([] SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>);

impl<'a, E, P, const N: usize, A, Gen, Storage, Edit> ISpatialViewMove<Moved<A, P, N>, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>
    for SpatialEntitiesViewMove<'a, E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    fn get_entry_move(&mut self, id: GenIDOf<SpatialEntity<E, P, N>, Gen>) -> Option<SpatialEntryMove<'_, Moved<A, P, N>, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>> {
        let SpatialEntitiesOf { entities, index, .. } = &mut *self.spatial;
        let entity = entities.get_value_mut(id)?;
        if !self.area.sees(&entity.rect()) {
            return None;
        }
        Some(entry_move(index, id, entity))
    }
}

/// Every entity moved out, the nearest first.
impl<E, P, const N: usize, A, Gen, Storage, Edit> ISpatialIntoIterNearest<GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N> for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    type IntoIterNearest<Q, W>
        = SpatialNearestIter<GenIDOf<SpatialEntity<E, P, N>, Gen>, Hitbox<P, N>, P, N, Q, SpatialEntitiesIntoNearest<E, P, N, A, Gen, Storage, Edit>, W>
    where
        Hitbox<P, N>: Distance<Q, Output = P>,
        W: BorrowMut<SpatialNearestSearch<GenIDOf<SpatialEntity<E, P, N>, Gen>, P, N>>;

    fn into_iter_nearest_in<Q, W>(self, buffer: W, search: SpatialNearest<GenIDOf<SpatialEntity<E, P, N>, Gen>, Q, P, N>) -> Self::IntoIterNearest<Q, W>
    where
        Hitbox<P, N>: Distance<Q, Output = P>,
        W: BorrowMut<SpatialNearestSearch<GenIDOf<SpatialEntity<E, P, N>, Gen>, P, N>>,
    {
        SpatialNearestIter::new_in(buffer, SpatialEntitiesIntoNearest::new(self), search)
    }
}

impl<E, P, const N: usize, A, Gen, Storage, Edit> ISpatial<GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N> for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    type Acceleration = Moved<A, P, N>;
}

impl<E, P, const N: usize, A, Gen, Storage, Edit> ISpatialGetView<GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N> for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    type View<'a>
        = SpatialEntitiesView<'a, E, P, N, A, Gen, Storage, Edit>
    where
        Self: 'a,
        E: 'a;
    fn view<'a>(&'a self) -> Self::View<'a> {
        SpatialEntitiesView { spatial: self, area: ViewArea::All }
    }
}
impl<E, P, const N: usize, A, Gen, Storage, Edit> ISpatialGetViewMut<GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N> for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    type ViewMut<'a>
        = SpatialEntitiesViewMut<'a, E, P, N, A, Gen, Storage, Edit>
    where
        Self: 'a,
        E: 'a;
    fn view_mut<'a>(&'a mut self) -> Self::ViewMut<'a> {
        SpatialEntitiesViewMut { spatial: self, area: ViewArea::All }
    }
}
impl<E, P, const N: usize, A, Gen, Storage, Edit> ISpatialGetViewMove<Moved<A, P, N>, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N> for SpatialEntitiesOf<E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    type ViewMove<'a>
        = SpatialEntitiesViewMove<'a, E, P, N, A, Gen, Storage, Edit>
    where
        Self: 'a,
        Moved<A, P, N>: 'a,
        E: 'a;
    fn view_move<'a>(&'a mut self) -> Self::ViewMove<'a> {
        SpatialEntitiesViewMove { spatial: self, area: ViewArea::All }
    }
}

impl<'s, E, P, const N: usize, A, Gen, Storage, Edit> ISpatialGetView<GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N> for SpatialEntitiesView<'s, E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    type View<'a>
        = SpatialEntitiesView<'a, E, P, N, A, Gen, Storage, Edit>
    where
        Self: 'a,
        E: 'a;
    fn view<'a>(&'a self) -> Self::View<'a> {
        *self
    }
}

macro_rules! impl_get_view_of_mut {
    ($view:ident) => {
        impl<'s, E, P, const N: usize, A, Gen, Storage, Edit> ISpatialGetView<GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N> for $view<'s, E, P, N, A, Gen, Storage, Edit>
        where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
            P: Number,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
        {
            type View<'a>
                = SpatialEntitiesView<'a, E, P, N, A, Gen, Storage, Edit>
            where
                Self: 'a,
                E: 'a;
            fn view<'a>(&'a self) -> Self::View<'a> {
                SpatialEntitiesView {
                    spatial: self.spatial,
                    area: self.area,
                }
            }
        }
        impl<'s, E, P, const N: usize, A, Gen, Storage, Edit> ISpatialGetViewMut<GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N> for $view<'s, E, P, N, A, Gen, Storage, Edit>
        where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
            P: Number,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
        {
            type ViewMut<'a>
                = SpatialEntitiesViewMut<'a, E, P, N, A, Gen, Storage, Edit>
            where
                Self: 'a,
                E: 'a;
            fn view_mut<'a>(&'a mut self) -> Self::ViewMut<'a> {
                SpatialEntitiesViewMut {
                    spatial: self.spatial,
                    area: self.area,
                }
            }
        }
    };
}
impl_get_view_of_mut!(SpatialEntitiesViewMut);
impl_get_view_of_mut!(SpatialEntitiesViewMove);

/// Reborrows the moving view.
impl<'s, E, P, const N: usize, A, Gen, Storage, Edit> ISpatialGetViewMove<Moved<A, P, N>, GenIDOf<SpatialEntity<E, P, N>, Gen>, E, Hitbox<P, N>, P, N>
    for SpatialEntitiesViewMove<'s, E, P, N, A, Gen, Storage, Edit>
where
    Edit: SpatialEntitiesPolicy<E, P, N, Gen>,
    P: Number,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<SpatialEntity<E, P, N>, Gen>,
{
    type ViewMove<'a>
        = SpatialEntitiesViewMove<'a, E, P, N, A, Gen, Storage, Edit>
    where
        Self: 'a,
        Moved<A, P, N>: 'a,
        E: 'a;
    fn view_move<'a>(&'a mut self) -> Self::ViewMove<'a> {
        SpatialEntitiesViewMove {
            spatial: self.spatial,
            area: self.area,
        }
    }
}

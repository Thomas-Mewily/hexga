//! The spatial interface ([`ispatial`]) of the spatials: a view, a mutable view, and a moving view.
use super::*;
use std::ptr::NonNull;
use crate::ispatial::{
    whole_space, ISpatialGetView, ISpatialGetViewMove, ISpatialGetViewMut, ISpatialMoveHook, ISpatialViewMove, SpatialEntryMove, SpatialEntryMut, SpatialEntryRef,
};

/// The hitbox of an entity: its rectangle.
type Hitbox<P, const N: usize> = Rectangle<P, N>;

/// What a view looks at.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum ViewArea<P, const N: usize> {
    /// Every entity: the rectangle of the view is the whole space.
    All,
    /// The entities overlapping the rectangle (touching it included).
    Rect(Rectangle<P, N>),
    /// No entity: cropped outside of the view. The rectangle of the view is still the (empty) intersection.
    ///
    /// Needed because the intervals are closed: an empty intersection is a rectangle of size zero, which is a point
    /// touching some entities.
    Nothing(Rectangle<P, N>),
}

impl<P, const N: usize> ViewArea<P, N>
where
    P: SpatialScalar,
{
    fn rect(&self) -> Rectangle<P, N> {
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

    fn crop(&mut self, subrect: Rectangle<P, N>) {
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
pub struct SpatialEntitiesView<'a, E, P, const N: usize, A = SpatialAccelerationDefault, Gen = Generation, Storage = GenVecOf<E, Gen>>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    spatial: &'a SpatialEntitiesOf<E, P, N, A, Gen, Storage>,
    area: ViewArea<P, N>,
}
/// A mutable view of the entities overlapping a rectangle (touching it included): their value can change.
///
/// Every entity before a crop: its rectangle is then the whole space. No entity after a crop outside of it.
pub struct SpatialEntitiesViewMut<'a, E, P, const N: usize, A = SpatialAccelerationDefault, Gen = Generation, Storage = GenVecOf<E, Gen>>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    spatial: &'a mut SpatialEntitiesOf<E, P, N, A, Gen, Storage>,
    area: ViewArea<P, N>,
}
/// A moving view of the entities overlapping a rectangle (touching it included): their value and their rectangle can change.
///
/// Every entity before a crop: its rectangle is then the whole space. No entity after a crop outside of it.
pub struct SpatialEntitiesViewMove<'a, E, P, const N: usize, A = SpatialAccelerationDefault, Gen = Generation, Storage = GenVecOf<E, Gen>>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    spatial: &'a mut SpatialEntitiesOf<E, P, N, A, Gen, Storage>,
    area: ViewArea<P, N>,
}

impl<'a, E, P, const N: usize, A, Gen, Storage> Clone for SpatialEntitiesView<'a, E, P, N, A, Gen, Storage>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    fn clone(&self) -> Self {
        *self
    }
}
impl<'a, E, P, const N: usize, A, Gen, Storage> Copy for SpatialEntitiesView<'a, E, P, N, A, Gen, Storage>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
}

macro_rules! impl_view {
    ($view:ident) => {
        impl<'a, E, P, const N: usize, A, Gen, Storage> GetPosition<P, N> for $view<'a, E, P, N, A, Gen, Storage>
        where
            P: SpatialScalar,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<E, Gen>,
        {
            fn pos(&self) -> Vector<P, N> {
                self.area.rect().pos
            }
        }
        impl<'a, E, P, const N: usize, A, Gen, Storage> GetSize<P, N> for $view<'a, E, P, N, A, Gen, Storage>
        where
            P: SpatialScalar,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<E, Gen>,
        {
            fn size(&self) -> Vector<P, N> {
                self.area.rect().size
            }
        }
        /// Moves the view: never refused.
        impl<'a, E, P, const N: usize, A, Gen, Storage> SetPosition<P, N> for $view<'a, E, P, N, A, Gen, Storage>
        where
            P: SpatialScalar,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<E, Gen>,
        {
            fn set_pos(&mut self, pos: Vector<P, N>) -> bool {
                self.set_rect(Rectangle::new(pos, self.size()))
            }
        }
        /// Resizes the view from its start: never refused.
        impl<'a, E, P, const N: usize, A, Gen, Storage> SetSize<P, N> for $view<'a, E, P, N, A, Gen, Storage>
        where
            P: SpatialScalar,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<E, Gen>,
        {
            fn set_size(&mut self, size: Vector<P, N>) -> bool {
                self.set_rect(Rectangle::new(self.pos(), size))
            }
        }
        /// Never refused: the space has no bounds. The view then looks at this rectangle, also after an empty crop.
        impl<'a, E, P, const N: usize, A, Gen, Storage> SetRectangle<P, N> for $view<'a, E, P, N, A, Gen, Storage>
        where
            P: SpatialScalar,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<E, Gen>,
        {
            fn set_rect(&mut self, rect: Rectangle<P, N>) -> bool {
                self.area = ViewArea::Rect(rect);
                true
            }
            unsafe fn set_rect_unchecked(&mut self, rect: Rectangle<P, N>) {
                self.area = ViewArea::Rect(rect);
            }
            /// A crop outside of the view (not even touching it) leaves no entity.
            unsafe fn set_rect_cropped(&mut self, _current: Rectangle<P, N>, subrect: Rectangle<P, N>) {
                self.area.crop(subrect);
            }
        }
    };
}
impl_view!(SpatialEntitiesView);
impl_view!(SpatialEntitiesViewMut);
impl_view!(SpatialEntitiesViewMove);

/// The entities of a [`SpatialEntitiesView`]. Cropped candidates are ordered by slot.
pub struct SpatialEntitiesIter<'a, E, P, const N: usize, Gen = Generation, Storage = GenVecOf<E, Gen>>
where
    E: 'a,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    entities: &'a Storage,
    slots: Slots<'a, E, P, N, Gen, Storage>,
}
enum Slots<'a, E, P, const N: usize, Gen, Storage>
where
    E: 'a,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen> + 'a,
{
    All(Storage::Iter<'a>),
    /// The candidates of the index, to check against the rectangle.
    Rect(std::vec::IntoIter<usize>, Rectangle<P, N>),
    Nothing,
}

impl<'a, E, P, const N: usize, Gen, Storage> Iterator for SpatialEntitiesIter<'a, E, P, N, Gen, Storage>
where
    E: ISpatialEntity<P, N>,
    E::Value: 'a,
    P: SpatialScalar,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    type Item = SpatialEntryRef<'a, GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N>;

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
        Some(SpatialEntryRef::new(id, entity.value(), entity.rect()))
    }
}

/// The entities of a mutable or moving view. Cropped candidates are ordered by slot.
enum SlotsMut<'a, E, P, const N: usize, Gen, Storage>
where
    E: 'a,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen> + 'a,
{
    All(Storage::IterMut<'a>),
    /// The candidates of the index (sorted, without duplicate), to check against the rectangle.
    Rect(Storage::DisjointMut<'a>, std::vec::IntoIter<usize>, Rectangle<P, N>),
    Nothing,
}

impl<'a, E, P, const N: usize, Gen, Storage> SlotsMut<'a, E, P, N, Gen, Storage>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen> + 'a,
{
    /// `candidates`: the candidates of the index for a [`ViewArea::Rect`].
    fn new(entities: &'a mut Storage, area: ViewArea<P, N>, candidates: Vec<usize>) -> Self {
        match area {
            ViewArea::All => Self::All(entities.iter_mut()),
            ViewArea::Rect(rect) => Self::Rect(entities.disjoint_mut(), candidates.into_iter(), rect),
            ViewArea::Nothing(_) => Self::Nothing,
        }
    }

    fn next(&mut self) -> Option<(GenIDOf<E, Gen>, &'a mut E)> {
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

/// The entities of a [`SpatialEntitiesViewMut`]. Cropped candidates are ordered by slot.
pub struct SpatialEntitiesIterMut<'a, E, P, const N: usize, Gen = Generation, Storage = GenVecOf<E, Gen>>
where
    E: 'a,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen> + 'a,
{
    slots: SlotsMut<'a, E, P, N, Gen, Storage>,
}

impl<'a, E, P, const N: usize, Gen, Storage> Iterator for SpatialEntitiesIterMut<'a, E, P, N, Gen, Storage>
where
    E: ISpatialEntity<P, N>,
    E::Value: 'a,
    P: SpatialScalar,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen> + 'a,
{
    type Item = SpatialEntryMut<'a, GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N>;

    fn next(&mut self) -> Option<Self::Item> {
        let (id, entity) = self.slots.next()?;
        let rect = entity.rect();
        Some(SpatialEntryMut::new(id, entity.value_mut(), rect))
    }
}

/// The entities of a [`SpatialEntitiesViewMove`]. Cropped candidates are ordered by slot.
///
/// An entry whose rectangle changed is moved in the index when dropped.
pub struct SpatialEntitiesIterMove<'a, E, P, const N: usize, A = SpatialAccelerationDefault, Gen = Generation, Storage = GenVecOf<E, Gen>>
where
    E: 'a,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    slots: SlotsMut<'a, E, P, N, Gen, Storage>,
    /// Only the index is accessed through it: the entities are borrowed by `slots`.
    spatial: *mut SpatialEntitiesOf<E, P, N, A, Gen, Storage>,
    phantom: PhantomData<&'a mut SpatialEntitiesOf<E, P, N, A, Gen, Storage>>,
}

/// The entry of a moving view or iterator for this entity.
///
/// # Safety
///
/// `spatial` is valid for `'a`, its entities are only borrowed by the caller (`entity` is one of them), and nothing
/// else borrows its `index` field.
pub(super) unsafe fn entry_move<'a, E, P, const N: usize, A, Gen, Storage>(
    spatial: *mut SpatialEntitiesOf<E, P, N, A, Gen, Storage>,
    id: GenIDOf<E, Gen>,
    entity: &'a mut E,
) -> SpatialEntryMove<'a, SpatialEntitiesOf<E, P, N, A, Gen, Storage>, GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    let old = entity.indexed_rect();
    let margin = entity.margin();
    let (rect, value, indexed) = entity.parts_mut();
    // Safety: `spatial` is valid for `'a`, and the hook only accesses its `index` field, and the rectangle in the index
    // kept by the entity: borrowed for `'a` too, apart from `rect` and `value`.
    unsafe { SpatialEntryMove::new(id, value, rect, (old, margin, indexed.map(NonNull::from)), spatial) }
}

impl<'a, E, P, const N: usize, A, Gen, Storage> Iterator for SpatialEntitiesIterMove<'a, E, P, N, A, Gen, Storage>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    type Item = SpatialEntryMove<'a, SpatialEntitiesOf<E, P, N, A, Gen, Storage>, GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N>;

    fn next(&mut self) -> Option<Self::Item> {
        let (id, entity) = self.slots.next()?;
        // Safety: the entities are only borrowed by `slots`, the entries only access the index (and their entity).
        Some(unsafe { entry_move(self.spatial, id, entity) })
    }
}

/// Moves the entity in the index, like [`SpatialEntitiesOf::set_rect`].
unsafe impl<E, P, const N: usize, A, Gen, Storage> ISpatialMoveHook<GenIDOf<E, Gen>, Hitbox<P, N>> for SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    /// The rectangle of the entity in the index, its margin, and where the entity keeps its rectangle in the index (with
    /// a margin, see [`ISpatialEntity::parts_mut`]).
    type Extra = (Rectangle<P, N>, P, Option<NonNull<Rectangle<P, N>>>);

    unsafe fn hitbox_moved(this: *mut Self, id: &GenIDOf<E, Gen>, rect: &Rectangle<P, N>, (old, margin, indexed): &Self::Extra) {
        // Safety: the entries only borrow the entities, never the index. `indexed` is borrowed by the entry for its
        // lifetime, apart from its rectangle and its value, and only accessed here.
        let index = unsafe { &mut *(&raw mut (*this).index) };
        let indexed = indexed.map(|indexed| unsafe { &mut *indexed.as_ptr() });
        reindex(index, id.index(), *old, *rect, indexed, *margin, false);
    }
}

/// The entities overlapping the view (touching it included). A full view follows storage order.
impl<'a, E, P, const N: usize, A, Gen, Storage> IntoIterator for SpatialEntitiesView<'a, E, P, N, A, Gen, Storage>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    type Item = SpatialEntryRef<'a, GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N>;
    type IntoIter = SpatialEntitiesIter<'a, E, P, N, Gen, Storage>;

    fn into_iter(self) -> Self::IntoIter {
        let entities = &self.spatial.entities;
        let slots = match self.area.query() {
            ViewArea::All => Slots::All(entities.iter()),
            ViewArea::Rect(rect) => Slots::Rect(self.spatial.candidates(rect).into_iter(), rect),
            ViewArea::Nothing(_) => Slots::Nothing,
        };
        SpatialEntitiesIter { entities, slots }
    }
}

/// The candidates of the index for the area, sorted and without duplicate (empty if it isn't a rectangle).
fn area_candidates<E, P, const N: usize, A, Gen, Storage>(spatial: &SpatialEntitiesOf<E, P, N, A, Gen, Storage>, area: ViewArea<P, N>) -> Vec<usize>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    match area {
        ViewArea::Rect(rect) => spatial.candidates(rect),
        _ => Vec::new(),
    }
}

/// The entities overlapping the view (touching it included). A full view follows storage order.
impl<'a, E, P, const N: usize, A, Gen, Storage> IntoIterator for SpatialEntitiesViewMut<'a, E, P, N, A, Gen, Storage>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    type Item = SpatialEntryMut<'a, GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N>;
    type IntoIter = SpatialEntitiesIterMut<'a, E, P, N, Gen, Storage>;

    fn into_iter(self) -> Self::IntoIter {
        let area = self.area.query();
        let candidates = area_candidates(self.spatial, area);
        SpatialEntitiesIterMut {
            slots: SlotsMut::new(&mut self.spatial.entities, area, candidates),
        }
    }
}
/// The entities overlapping the view (touching it included). A full view follows storage order.
/// An entry whose rectangle changed is moved in the index when dropped.
impl<'a, E, P, const N: usize, A, Gen, Storage> IntoIterator for SpatialEntitiesViewMove<'a, E, P, N, A, Gen, Storage>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    type Item = SpatialEntryMove<'a, SpatialEntitiesOf<E, P, N, A, Gen, Storage>, GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N>;
    type IntoIter = SpatialEntitiesIterMove<'a, E, P, N, A, Gen, Storage>;

    fn into_iter(self) -> Self::IntoIter {
        let area = self.area.query();
        let candidates = area_candidates(self.spatial, area);
        let spatial: *mut SpatialEntitiesOf<E, P, N, A, Gen, Storage> = self.spatial;
        // Safety: everything goes through `spatial` from now on: the entities for the slots, the index for the entries.
        // The slots only borrow the entities field, the entries only access the `index` field (and their entity).
        let entities = unsafe { &mut *(&raw mut (*spatial).entities) };
        SpatialEntitiesIterMove {
            slots: SlotsMut::new(entities, area, candidates),
            spatial,
            phantom: PhantomData,
        }
    }
}

impl<'a, E, P, const N: usize, A, Gen, Storage> SpatialEntitiesView<'a, E, P, N, A, Gen, Storage>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    /// The entities of the view, the nearest to `point` first: by the distance from `point` to their rectangle (`0`
    /// inside it), then by slot.
    ///
    /// Lazy: only the entities given are looked for, so taking the first few ones is quick.
    /// The distance is squared, in `P` (it can overflow for integers far apart).
    pub fn into_nearest(self, point: Vector<P, N>) -> SpatialEntitiesNearest<'a, E, P, N, A, Gen, Storage> {
        SpatialEntitiesNearest::new(self.spatial, self.area.query(), point)
    }
}
impl<'a, E, P, const N: usize, A, Gen, Storage> SpatialEntitiesViewMut<'a, E, P, N, A, Gen, Storage>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    /// The entities of the view, the nearest to `point` first (see [`SpatialEntitiesView::into_nearest`]): their value can change.
    pub fn into_nearest(self, point: Vector<P, N>) -> SpatialEntitiesNearestMut<'a, E, P, N, A, Gen, Storage> {
        SpatialEntitiesNearestMut::new(self.spatial, self.area.query(), point)
    }
}
impl<'a, E, P, const N: usize, A, Gen, Storage> SpatialEntitiesViewMove<'a, E, P, N, A, Gen, Storage>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    /// The entities of the view, the nearest to `point` first (see [`SpatialEntitiesView::into_nearest`]): their value
    /// and their rectangle can change. An entry whose rectangle changed is moved in the index when dropped.
    ///
    /// The order is the one of the positions before any move: an entity is given once, and the ones not given yet
    /// didn't move.
    pub fn into_nearest(self, point: Vector<P, N>) -> SpatialEntitiesNearestMove<'a, E, P, N, A, Gen, Storage> {
        SpatialEntitiesNearestMove::new(self.spatial, self.area.query(), point)
    }
}

impl<'a, E, P, const N: usize, A, Gen, Storage> ISpatialViewMove<'a, SpatialEntitiesOf<E, P, N, A, Gen, Storage>, GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N>
    for SpatialEntitiesViewMove<'a, E, P, N, A, Gen, Storage>
where
    E: ISpatialEntity<P, N> + 'a,
    P: SpatialScalar,
    A: SpatialAcceleration + 'a,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    fn hitbox_map<F, R>(&mut self, id: GenIDOf<E, Gen>, f: F) -> Option<R>
    where
        F: FnOnce(&mut Rectangle<P, N>) -> R,
    {
        let mut result = None;
        self.spatial.update_with(id, false, |entity| result = Some(f(entity.rect_and_value_mut().0)));
        result
    }
}

impl<E, P, const N: usize, A, Gen, Storage> ISpatialGetView<GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N> for SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    type View<'a>
        = SpatialEntitiesView<'a, E, P, N, A, Gen, Storage>
    where
        Self: 'a,
        E::Value: 'a;
    fn view<'a>(&'a self) -> Self::View<'a> {
        SpatialEntitiesView { spatial: self, area: ViewArea::All }
    }
}
impl<E, P, const N: usize, A, Gen, Storage> ISpatialGetViewMut<GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N> for SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    type ViewMut<'a>
        = SpatialEntitiesViewMut<'a, E, P, N, A, Gen, Storage>
    where
        Self: 'a,
        E::Value: 'a;
    fn view_mut<'a>(&'a mut self) -> Self::ViewMut<'a> {
        SpatialEntitiesViewMut { spatial: self, area: ViewArea::All }
    }
}
impl<E, P, const N: usize, A, Gen, Storage> ISpatialGetViewMove<GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N> for SpatialEntitiesOf<E, P, N, A, Gen, Storage>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    type Hook = Self;
    type ViewMove<'a>
        = SpatialEntitiesViewMove<'a, E, P, N, A, Gen, Storage>
    where
        Self: 'a,
        E::Value: 'a;
    fn view_move<'a>(&'a mut self) -> Self::ViewMove<'a> {
        SpatialEntitiesViewMove { spatial: self, area: ViewArea::All }
    }
}

impl<'s, E, P, const N: usize, A, Gen, Storage> ISpatialGetView<GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N> for SpatialEntitiesView<'s, E, P, N, A, Gen, Storage>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    type View<'a>
        = SpatialEntitiesView<'a, E, P, N, A, Gen, Storage>
    where
        Self: 'a,
        E::Value: 'a;
    fn view<'a>(&'a self) -> Self::View<'a> {
        *self
    }
}

macro_rules! impl_get_view_of_mut {
    ($view:ident) => {
        impl<'s, E, P, const N: usize, A, Gen, Storage> ISpatialGetView<GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N> for $view<'s, E, P, N, A, Gen, Storage>
        where
            E: ISpatialEntity<P, N>,
            P: SpatialScalar,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<E, Gen>,
        {
            type View<'a>
                = SpatialEntitiesView<'a, E, P, N, A, Gen, Storage>
            where
                Self: 'a,
                E::Value: 'a;
            fn view<'a>(&'a self) -> Self::View<'a> {
                SpatialEntitiesView {
                    spatial: self.spatial,
                    area: self.area,
                }
            }
        }
        impl<'s, E, P, const N: usize, A, Gen, Storage> ISpatialGetViewMut<GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N> for $view<'s, E, P, N, A, Gen, Storage>
        where
            E: ISpatialEntity<P, N>,
            P: SpatialScalar,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
            Storage: GenStorage<E, Gen>,
        {
            type ViewMut<'a>
                = SpatialEntitiesViewMut<'a, E, P, N, A, Gen, Storage>
            where
                Self: 'a,
                E::Value: 'a;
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
impl<'s, E, P, const N: usize, A, Gen, Storage> ISpatialGetViewMove<GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N> for SpatialEntitiesViewMove<'s, E, P, N, A, Gen, Storage>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    type Hook = SpatialEntitiesOf<E, P, N, A, Gen, Storage>;
    type ViewMove<'a>
        = SpatialEntitiesViewMove<'a, E, P, N, A, Gen, Storage>
    where
        Self: 'a,
        E::Value: 'a;
    fn view_move<'a>(&'a mut self) -> Self::ViewMove<'a> {
        SpatialEntitiesViewMove {
            spatial: self.spatial,
            area: self.area,
        }
    }
}

//! The spatial interface ([`ispatial`]) of the spatials: a view, a mutable view, and a moving view.
use super::*;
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
pub struct SpatialEntitiesView<'a, E, P, const N: usize, A = SpatialAccelerationDefault, Gen = Generation>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    spatial: &'a SpatialEntitiesOf<E, P, N, A, Gen>,
    area: ViewArea<P, N>,
}
/// A mutable view of the entities overlapping a rectangle (touching it included): their value can change.
///
/// Every entity before a crop: its rectangle is then the whole space. No entity after a crop outside of it.
pub struct SpatialEntitiesViewMut<'a, E, P, const N: usize, A = SpatialAccelerationDefault, Gen = Generation>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    spatial: &'a mut SpatialEntitiesOf<E, P, N, A, Gen>,
    area: ViewArea<P, N>,
}
/// A moving view of the entities overlapping a rectangle (touching it included): their value and their rectangle can change.
///
/// Every entity before a crop: its rectangle is then the whole space. No entity after a crop outside of it.
pub struct SpatialEntitiesViewMove<'a, E, P, const N: usize, A = SpatialAccelerationDefault, Gen = Generation>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    spatial: &'a mut SpatialEntitiesOf<E, P, N, A, Gen>,
    area: ViewArea<P, N>,
}

impl<'a, E, P, const N: usize, A, Gen> Clone for SpatialEntitiesView<'a, E, P, N, A, Gen>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    fn clone(&self) -> Self {
        *self
    }
}
impl<'a, E, P, const N: usize, A, Gen> Copy for SpatialEntitiesView<'a, E, P, N, A, Gen>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
}

macro_rules! impl_view {
    ($view:ident) => {
        impl<'a, E, P, const N: usize, A, Gen> GetPosition<P, N> for $view<'a, E, P, N, A, Gen>
        where
            P: SpatialScalar,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
        {
            fn pos(&self) -> Vector<P, N> {
                self.area.rect().pos
            }
        }
        impl<'a, E, P, const N: usize, A, Gen> GetSize<P, N> for $view<'a, E, P, N, A, Gen>
        where
            P: SpatialScalar,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
        {
            fn size(&self) -> Vector<P, N> {
                self.area.rect().size
            }
        }
        /// Moves the view: never refused.
        impl<'a, E, P, const N: usize, A, Gen> SetPosition<P, N> for $view<'a, E, P, N, A, Gen>
        where
            P: SpatialScalar,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
        {
            fn set_pos(&mut self, pos: Vector<P, N>) -> bool {
                self.set_rect(Rectangle::new(pos, self.size()))
            }
        }
        /// Resizes the view from its start: never refused.
        impl<'a, E, P, const N: usize, A, Gen> SetSize<P, N> for $view<'a, E, P, N, A, Gen>
        where
            P: SpatialScalar,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
        {
            fn set_size(&mut self, size: Vector<P, N>) -> bool {
                self.set_rect(Rectangle::new(self.pos(), size))
            }
        }
        /// Never refused: the space has no bounds. The view then looks at this rectangle, also after an empty crop.
        impl<'a, E, P, const N: usize, A, Gen> SetRectangle<P, N> for $view<'a, E, P, N, A, Gen>
        where
            P: SpatialScalar,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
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

/// The entities of a [`SpatialEntitiesView`], by slot.
pub struct SpatialEntitiesIter<'a, E, P, const N: usize, Gen = Generation>
where
    E: 'a,
    Gen: GenerationalIndex,
{
    entities: &'a GenVecOf<E, Gen>,
    slots: Slots<'a, E, P, N, Gen>,
}
enum Slots<'a, E, P, const N: usize, Gen>
where
    E: 'a,
    Gen: GenerationalIndex,
{
    All(<&'a GenVecOf<E, Gen> as IntoIterator>::IntoIter),
    /// The candidates of the index, to check against the rectangle.
    Rect(std::vec::IntoIter<usize>, Rectangle<P, N>),
    Nothing,
}

impl<'a, E, P, const N: usize, Gen> Iterator for SpatialEntitiesIter<'a, E, P, N, Gen>
where
    E: ISpatialEntity<P, N>,
    E::Value: 'a,
    P: SpatialScalar,
    Gen: GenerationalIndex,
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

/// The entities of a mutable or moving view, by slot.
enum SlotsMut<'a, E, P, const N: usize, Gen>
where
    E: 'a,
    Gen: GenerationalIndex,
{
    All(<&'a mut GenVecOf<E, Gen> as IntoIterator>::IntoIter),
    /// The candidates of the index (sorted, without duplicate), to check against the rectangle.
    Rect(GenSeqDisjointMut<'a, E, Gen>, std::vec::IntoIter<usize>, Rectangle<P, N>),
    Nothing,
}

impl<'a, E, P, const N: usize, Gen> SlotsMut<'a, E, P, N, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    Gen: GenerationalIndex,
{
    /// `candidates`: the candidates of the index for a [`ViewArea::Rect`].
    fn new(entities: &'a mut GenVecOf<E, Gen>, area: ViewArea<P, N>, candidates: Vec<usize>) -> Self {
        match area {
            ViewArea::All => Self::All(entities.into_iter()),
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

/// The entities of a [`SpatialEntitiesViewMut`], by slot.
pub struct SpatialEntitiesIterMut<'a, E, P, const N: usize, Gen = Generation>
where
    E: 'a,
    Gen: GenerationalIndex,
{
    slots: SlotsMut<'a, E, P, N, Gen>,
}

impl<'a, E, P, const N: usize, Gen> Iterator for SpatialEntitiesIterMut<'a, E, P, N, Gen>
where
    E: ISpatialEntity<P, N>,
    E::Value: 'a,
    P: SpatialScalar,
    Gen: GenerationalIndex,
{
    type Item = SpatialEntryMut<'a, GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N>;

    fn next(&mut self) -> Option<Self::Item> {
        let (id, entity) = self.slots.next()?;
        let rect = entity.rect();
        Some(SpatialEntryMut::new(id, entity.value_mut(), rect))
    }
}

/// The entities of a [`SpatialEntitiesViewMove`], by slot.
///
/// An entry whose rectangle changed is moved in the index when dropped.
pub struct SpatialEntitiesIterMove<'a, E, P, const N: usize, A = SpatialAccelerationDefault, Gen = Generation>
where
    E: 'a,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    slots: SlotsMut<'a, E, P, N, Gen>,
    /// Only the index (and `indexed`) is accessed through it: the entities are borrowed by `slots`.
    spatial: *mut SpatialEntitiesOf<E, P, N, A, Gen>,
    phantom: PhantomData<&'a mut SpatialEntitiesOf<E, P, N, A, Gen>>,
}

/// The entry of a moving view or iterator for this entity.
///
/// # Safety
///
/// `spatial` is valid for `'a`, its entities are only borrowed by the caller (`entity` is one of them), and nothing
/// else borrows its `indexed` and `index` fields.
pub(super) unsafe fn entry_move<'a, E, P, const N: usize, A, Gen>(
    spatial: *mut SpatialEntitiesOf<E, P, N, A, Gen>,
    id: GenIDOf<E, Gen>,
    entity: &'a mut E,
) -> SpatialEntryMove<'a, SpatialEntitiesOf<E, P, N, A, Gen>, GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    let old = if E::HAS_MARGIN {
        // Safety: only `indexed` is read, no entry borrows it.
        unsafe { (&*(&raw const (*spatial).indexed))[id.index()] }
    } else {
        entity.rect()
    };
    let margin = entity.margin();
    let (rect, value) = entity.rect_and_value_mut();
    // Safety: `spatial` is valid for `'a`, and the hook only accesses `indexed` and `index`.
    unsafe { SpatialEntryMove::new(id, value, rect, (old, margin), spatial) }
}

impl<'a, E, P, const N: usize, A, Gen> Iterator for SpatialEntitiesIterMove<'a, E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    type Item = SpatialEntryMove<'a, SpatialEntitiesOf<E, P, N, A, Gen>, GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N>;

    fn next(&mut self) -> Option<Self::Item> {
        let (id, entity) = self.slots.next()?;
        // Safety: the entities are only borrowed by `slots`, the entries only access `indexed` and `index`.
        Some(unsafe { entry_move(self.spatial, id, entity) })
    }
}

/// Moves the entity in the index, like [`SpatialEntitiesOf::set_rect`].
unsafe impl<E, P, const N: usize, A, Gen> ISpatialMoveHook<GenIDOf<E, Gen>, Hitbox<P, N>> for SpatialEntitiesOf<E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    /// The rectangle of the entity in the index (grown by its margin), and its margin.
    type Extra = (Rectangle<P, N>, P);

    unsafe fn hitbox_moved(this: *mut Self, id: &GenIDOf<E, Gen>, rect: &Rectangle<P, N>, (old, margin): &Self::Extra) {
        // Safety: the entries only borrow the entities, never `indexed` nor the index.
        let (indexed, index) = unsafe { (&mut *(&raw mut (*this).indexed), &mut *(&raw mut (*this).index)) };
        reindex(E::HAS_MARGIN, indexed, index, id.index(), *old, *rect, *margin, false);
    }
}

/// The entities overlapping the view (touching it included), by slot.
impl<'a, E, P, const N: usize, A, Gen> IntoIterator for SpatialEntitiesView<'a, E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    type Item = SpatialEntryRef<'a, GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N>;
    type IntoIter = SpatialEntitiesIter<'a, E, P, N, Gen>;

    fn into_iter(self) -> Self::IntoIter {
        let entities = &self.spatial.entities;
        let slots = match self.area.query() {
            ViewArea::All => Slots::All(entities.into_iter()),
            ViewArea::Rect(rect) => Slots::Rect(self.spatial.candidates(rect).into_iter(), rect),
            ViewArea::Nothing(_) => Slots::Nothing,
        };
        SpatialEntitiesIter { entities, slots }
    }
}

/// The candidates of the index for the area, sorted and without duplicate (empty if it isn't a rectangle).
fn area_candidates<E, P, const N: usize, A, Gen>(spatial: &SpatialEntitiesOf<E, P, N, A, Gen>, area: ViewArea<P, N>) -> Vec<usize>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    match area {
        ViewArea::Rect(rect) => spatial.candidates(rect),
        _ => Vec::new(),
    }
}

/// The entities overlapping the view (touching it included), by slot.
impl<'a, E, P, const N: usize, A, Gen> IntoIterator for SpatialEntitiesViewMut<'a, E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    type Item = SpatialEntryMut<'a, GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N>;
    type IntoIter = SpatialEntitiesIterMut<'a, E, P, N, Gen>;

    fn into_iter(self) -> Self::IntoIter {
        let area = self.area.query();
        let candidates = area_candidates(self.spatial, area);
        SpatialEntitiesIterMut {
            slots: SlotsMut::new(&mut self.spatial.entities, area, candidates),
        }
    }
}
/// The entities overlapping the view (touching it included), by slot.
/// An entry whose rectangle changed is moved in the index when dropped.
impl<'a, E, P, const N: usize, A, Gen> IntoIterator for SpatialEntitiesViewMove<'a, E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    type Item = SpatialEntryMove<'a, SpatialEntitiesOf<E, P, N, A, Gen>, GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N>;
    type IntoIter = SpatialEntitiesIterMove<'a, E, P, N, A, Gen>;

    fn into_iter(self) -> Self::IntoIter {
        let area = self.area.query();
        let candidates = area_candidates(self.spatial, area);
        let spatial: *mut SpatialEntitiesOf<E, P, N, A, Gen> = self.spatial;
        // Safety: everything goes through `spatial` from now on: the entities for the slots, the index for the entries.
        // The slots only borrow the entities field, the entries only access the `indexed` and `index` fields.
        let entities = unsafe { &mut *(&raw mut (*spatial).entities) };
        SpatialEntitiesIterMove {
            slots: SlotsMut::new(entities, area, candidates),
            spatial,
            phantom: PhantomData,
        }
    }
}

impl<'a, E, P, const N: usize, A, Gen> SpatialEntitiesView<'a, E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    /// The entities of the view, the nearest to `point` first: by the distance from `point` to their rectangle (`0`
    /// inside it), then by slot.
    ///
    /// Lazy: only the entities given are looked for, so taking the first few ones is quick.
    /// The distance is squared, in `P` (it can overflow for integers far apart).
    pub fn into_nearest(self, point: Vector<P, N>) -> SpatialEntitiesNearest<'a, E, P, N, A, Gen> {
        SpatialEntitiesNearest::new(self.spatial, self.area.query(), point)
    }
}
impl<'a, E, P, const N: usize, A, Gen> SpatialEntitiesViewMut<'a, E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    /// The entities of the view, the nearest to `point` first (see [`SpatialEntitiesView::into_nearest`]): their value can change.
    pub fn into_nearest(self, point: Vector<P, N>) -> SpatialEntitiesNearestMut<'a, E, P, N, A, Gen> {
        SpatialEntitiesNearestMut::new(self.spatial, self.area.query(), point)
    }
}
impl<'a, E, P, const N: usize, A, Gen> SpatialEntitiesViewMove<'a, E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    /// The entities of the view, the nearest to `point` first (see [`SpatialEntitiesView::into_nearest`]): their value
    /// and their rectangle can change. An entry whose rectangle changed is moved in the index when dropped.
    ///
    /// The order is the one of the positions before any move: an entity is given once, and the ones not given yet
    /// didn't move.
    pub fn into_nearest(self, point: Vector<P, N>) -> SpatialEntitiesNearestMove<'a, E, P, N, A, Gen> {
        SpatialEntitiesNearestMove::new(self.spatial, self.area.query(), point)
    }
}

impl<'a, E, P, const N: usize, A, Gen> ISpatialViewMove<'a, SpatialEntitiesOf<E, P, N, A, Gen>, GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N>
    for SpatialEntitiesViewMove<'a, E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N> + 'a,
    P: SpatialScalar,
    A: SpatialAcceleration + 'a,
    Gen: GenerationalIndex,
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

impl<E, P, const N: usize, A, Gen> ISpatialGetView<GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N> for SpatialEntitiesOf<E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    type View<'a>
        = SpatialEntitiesView<'a, E, P, N, A, Gen>
    where
        Self: 'a,
        E::Value: 'a;
    fn view<'a>(&'a self) -> Self::View<'a> {
        SpatialEntitiesView { spatial: self, area: ViewArea::All }
    }
}
impl<E, P, const N: usize, A, Gen> ISpatialGetViewMut<GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N> for SpatialEntitiesOf<E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    type ViewMut<'a>
        = SpatialEntitiesViewMut<'a, E, P, N, A, Gen>
    where
        Self: 'a,
        E::Value: 'a;
    fn view_mut<'a>(&'a mut self) -> Self::ViewMut<'a> {
        SpatialEntitiesViewMut { spatial: self, area: ViewArea::All }
    }
}
impl<E, P, const N: usize, A, Gen> ISpatialGetViewMove<GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N> for SpatialEntitiesOf<E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    type Hook = Self;
    type ViewMove<'a>
        = SpatialEntitiesViewMove<'a, E, P, N, A, Gen>
    where
        Self: 'a,
        E::Value: 'a;
    fn view_move<'a>(&'a mut self) -> Self::ViewMove<'a> {
        SpatialEntitiesViewMove { spatial: self, area: ViewArea::All }
    }
}

impl<'s, E, P, const N: usize, A, Gen> ISpatialGetView<GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N> for SpatialEntitiesView<'s, E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    type View<'a>
        = SpatialEntitiesView<'a, E, P, N, A, Gen>
    where
        Self: 'a,
        E::Value: 'a;
    fn view<'a>(&'a self) -> Self::View<'a> {
        *self
    }
}

macro_rules! impl_get_view_of_mut {
    ($view:ident) => {
        impl<'s, E, P, const N: usize, A, Gen> ISpatialGetView<GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N> for $view<'s, E, P, N, A, Gen>
        where
            E: ISpatialEntity<P, N>,
            P: SpatialScalar,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
        {
            type View<'a>
                = SpatialEntitiesView<'a, E, P, N, A, Gen>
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
        impl<'s, E, P, const N: usize, A, Gen> ISpatialGetViewMut<GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N> for $view<'s, E, P, N, A, Gen>
        where
            E: ISpatialEntity<P, N>,
            P: SpatialScalar,
            A: SpatialAcceleration,
            Gen: GenerationalIndex,
        {
            type ViewMut<'a>
                = SpatialEntitiesViewMut<'a, E, P, N, A, Gen>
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
impl<'s, E, P, const N: usize, A, Gen> ISpatialGetViewMove<GenIDOf<E, Gen>, E::Value, Hitbox<P, N>, P, N> for SpatialEntitiesViewMove<'s, E, P, N, A, Gen>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
{
    type Hook = SpatialEntitiesOf<E, P, N, A, Gen>;
    type ViewMove<'a>
        = SpatialEntitiesViewMove<'a, E, P, N, A, Gen>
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

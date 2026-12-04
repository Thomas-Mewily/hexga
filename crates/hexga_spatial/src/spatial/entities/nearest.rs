//! The entities by distance to a point, the nearest first: by ref ([`SpatialEntitiesNearest`]), by mut
//! ([`SpatialEntitiesNearestMut`]), by move ([`SpatialEntitiesNearestMove`]) and by value ([`SpatialEntitiesIntoNearest`]).
//!
//! The search queries a square around the point, doubling its size until it finds entities closer than its half size
//! (nothing outside the square can be closer): lazy, and it works with every acceleration.
use super::ispatial::{entry_move, ViewArea};
use super::*;
use crate::ispatial::{SpatialEntryMove, SpatialEntryMut, SpatialEntryRef};
use std::collections::{BinaryHeap, HashSet};

/// `value * value`, the largest value when it overflows.
fn saturating_square<P: SpatialScalar>(value: P) -> P {
    if value > P::ZERO && value > P::MAX / value { P::MAX } else { value * value }
}
/// `a + b` for two positive values, the largest value when it overflows.
fn saturating_add<P: SpatialScalar>(a: P, b: P) -> P {
    if a > P::MAX - b { P::MAX } else { a + b }
}
/// `a - b` when `a >= b`, the largest value when it overflows (a positive `a` and a negative `b`).
fn saturating_gap<P: SpatialScalar>(a: P, b: P) -> P {
    if b < P::ZERO && a > P::MAX + b { P::MAX } else { a - b }
}

/// The squared distance from the point to the rectangle: `0` inside it (its border included), the largest value when
/// it overflows.
fn distance_squared<P, const N: usize>(point: Vector<P, N>, rect: &Rectangle<P, N>) -> P
where
    P: SpatialScalar,
{
    let mut sum = P::ZERO;
    for axis in 0..N {
        let (start, at) = (rect.pos[axis], point[axis]);
        let end = start + rect.size[axis];
        let gap = if at < start {
            saturating_gap(start, at)
        } else if at > end {
            saturating_gap(at, end)
        } else {
            P::ZERO
        };
        sum = saturating_add(sum, saturating_square(gap));
    }
    sum
}

/// An entity found, not given yet: the nearest one first in a [`BinaryHeap`], then the lowest slot.
struct Candidate<P> {
    distance: P,
    slot: usize,
}
impl<P: PartialOrd> Ord for Candidate<P> {
    fn cmp(&self, other: &Self) -> Ordering {
        // Reversed: a `BinaryHeap` gives the largest first.
        other.distance.partial_cmp(&self.distance).unwrap_or(Ordering::Equal).then_with(|| other.slot.cmp(&self.slot))
    }
}
impl<P: PartialOrd> PartialOrd for Candidate<P> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl<P: PartialOrd> PartialEq for Candidate<P> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl<P: PartialOrd> Eq for Candidate<P> {}

/// The search shared by the iterators: which slot comes next.
struct NearestSearch<P, const N: usize> {
    point: Vector<P, N>,
    /// Only the entities overlapping it, `None` for every entity.
    view: Option<Rectangle<P, N>>,
    /// The half size of the first square searched.
    first_radius: P,
    /// The half size of the last square searched, `None` before the first search.
    radius: Option<P>,
    /// Nothing is left to search: every candidate left can be given.
    done: bool,
    /// The slots already found (given or not).
    seen: HashSet<usize>,
    /// The number of entities: once they are all found, the search is done.
    len: usize,
    /// The number of slots (every slot is below it), to check every entity when the square gets too large.
    slots: usize,
    found: BinaryHeap<Candidate<P>>,
}

impl<P, const N: usize> NearestSearch<P, N>
where
    P: SpatialScalar,
{
    /// `first_size`: the largest side of an entity, to choose the size of the first square.
    fn new(point: Vector<P, N>, area: ViewArea<P, N>, len: usize, slots: usize, first_size: Option<P>) -> Self {
        let first_radius = first_size.filter(|size| *size > P::ZERO && size.is_finite()).unwrap_or(P::ONE);
        Self {
            point,
            view: match area {
                ViewArea::Rect(rect) => Some(rect),
                _ => None,
            },
            first_radius,
            radius: None,
            done: len == 0 || matches!(area, ViewArea::Nothing(_)),
            seen: HashSet::new(),
            len,
            slots,
            found: BinaryHeap::new(),
        }
    }

    /// The slot of the next entity: the nearest, then the lowest slot.
    ///
    /// - `query`: gives the slots of the index that can overlap a rectangle.
    /// - `rect_of`: the rectangle of the entity at a slot (never one already given).
    fn next(&mut self, query: impl Fn(Rectangle<P, N>, &mut dyn FnMut(usize)), rect_of: impl Fn(usize) -> Option<Rectangle<P, N>>) -> Option<usize> {
        loop {
            match self.found.peek() {
                // Inside the ball contained in the square searched: nothing outside the square can be closer.
                Some(nearest) if self.done || self.radius.is_some_and(|radius| nearest.distance <= saturating_square(radius)) => {
                    return self.found.pop().map(|candidate| candidate.slot);
                }
                None if self.done => return None,
                _ => self.search(&query, &rect_of),
            }
        }
    }

    /// Searches a square twice larger than the last one.
    fn search(&mut self, query: &impl Fn(Rectangle<P, N>, &mut dyn FnMut(usize)), rect_of: &impl Fn(usize) -> Option<Rectangle<P, N>>) {
        let radius = match self.radius {
            None => self.first_radius,
            Some(radius) if radius > P::MAX / (P::ONE + P::ONE) => P::MAX,
            Some(radius) => radius + radius,
        };
        self.radius = Some(radius);

        // The square around the point, clamped to the values of `P`.
        let mut start = Vector::splat(P::MIN);
        let mut end = Vector::splat(P::MAX);
        for axis in 0..N {
            let at = self.point[axis];
            if at >= P::MIN + radius {
                start[axis] = at - radius;
            }
            if at <= P::MAX - radius {
                end[axis] = at + radius;
            }
        }
        // Its size doesn't fit in `P` (more than half the range of a signed integer): every entity is checked once.
        let too_large = (0..N).any(|axis| start[axis] < P::ZERO && end[axis] > P::MAX + start[axis]);

        let Self { point, view, seen, found, .. } = self;
        let mut found_slot = |slot| {
            if !seen.insert(slot) {
                return;
            }
            let Some(rect) = rect_of(slot) else {
                return;
            };
            if view.is_some_and(|view| !overlaps(&rect, &view)) {
                return;
            }
            found.push(Candidate {
                distance: distance_squared(*point, &rect),
                slot,
            });
        };
        if too_large {
            (0..self.slots).for_each(found_slot);
            self.done = true;
            return;
        }
        let square = Rectangle::new(start, end - start);
        query(square, &mut found_slot);

        let everything = (0..N).all(|axis| start[axis] == P::MIN && end[axis] == P::MAX);
        self.done = self.seen.len() >= self.len || everything || self.view.is_some_and(|view| contains(&square, &view));
    }
}

/// The largest side of the first stored entity, to choose the size of the first square searched.
fn first_size<E, P, const N: usize, Gen>(entities: &impl GenStorage<E, Gen>) -> Option<P>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    Gen: GenerationalIndex,
{
    let (_, entity) = entities.iter().next()?;
    let size = entity.rect().size;
    (0..N).map(|axis| size[axis]).reduce(|a, b| if b > a { b } else { a })
}

/// The entities of a [`SpatialEntitiesView`], the nearest to a point first ([`SpatialEntitiesView::into_nearest`]).
pub struct SpatialEntitiesNearest<'a, E, P, const N: usize, A = SpatialAccelerationDefault, Gen = Generation, Storage = GenVecOf<E, Gen>>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    spatial: &'a SpatialEntitiesOf<E, P, N, A, Gen, Storage>,
    search: NearestSearch<P, N>,
}

impl<'a, E, P, const N: usize, A, Gen, Storage> SpatialEntitiesNearest<'a, E, P, N, A, Gen, Storage>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    pub(super) fn new(spatial: &'a SpatialEntitiesOf<E, P, N, A, Gen, Storage>, area: ViewArea<P, N>, point: Vector<P, N>) -> Self {
        let search = NearestSearch::new(point, area, spatial.entities.len(), spatial.entities.slot_count(), first_size(&spatial.entities));
        Self { spatial, search }
    }
}

impl<'a, E, P, const N: usize, A, Gen, Storage> Iterator for SpatialEntitiesNearest<'a, E, P, N, A, Gen, Storage>
where
    E: ISpatialEntity<P, N>,
    E::Value: 'a,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    type Item = SpatialEntryRef<'a, GenIDOf<E, Gen>, E::Value, Rectangle<P, N>, P, N>;

    fn next(&mut self) -> Option<Self::Item> {
        let spatial = self.spatial;
        let slot = self.search.next(
            |rect, candidate| spatial.index.query(rect, candidate),
            |slot| spatial.entities.get_from_index(slot).map(|entity| entity.rect()),
        )?;
        let entity = spatial.entities.get_from_index(slot)?;
        Some(SpatialEntryRef::new(spatial.entities.index_to_id(slot), entity.value(), entity.rect()))
    }
}

/// The entities of a [`SpatialEntitiesViewMut`], the nearest to a point first ([`SpatialEntitiesViewMut::into_nearest`]).
pub struct SpatialEntitiesNearestMut<'a, E: 'a, P, const N: usize, A = SpatialAccelerationDefault, Gen = Generation, Storage = GenVecOf<E, Gen>>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen> + 'a,
{
    entities: Storage::DisjointMut<'a>,
    index: &'a A::Index<P, N>,
    search: NearestSearch<P, N>,
}

impl<'a, E, P, const N: usize, A, Gen, Storage> SpatialEntitiesNearestMut<'a, E, P, N, A, Gen, Storage>
where
    E: ISpatialEntity<P, N> + 'a,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen> + 'a,
{
    pub(super) fn new(spatial: &'a mut SpatialEntitiesOf<E, P, N, A, Gen, Storage>, area: ViewArea<P, N>, point: Vector<P, N>) -> Self {
        let search = NearestSearch::new(point, area, spatial.entities.len(), spatial.entities.slot_count(), first_size(&spatial.entities));
        let SpatialEntitiesOf { entities, index, .. } = spatial;
        Self {
            entities: entities.disjoint_mut(),
            index,
            search,
        }
    }
}

impl<'a, E, P, const N: usize, A, Gen, Storage> Iterator for SpatialEntitiesNearestMut<'a, E, P, N, A, Gen, Storage>
where
    E: ISpatialEntity<P, N> + 'a,
    E::Value: 'a,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen> + 'a,
{
    type Item = SpatialEntryMut<'a, GenIDOf<E, Gen>, E::Value, Rectangle<P, N>, P, N>;

    fn next(&mut self) -> Option<Self::Item> {
        let (index, entities) = (self.index, &self.entities);
        let slot = self.search.next(
            |rect, candidate| index.query(rect, candidate),
            |slot| entities.get_from_index(slot).map(|entity| entity.rect()),
        )?;
        let (id, entity) = self.entities.get_mut_from_index(slot)?;
        let rect = entity.rect();
        Some(SpatialEntryMut::new(id, entity.value_mut(), rect))
    }
}

/// The entities of a [`SpatialEntitiesViewMove`], the nearest to a point first ([`SpatialEntitiesViewMove::into_nearest`]).
///
/// An entry whose rectangle changed is moved in the index when dropped.
pub struct SpatialEntitiesNearestMove<'a, E, P, const N: usize, A = SpatialAccelerationDefault, Gen = Generation, Storage = GenVecOf<E, Gen>>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    entities: Storage::DisjointMut<'a>,
    /// Only the index (and `indexed`) is accessed through it: the entities are borrowed by `entities`.
    spatial: *mut SpatialEntitiesOf<E, P, N, A, Gen, Storage>,
    search: NearestSearch<P, N>,
    phantom: PhantomData<&'a mut SpatialEntitiesOf<E, P, N, A, Gen, Storage>>,
}

impl<'a, E, P, const N: usize, A, Gen, Storage> SpatialEntitiesNearestMove<'a, E, P, N, A, Gen, Storage>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    pub(super) fn new(spatial: &'a mut SpatialEntitiesOf<E, P, N, A, Gen, Storage>, area: ViewArea<P, N>, point: Vector<P, N>) -> Self {
        let search = NearestSearch::new(point, area, spatial.entities.len(), spatial.entities.slot_count(), first_size(&spatial.entities));
        let spatial: *mut SpatialEntitiesOf<E, P, N, A, Gen, Storage> = spatial;
        // Safety: everything goes through `spatial` from now on: the entities for `entities`, the index for the
        // search and the entries. `entities` only borrows the entities field.
        let entities = unsafe { &mut *(&raw mut (*spatial).entities) }.disjoint_mut();
        Self {
            entities,
            spatial,
            search,
            phantom: PhantomData,
        }
    }
}

impl<'a, E, P, const N: usize, A, Gen, Storage> Iterator for SpatialEntitiesNearestMove<'a, E, P, N, A, Gen, Storage>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    type Item = SpatialEntryMove<'a, SpatialEntitiesOf<E, P, N, A, Gen, Storage>, GenIDOf<E, Gen>, E::Value, Rectangle<P, N>, P, N>;

    fn next(&mut self) -> Option<Self::Item> {
        // Safety: the entries only change the index when dropped, never while this reference lives
        // (they are `!Send`, and not dropped during `next`).
        let index = unsafe { &*(&raw const (*self.spatial).index) };
        let entities = &self.entities;
        let slot = self.search.next(
            |rect, candidate| index.query(rect, candidate),
            |slot| entities.get_from_index(slot).map(|entity| entity.rect()),
        )?;
        let (id, entity) = self.entities.get_mut_from_index(slot)?;
        // Safety: the entities are only borrowed by `entities`, the entries only access `indexed` and `index`.
        Some(unsafe { entry_move(self.spatial, id, entity) })
    }
}

/// The entities of a [`SpatialEntitiesOf`] moved out, the nearest to a point first ([`SpatialEntitiesOf::into_nearest`]).
pub struct SpatialEntitiesIntoNearest<E, P, const N: usize, A = SpatialAccelerationDefault, Gen = Generation, Storage = GenVecOf<E, Gen>>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    spatial: SpatialEntitiesOf<E, P, N, A, Gen, Storage>,
    search: NearestSearch<P, N>,
}

impl<E, P, const N: usize, A, Gen, Storage> SpatialEntitiesIntoNearest<E, P, N, A, Gen, Storage>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    pub(super) fn new(spatial: SpatialEntitiesOf<E, P, N, A, Gen, Storage>, point: Vector<P, N>) -> Self {
        let search = NearestSearch::new(point, ViewArea::All, spatial.entities.len(), spatial.entities.slot_count(), first_size(&spatial.entities));
        Self { spatial, search }
    }
}

impl<E, P, const N: usize, A, Gen, Storage> Iterator for SpatialEntitiesIntoNearest<E, P, N, A, Gen, Storage>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
    Gen: GenerationalIndex,
    Storage: GenStorage<E, Gen>,
{
    type Item = SpatialEntry<GenIDOf<E, Gen>, E::Value, Rectangle<P, N>, P, N>;

    fn next(&mut self) -> Option<Self::Item> {
        let SpatialEntitiesOf { entities, index, .. } = &mut self.spatial;
        let slot = self.search.next(
            |rect, candidate| index.query(rect, candidate),
            |slot| entities.get_from_index(slot).map(|entity| entity.rect()),
        )?;
        // The index still has it, but it is never given twice.
        let id = entities.index_to_id(slot);
        let entity = entities.remove(id)?;
        Some(entry_owned((id, entity)))
    }
}

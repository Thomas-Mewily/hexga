//! The entries of a spatial structure, the nearest to a target first: by ref ([`ISpatialIterNearest`]), by mut
//! ([`ISpatialIterNearestMut`]), by move ([`ISpatialIterNearestMove`]) and by value ([`ISpatialIntoIterNearest`]).
//!
//! Searched from a shape ([`SpatialNearestTarget`]: a point, a rectangle, a circle, an ellipse, a line, a ray, a
//! segment...), from an entry (by its key or the entry itself, which is skipped), or with a [`SpatialNearest`] (only
//! the entries at least some distance away...).
//!
//! The distance of an entry is the one from its hitbox to the target ([`Distance`]): `0` when they touch or overlap.
//! It works with floats and integers.
//!
//! [`SpatialNearestSearch`] finds them in any index.
use super::*;
use crate::utils::{contains, overlaps};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashSet};
use std::hash::Hash;

/// A shape the nearest entries of a spatial structure can be searched from ([`SpatialNearest::new`]): [`Vector`] (a
/// point), [`RectOf`], [`MinMax`], [`Line`], [`Ray`], [`Segment`], [`LineRange`], and a [`Tickness`] around each of
/// them ([`Circle`], [`Ellipse`], [`TickLineRange`]...).
///
/// The distance from an entry to it is the one of its hitbox ([`Distance`]).
pub trait SpatialNearestTarget<T, const N: usize>
where
    T: Number,
{
    /// The rectangle containing the shape: the entries are searched around it. `None` when the shape is infinite (a
    /// line, a ray): every entry is checked once.
    fn target_bounding_box(&self) -> Option<RectOf<T, N>>;
}

/// The rectangle between two corners, in any order.
fn corners_box<T: Number, const N: usize>(a: Vector<T, N>, b: Vector<T, N>) -> RectOf<T, N> {
    let min = a.map_with(b, Min::min);
    RectOf::new(min, a.map_with(b, Max::max) - min)
}

/// The rectangle grown by `margin` on each side.
fn grown<T: Number, const N: usize>(rect: RectOf<T, N>, margin: Vector<T, N>) -> RectOf<T, N> {
    RectOf::new(rect.pos - margin, rect.size + margin + margin)
}

impl<T, const N: usize> SpatialNearestTarget<T, N> for Vector<T, N>
where
    T: Number,
{
    fn target_bounding_box(&self) -> Option<RectOf<T, N>> {
        Some(RectOf::new(*self, Vector::ZERO))
    }
}
impl<T, const N: usize> SpatialNearestTarget<T, N> for RectOf<T, N>
where
    T: Number,
{
    fn target_bounding_box(&self) -> Option<RectOf<T, N>> {
        Some(corners_box(self.min_corner(), self.max_corner()))
    }
}
impl<T, const N: usize> SpatialNearestTarget<T, N> for MinMax<T, N>
where
    T: Number,
{
    fn target_bounding_box(&self) -> Option<RectOf<T, N>> {
        Some(corners_box(self.min_corner(), self.max_corner()))
    }
}

/// Infinite (`None`), unless it is a segment or a point.
fn line_bounding_box<L, T, const N: usize>(line: &L) -> Option<RectOf<T, N>>
where
    L: LineBounds<T, N>,
    T: Number,
{
    let (from, to) = (line.from_pos(), line.to_pos());
    let finite = from == to || (line.start_bound().is_included() && line.end_bound().is_included());
    finite.then(|| corners_box(from, to))
}
macro_rules! impl_line_target {
    ($($shape:ident),*) => {
        $(
            impl<T, const N: usize> SpatialNearestTarget<T, N> for $shape<T, N>
            where
                T: Number,
            {
                fn target_bounding_box(&self) -> Option<RectOf<T, N>> {
                    line_bounding_box(self)
                }
            }
        )*
    };
}
impl_line_target!(Line, Ray, Segment, LineRange);

/// A radius around the shape: a [`Circle`] around a point, a capsule around a segment...
impl<X, T, const N: usize> SpatialNearestTarget<T, N> for Tickness<X, T>
where
    X: SpatialNearestTarget<T, N>,
    T: Number,
{
    fn target_bounding_box(&self) -> Option<RectOf<T, N>> {
        Some(grown(self.value.target_bounding_box()?, Vector::splat(Max::max(self.radius, T::ZERO))))
    }
}
/// A radius going from `radius[0]` to `radius[1]` along a line ([`TickLineRange`]...).
impl<X, T, const N: usize> SpatialNearestTarget<T, N> for Tickness<X, [T; 2]>
where
    X: SpatialNearestTarget<T, N>,
    T: Number,
{
    fn target_bounding_box(&self) -> Option<RectOf<T, N>> {
        let [start, end] = self.radius;
        Some(grown(self.value.target_bounding_box()?, Vector::splat(Max::max(Max::max(start, end), T::ZERO))))
    }
}
/// A radius on each axis around the shape: an [`Ellipse`] around a point...
impl<X, T, const N: usize> SpatialNearestTarget<T, N> for Tickness<X, Vector<T, N>>
where
    X: SpatialNearestTarget<T, N>,
    T: Number,
{
    fn target_bounding_box(&self) -> Option<RectOf<T, N>> {
        Some(grown(self.value.target_bounding_box()?, self.radius.map(Abs::abs)))
    }
}
impl<S, P, T, const N: usize> SpatialNearestTarget<T, N> for ShapeWithDistance<S, P>
where
    S: SpatialNearestTarget<T, N>,
    T: Number,
{
    fn target_bounding_box(&self) -> Option<RectOf<T, N>> {
        self.value.target_bounding_box()
    }
}

/// A search of the nearest entries of a spatial structure ([`ISpatialIterNearest::iter_nearest_with`]...): the entries
/// nearest to the target first, at least `offset` away from it and at most `max_distance` away, without the skipped entry.
///
/// ```ignore
/// spatial.iter_nearest_with(SpatialNearest::new(vec2(0., 0.)).with_offset(2.).without(id))
/// ```
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SpatialNearest<K, Q, T, const N: usize> {
    target: Q,
    target_bounding_box: Option<RectOf<T, N>>,
    offset: T,
    max_distance: Option<T>,
    skip: Option<K>,
}

impl<K, Q, T, const N: usize> SpatialNearest<K, Q, T, N>
where
    T: Number,
{
    /// The entries nearest to the shape.
    pub fn new(target: Q) -> Self
    where
        Q: SpatialNearestTarget<T, N>,
    {
        let target_bounding_box = target.target_bounding_box();
        Self { target, target_bounding_box, offset: T::ZERO, max_distance: None, skip: None }
    }
    /// The entries nearest to a hitbox that is not inserted: no entry is skipped. Any hitbox works, not only the shapes of
    /// [`SpatialNearestTarget`].
    pub fn new_hitbox(hitbox: Q) -> Self
    where
        Q: SpatialHitbox<T, N>,
    {
        Self { target_bounding_box: Some(hitbox.bounding_box()), target: hitbox, offset: T::ZERO, max_distance: None, skip: None }
    }
    /// The other entries, the nearest to the hitbox of the entry `key`.
    pub fn from_hitbox(key: K, hitbox: Q) -> Self
    where
        Q: SpatialHitbox<T, N>,
    {
        Self { target_bounding_box: Some(hitbox.bounding_box()), target: hitbox, offset: T::ZERO, max_distance: None, skip: Some(key) }
    }
    /// The other entries, the nearest to the entry.
    pub fn from_entry<V>(entry: &SpatialEntryOf<'_, K, V, Q, T, N>) -> Self
    where
        K: SpatialKey,
        Q: SpatialHitbox<T, N> + Clone,
    {
        Self::from_hitbox(entry.key(), entry.hitbox().clone())
    }

    /// Only the entries at least `offset` away from the target.
    pub fn with_offset(self, offset: T) -> Self {
        Self { offset, ..self }
    }
    /// Only the entries at most `max_distance` away from the target: `T::ZERO` for the ones touching or overlapping it.
    /// The search stops as soon as the next entry is farther.
    pub fn with_max_distance(self, max_distance: T) -> Self {
        Self { max_distance: Some(max_distance), ..self }
    }
    /// Without the entry `key`.
    pub fn without(self, key: K) -> Self {
        Self { skip: Some(key), ..self }
    }
    /// The same search, with another kind of key (the skipped entry converted by `f`).
    pub fn map_key<K2>(self, f: impl FnOnce(K) -> K2) -> SpatialNearest<K2, Q, T, N> {
        SpatialNearest { target: self.target, target_bounding_box: self.target_bounding_box, offset: self.offset, max_distance: self.max_distance, skip: self.skip.map(f) }
    }

    /// The shape the distance is measured from.
    pub fn target(&self) -> &Q {
        &self.target
    }
    pub fn into_target(self) -> Q {
        self.target
    }
    /// The rectangle containing the target, `None` when it is infinite.
    pub fn target_bounding_box(&self) -> Option<RectOf<T, N>> {
        self.target_bounding_box
    }
    /// The entries closer to the target are skipped.
    pub fn offset(&self) -> T {
        self.offset
    }
    /// The entries farther from the target are skipped, `None` for no limit.
    pub fn max_distance(&self) -> Option<T> {
        self.max_distance
    }
    /// The entry skipped.
    pub fn skipped(&self) -> Option<K>
    where
        K: Copy,
    {
        self.skip
    }
}

/// An entry found by a [`SpatialNearestSearch`], not given yet: the nearest first in a [`BinaryHeap`], then the
/// smallest key.
struct Candidate<K, T> {
    distance: T,
    key: K,
}
impl<K: SpatialKey, T: PartialOrd> Ord for Candidate<K, T> {
    fn cmp(&self, other: &Self) -> Ordering {
        // Reversed: a `BinaryHeap` gives the largest first.
        other.distance.partial_cmp(&self.distance).unwrap_or(Ordering::Equal).then_with(|| other.key.key_cmp(&self.key))
    }
}
impl<K: SpatialKey, T: PartialOrd> PartialOrd for Candidate<K, T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl<K: SpatialKey, T: PartialOrd> PartialEq for Candidate<K, T> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl<K: SpatialKey, T: PartialOrd> Eq for Candidate<K, T> {}

/// Finds the entries of a [`SpatialNearest`], the nearest first, with any index ([`SpatialIndexQuery`]): for the
/// implementations of [`ISpatialIterNearest`]... Lazy, and for floats and integers (no overflow).
///
/// Queries the bounding box of the target grown by a radius, doubling the radius until it found entries closer than
/// it: the distance of an entry is at least the gap between its bounding box and the one of the target, so nothing
/// outside can be closer. An infinite target (a line...) checks every entry once.
pub struct SpatialNearestSearch<K, T, const N: usize> {
    /// The bounding box of the target, `None` when it is infinite.
    target: Option<RectOf<T, N>>,
    offset: T,
    /// Nothing farther is given, `None` for no limit.
    max_distance: Option<T>,
    skip: Option<K>,
    /// Only the entries overlapping it (a cropped view), `None` for every entry.
    view: Option<RectOf<T, N>>,
    /// The radius of the first search.
    first_radius: T,
    /// The radius of the last search, `None` before the first one.
    radius: Option<T>,
    /// Nothing is left to search: every candidate left can be given.
    done: bool,
    /// The entries already found (given or not).
    seen: HashSet<K>,
    /// The number of entries: once they are all found, the search is done.
    len: usize,
    found: BinaryHeap<Candidate<K, T>>,
}

/// An empty search: gives nothing until [`SpatialNearestSearch::reset`]. The nearest iterations
/// ([`ISpatialIterNearest::iter_nearest_in`]...) reset it, so it can be reused to keep its allocations.
impl<K, T, const N: usize> Default for SpatialNearestSearch<K, T, N>
where
    K: SpatialKey,
    T: Number,
{
    fn default() -> Self {
        Self {
            target: None,
            offset: T::ZERO,
            max_distance: None,
            skip: None,
            view: None,
            first_radius: T::ONE,
            radius: None,
            done: true,
            seen: HashSet::new(),
            len: 0,
            found: BinaryHeap::new(),
        }
    }
}

impl<K, T, const N: usize> SpatialNearestSearch<K, T, N>
where
    K: SpatialKey,
    T: Number,
{
    /// - `len`: the number of entries of the spatial structure.
    /// - `first_radius`: the radius of the first search around the target, about the size of an entry (`1` by default).
    pub fn new<Q>(search: &SpatialNearest<K, Q, T, N>, len: usize, first_radius: Option<T>) -> Self {
        let mut state = Self::default();
        state.reset(search, len, first_radius);
        state
    }

    /// Starts another search (see [`Self::new`]), keeping the allocations. The view is removed.
    pub fn reset<Q>(&mut self, search: &SpatialNearest<K, Q, T, N>, len: usize, first_radius: Option<T>) {
        let first_radius = first_radius.filter(|radius| *radius > T::ZERO && radius.is_finite()).unwrap_or(T::ONE);
        self.target = search.target_bounding_box;
        self.offset = search.offset;
        self.max_distance = search.max_distance;
        self.skip = search.skip;
        self.view = None;
        // Nothing farther than the max distance is given: no need to look farther around the target than it.
        let first_radius = match search.max_distance {
            Some(max) => Min::min(first_radius, Max::max(max, T::ZERO)),
            None => first_radius,
        };
        // Nothing closer than the offset is given.
        self.first_radius = Max::max(first_radius, search.offset);
        self.radius = None;
        self.done = len == 0;
        self.seen.clear();
        self.len = len;
        self.found.clear();
    }

    /// Only the entries overlapping the rectangle (touching it included): a cropped view.
    pub fn with_view(self, view: RectOf<T, N>) -> Self {
        Self { view: Some(view), ..self }
    }

    /// The key of the next entry: the nearest, then the smallest key. `None` once every entry was given.
    ///
    /// - `query`: the keys of the entries whose bounding box overlaps the rectangle (touching it included), or of every
    ///   entry for `None`. A key can come more than once.
    /// - `entry`: the distance from the entry to the target, and the bounding box of the entry (`None` to skip it).
    ///   Called once per entry.
    pub fn next<I>(
        &mut self,
        mut query: impl FnMut(Option<RectOf<T, N>>) -> I,
        mut entry: impl FnMut(K) -> Option<(T, RectOf<T, N>)>,
    ) -> Option<K>
    where
        I: IntoIterator<Item = K>,
    {
        loop {
            match self.found.peek() {
                // Inside the radius searched: nothing outside can be closer.
                Some(nearest) if self.done || self.radius.is_some_and(|radius| nearest.distance < radius) => {
                    let candidate = self.found.pop()?;
                    if self.max_distance.is_some_and(|max| candidate.distance > max) {
                        // The next ones are not closer: the search is over.
                        self.found.clear();
                        self.done = true;
                        return None;
                    }
                    return Some(candidate.key);
                }
                None if self.done => return None,
                _ => self.search(&mut query, &mut entry),
            }
        }
    }

    /// The bounding box of the target grown by the next radius (doubled), `None` when it covers every value of `T`.
    fn grow(&mut self, target: RectOf<T, N>) -> Option<RectOf<T, N>> {
        let radius = match self.radius {
            None => self.first_radius,
            Some(radius) if radius > T::MAX / (T::TWO) => T::MAX,
            Some(radius) => radius + radius,
        };
        self.radius = Some(radius);

        // Clamped to the values of `T`.
        let (min, max) = (target.min_corner(), target.max_corner());
        let start: Vector<T, N> = Vector::from_array(core::array::from_fn(|axis| if min[axis] < T::MIN + radius { T::MIN } else { min[axis] - radius }));
        let end: Vector<T, N> = Vector::from_array(core::array::from_fn(|axis| if max[axis] > T::MAX - radius { T::MAX } else { max[axis] + radius }));
        // Its size doesn't fit in `T` (more than half the range of a signed integer), or it covers every value.
        let too_large = (0..N).any(|axis| start[axis] < T::ZERO && end[axis] > T::MAX + start[axis]);
        let everything = (0..N).all(|axis| start[axis] == T::MIN && end[axis] == T::MAX);
        (!too_large && !everything).then(|| RectOf::new(start, end - start))
    }

    /// Searches a radius twice larger than the last one, or every entry.
    fn search<I>(&mut self, query: &mut impl FnMut(Option<RectOf<T, N>>) -> I, entry: &mut impl FnMut(K) -> Option<(T, RectOf<T, N>)>)
    where
        I: IntoIterator<Item = K>,
    {
        let area = match self.target {
            Some(target) => self.grow(target),
            None => None,
        };
        let Self { skip, offset, view, seen, found, .. } = self;
        for key in query(area) {
            if !seen.insert(key) || *skip == Some(key) {
                continue;
            }
            let Some((distance, bounding_box)) = entry(key) else {
                continue;
            };
            if view.is_some_and(|view| !overlaps(&bounding_box, &view)) || distance < *offset {
                continue;
            }
            found.push(Candidate { distance, key });
        }
        // An entry at most `max_distance` away has its bounding box in the area of that radius: all of them were found.
        let far_enough = self.max_distance.is_some_and(|max| self.radius.is_some_and(|radius| radius >= max));
        self.done = match area {
            Some(area) => far_enough || self.seen.len() >= self.len || self.view.is_some_and(|view| contains(&area, &view)),
            None => true,
        };
    }
}


impl<K, T, const N: usize> SpatialNearestSearch<K, T, N>
where
    K: SpatialKey,
    T: Number,
{
    /// A search in the source: in its view, with its number of entries and its first radius.
    pub fn from_source<Q, H, C>(search: &SpatialNearest<K, Q, T, N>, source: &C) -> Self
    where
        C: SpatialNearestSource<K, H, T, N>,
    {
        let mut state = Self::default();
        state.reset_from_source(search, source);
        state
    }

    /// [`Self::from_source`], keeping the allocations.
    pub fn reset_from_source<Q, H, C>(&mut self, search: &SpatialNearest<K, Q, T, N>, source: &C)
    where
        C: SpatialNearestSource<K, H, T, N>,
    {
        self.reset(search, source.nearest_len(), source.nearest_first_radius());
        self.view = source.nearest_view();
    }

    /// The key of the next entry of the source (see [`Self::next`]): the nearest to `target`, then the smallest key.
    pub fn next_from<Q, H, C>(&mut self, source: &C, target: &Q) -> Option<K>
    where
        C: SpatialNearestSource<K, H, T, N>,
        H: Distance<Q, Output = T>,
    {
        // Every entry of a view is the ones overlapping it.
        let view = self.view;
        self.next(|area| source.nearest_query(area.or(view)), |key| source.nearest_distance(key, target))
    }
}

/// Where a nearest search finds the entries ([`SpatialNearestIds`]): a view or a spatial structure, by ref, by mut or
/// by value. To implement [`ISpatialIterNearestId`], [`ISpatialIterNearestMut`]...
pub trait SpatialNearestSource<K, H, T, const N: usize>
where
    T: Number,
{
    /// The number of entries (or more): once as many were found, the search is done.
    fn nearest_len(&self) -> usize;
    /// The radius of the first search around the target, about the size of an entry (`None` for `1`).
    fn nearest_first_radius(&self) -> Option<T> {
        None
    }
    /// Only the entries overlapping it (touching it included): the rectangle of a cropped view. `None` for every entry.
    fn nearest_view(&self) -> Option<RectOf<T, N>>;
    /// The keys of the entries whose bounding box can overlap the rectangle (touching it included), or of every entry
    /// for `None`. A key can come more than once, or overlap nothing.
    fn nearest_query(&self, area: Option<RectOf<T, N>>) -> impl Iterator<Item = K>;
    /// The distance from the hitbox of the entry to the target, and its bounding box. `None` if there is no such entry.
    ///
    /// Only called for an entry not given yet.
    fn nearest_distance<Q>(&self, key: K, target: &Q) -> Option<(T, RectOf<T, N>)>
    where
        H: Distance<Q, Output = T>;
}

/// Gives the entries found by a nearest search ([`SpatialNearestIter`]): each key once at most.
pub trait SpatialNearestTake<K> {
    type Item;
    fn nearest_take(&mut self, key: K) -> Option<Self::Item>;
}

/// The keys of the entries of a source, the nearest to a target first: the core of every nearest search
/// ([`ISpatialIterNearestId`]). Lazy, with any index.
///
/// `W` is the buffer of the search: a [`SpatialNearestSearch`], owned or borrowed (`&mut`) to reuse its allocations.
pub struct SpatialNearestIds<K, H, T, const N: usize, Q, C, W = SpatialNearestSearch<K, T, N>> {
    search: W,
    target: Q,
    source: C,
    hitbox: PhantomData<fn() -> (K, H, T)>,
}

impl<K, H, T, const N: usize, Q, C> SpatialNearestIds<K, H, T, N, Q, C>
where
    K: SpatialKey,
    T: Number,
    C: SpatialNearestSource<K, H, T, N>,
{
    pub fn new(source: C, search: SpatialNearest<K, Q, T, N>) -> Self {
        Self::new_in(SpatialNearestSearch::default(), source, search)
    }
}
impl<K, H, T, const N: usize, Q, C, W> SpatialNearestIds<K, H, T, N, Q, C, W>
where
    K: SpatialKey,
    T: Number,
    C: SpatialNearestSource<K, H, T, N>,
    W: BorrowMut<SpatialNearestSearch<K, T, N>>,
{
    /// With the buffer of a search, reset for this one.
    pub fn new_in(mut buffer: W, source: C, search: SpatialNearest<K, Q, T, N>) -> Self {
        BorrowMut::borrow_mut(&mut buffer).reset_from_source(&search, &source);
        Self { search: buffer, target: search.into_target(), source, hitbox: PhantomData }
    }
}
impl<K, H, T, const N: usize, Q, C, W> SpatialNearestIds<K, H, T, N, Q, C, W> {
    pub fn source(&self) -> &C {
        &self.source
    }
    pub fn source_mut(&mut self) -> &mut C {
        &mut self.source
    }
    /// The shape the distance is measured from.
    pub fn target(&self) -> &Q {
        &self.target
    }
}
impl<K, H, T, const N: usize, Q, C, W> Iterator for SpatialNearestIds<K, H, T, N, Q, C, W>
where
    W: BorrowMut<SpatialNearestSearch<K, T, N>>,
    K: SpatialKey,
    T: Number,
    C: SpatialNearestSource<K, H, T, N>,
    H: Distance<Q, Output = T>,
{
    type Item = K;

    fn next(&mut self) -> Option<K> {
        BorrowMut::borrow_mut(&mut self.search).next_from(&self.source, &self.target)
    }
}

/// The entries of a source, the nearest to a target first: the keys of [`SpatialNearestIds`], taken from the source
/// ([`SpatialNearestTake`]). By mut ([`ISpatialIterNearestMut`]) or by value ([`ISpatialIntoIterNearest`]).
pub struct SpatialNearestIter<K, H, T, const N: usize, Q, C, W = SpatialNearestSearch<K, T, N>> {
    ids: SpatialNearestIds<K, H, T, N, Q, C, W>,
}

impl<K, H, T, const N: usize, Q, C> SpatialNearestIter<K, H, T, N, Q, C>
where
    K: SpatialKey,
    T: Number,
    C: SpatialNearestSource<K, H, T, N>,
{
    pub fn new(source: C, search: SpatialNearest<K, Q, T, N>) -> Self {
        Self::new_in(SpatialNearestSearch::default(), source, search)
    }
}
impl<K, H, T, const N: usize, Q, C, W> SpatialNearestIter<K, H, T, N, Q, C, W>
where
    K: SpatialKey,
    T: Number,
    C: SpatialNearestSource<K, H, T, N>,
    W: BorrowMut<SpatialNearestSearch<K, T, N>>,
{
    /// With the buffer of a search, reset for this one.
    pub fn new_in(buffer: W, source: C, search: SpatialNearest<K, Q, T, N>) -> Self {
        Self { ids: SpatialNearestIds::new_in(buffer, source, search) }
    }
}
impl<K, H, T, const N: usize, Q, C, W> Iterator for SpatialNearestIter<K, H, T, N, Q, C, W>
where
    W: BorrowMut<SpatialNearestSearch<K, T, N>>,
    K: SpatialKey,
    T: Number,
    C: SpatialNearestSource<K, H, T, N> + SpatialNearestTake<K>,
    H: Distance<Q, Output = T>,
{
    type Item = C::Item;

    fn next(&mut self) -> Option<C::Item> {
        loop {
            let key = self.ids.next()?;
            if let Some(entry) = self.ids.source_mut().nearest_take(key) {
                return Some(entry);
            }
        }
    }
}

/// The entries of a view or a spatial structure, the nearest to a target first: the keys of
/// [`ISpatialIterNearestId`], by [`ISpatialGetValue`] ([`ISpatialIterNearest`]).
pub struct SpatialNearestRefs<'b, S: ?Sized, I, K, V, H, T, const N: usize> {
    spatial: &'b S,
    ids: I,
    entry: PhantomData<fn() -> (K, &'b V, &'b H, T)>,
}
impl<'b, S: ?Sized, I, K, V, H, T, const N: usize> SpatialNearestRefs<'b, S, I, K, V, H, T, N> {
    pub fn new(spatial: &'b S, ids: I) -> Self {
        Self { spatial, ids, entry: PhantomData }
    }
}
impl<'b, S, I, K, V, H, T, const N: usize> Iterator for SpatialNearestRefs<'b, S, I, K, V, H, T, N>
where
    S: ISpatialGetValue<K, V, H, T, N> + ?Sized,
    I: Iterator<Item = K>,
    T: Number,
{
    type Item = SpatialEntryRef<'b, K, V, H, T, N>;

    fn next(&mut self) -> Option<Self::Item> {
        let spatial = self.spatial;
        self.ids.find_map(|key| spatial.get(key).map(S::to_entry))
    }
}

/// The hitbox of an entry, by its key: to search the entries nearest to it ([`ISpatialIterNearest::iter_nearest_key`]...).
pub trait ISpatialGetHitbox<K, H> {
    /// A copy of the hitbox of the entry `key`, `None` if there is no such entry.
    ///
    /// For a grid, the cell (a [`RectOf`] of size one at its position).
    fn get_hitbox(&self, key: K) -> Option<H>;
}

/// The keys of the entries of a read only view or spatial structure, the nearest to a target first: the core of the
/// nearest searches ([`ISpatialIterNearest`] is built on it).
///
/// Searched from a shape ([`SpatialNearestTarget`]: a point, a rectangle, a circle, an ellipse, a line, a ray, a
/// segment...), from an entry (by its key or the entry itself, which is skipped), or with a [`SpatialNearest`] (only
/// the entries at least some distance away...). The distance of an entry is the one from its hitbox to the target
/// ([`Distance`]): `0` when they touch or overlap. It works with floats and integers.
///
/// [`SpatialNearestIds`] finds them lazily in any source ([`SpatialNearestSource`]).
pub trait ISpatialIterNearestId<K, H, T, const N: usize>
where
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type IterNearestId<'b, Q, W>: Iterator<Item = K>
    where
        Self: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b,
        W: BorrowMut<SpatialNearestSearch<K, T, N>>;

    /// The same as [`Self::iter_nearest_id_with`], with the buffer of the search: owned, or borrowed (`&mut`) to reuse its
    /// allocations.
    fn iter_nearest_id_in<'b, Q, W>(&'b self, buffer: W, search: SpatialNearest<K, Q, T, N>) -> Self::IterNearestId<'b, Q, W>
    where
        H: 'b + Distance<Q, Output = T>,
        Q: 'b,
        W: BorrowMut<SpatialNearestSearch<K, T, N>>;
    /// The keys of the entries of the search, the nearest first.
    fn iter_nearest_id_with<'b, Q>(&'b self, search: SpatialNearest<K, Q, T, N>) -> Self::IterNearestId<'b, Q, SpatialNearestSearch<K, T, N>>
    where
        H: 'b + Distance<Q, Output = T>,
        Q: 'b,
    {
        self.iter_nearest_id_in(SpatialNearestSearch::default(), search)
    }
    /// The key of the nearest entry of the search.
    fn nearest_id_with<'b, Q>(&'b self, search: SpatialNearest<K, Q, T, N>) -> Option<K>
    where
        H: 'b + Distance<Q, Output = T>,
        Q: 'b,
    {
        self.iter_nearest_id_with(search).next()
    }

    /// The keys of the entries, the nearest to the shape first.
    fn iter_nearest_id<'b, Q>(&'b self, target: Q) -> Self::IterNearestId<'b, Q, SpatialNearestSearch<K, T, N>>
    where
        H: 'b + Distance<Q, Output = T>,
        Q: 'b + SpatialNearestTarget<T, N>,
    {
        self.iter_nearest_id_with(SpatialNearest::new(target))
    }
    /// The key of the entry nearest to the shape.
    fn nearest_id<'b, Q>(&'b self, target: Q) -> Option<K>
    where
        H: 'b + Distance<Q, Output = T>,
        Q: 'b + SpatialNearestTarget<T, N>,
    {
        self.nearest_id_with(SpatialNearest::new(target))
    }

    /// The keys of the entries at least `offset` away from the shape, the nearest first.
    fn iter_nearest_id_offset<'b, Q>(&'b self, target: Q, offset: T) -> Self::IterNearestId<'b, Q, SpatialNearestSearch<K, T, N>>
    where
        H: 'b + Distance<Q, Output = T>,
        Q: 'b + SpatialNearestTarget<T, N>,
    {
        self.iter_nearest_id_with(SpatialNearest::new(target).with_offset(offset))
    }
    /// The key of the nearest entry at least `offset` away from the shape.
    fn nearest_id_offset<'b, Q>(&'b self, target: Q, offset: T) -> Option<K>
    where
        H: 'b + Distance<Q, Output = T>,
        Q: 'b + SpatialNearestTarget<T, N>,
    {
        self.nearest_id_with(SpatialNearest::new(target).with_offset(offset))
    }

    /// The keys of the other entries, the nearest to the entry `key` first. `None` if there is no such entry.
    fn iter_nearest_id_key<'b>(&'b self, key: K) -> Option<Self::IterNearestId<'b, H, SpatialNearestSearch<K, T, N>>>
    where
        Self: ISpatialGetHitbox<K, H>,
        H: 'b,
    {
        let hitbox = self.get_hitbox(key)?;
        Some(self.iter_nearest_id_with(SpatialNearest::from_hitbox(key, hitbox)))
    }
    /// The key of the other entry nearest to the entry `key`.
    fn nearest_id_key<'b>(&'b self, key: K) -> Option<K>
    where
        Self: ISpatialGetHitbox<K, H>,
        H: 'b,
    {
        let hitbox = self.get_hitbox(key)?;
        self.nearest_id_with(SpatialNearest::from_hitbox(key, hitbox))
    }

    /// The keys of the entries, the nearest to a hitbox that is not inserted first.
    fn iter_nearest_id_hitbox<'b>(&'b self, hitbox: &H) -> Self::IterNearestId<'b, H, SpatialNearestSearch<K, T, N>>
    where
        H: 'b + Clone,
    {
        self.iter_nearest_id_with(SpatialNearest::new_hitbox(hitbox.clone()))
    }
    /// The key of the entry nearest to a hitbox that is not inserted.
    fn nearest_id_hitbox<'b>(&'b self, hitbox: &H) -> Option<K>
    where
        H: 'b + Clone,
    {
        self.nearest_id_with(SpatialNearest::new_hitbox(hitbox.clone()))
    }
    /// The keys of the entries inside a hitbox that is not inserted: the ones touching or overlapping it, the smallest key
    /// first.
    fn iter_id_in_hitbox<'b>(&'b self, hitbox: &H) -> Self::IterNearestId<'b, H, SpatialNearestSearch<K, T, N>>
    where
        H: 'b + Clone,
    {
        self.iter_nearest_id_with(SpatialNearest::new_hitbox(hitbox.clone()).with_max_distance(T::ZERO))
    }
    /// The keys of the entries at most `max_distance` away from the shape (a point and a radius for a disc), the nearest first.
    fn iter_id_within<'b, Q>(&'b self, target: Q, max_distance: T) -> Self::IterNearestId<'b, Q, SpatialNearestSearch<K, T, N>>
    where
        H: 'b + Distance<Q, Output = T>,
        Q: 'b + SpatialNearestTarget<T, N>,
    {
        self.iter_nearest_id_with(SpatialNearest::new(target).with_max_distance(max_distance))
    }
}

/// The entries of a read only view or spatial structure, the nearest to a target first: the keys of
/// [`ISpatialIterNearestId`]: for a view, by [`ISpatialGetValue`] ([`SpatialNearestRefs`]).
///
/// Searched from a shape ([`SpatialNearestTarget`]: a point, a rectangle, a circle, an ellipse, a line, a ray, a
/// segment...), from an entry (by its key or the entry itself, which is skipped), or with a [`SpatialNearest`] (only
/// the entries at least some distance away...). The distance of an entry is the one from its hitbox to the target
/// ([`Distance`]): `0` when they touch or overlap. It works with floats and integers.
///
/// By mut: [`ISpatialIterNearestMut`], by move: [`ISpatialIterNearestMove`], by value: [`ISpatialIntoIterNearest`].
pub trait ISpatialIterNearest<K, V, H, T, const N: usize>
where
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type IterNearest<'b, Q, W>: Iterator<Item = SpatialEntryRef<'b, K, V, H, T, N>>
    where
        Self: 'b,
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b,
        W: BorrowMut<SpatialNearestSearch<K, T, N>>;

    /// The same as [`Self::iter_nearest_with`], with the buffer of the search: owned, or borrowed (`&mut`) to reuse its
    /// allocations.
    fn iter_nearest_in<'b, Q, W>(&'b self, buffer: W, search: SpatialNearest<K, Q, T, N>) -> Self::IterNearest<'b, Q, W>
    where
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b,
        W: BorrowMut<SpatialNearestSearch<K, T, N>>;
    /// The entries of the search, the nearest first.
    fn iter_nearest_with<'b, Q>(&'b self, search: SpatialNearest<K, Q, T, N>) -> Self::IterNearest<'b, Q, SpatialNearestSearch<K, T, N>>
    where
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b,
    {
        self.iter_nearest_in(SpatialNearestSearch::default(), search)
    }
    /// The nearest entry of the search.
    fn nearest_with<'b, Q>(&'b self, search: SpatialNearest<K, Q, T, N>) -> Option<SpatialEntryRef<'b, K, V, H, T, N>>
    where
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b,
    {
        self.iter_nearest_with(search).next()
    }

    /// The entries, the nearest to the shape first.
    fn iter_nearest<'b, Q>(&'b self, target: Q) -> Self::IterNearest<'b, Q, SpatialNearestSearch<K, T, N>>
    where
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b + SpatialNearestTarget<T, N>,
    {
        self.iter_nearest_with(SpatialNearest::new(target))
    }
    /// The entry nearest to the shape.
    fn nearest<'b, Q>(&'b self, target: Q) -> Option<SpatialEntryRef<'b, K, V, H, T, N>>
    where
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b + SpatialNearestTarget<T, N>,
    {
        self.nearest_with(SpatialNearest::new(target))
    }

    /// The entries at least `offset` away from the shape, the nearest first.
    fn iter_nearest_offset<'b, Q>(&'b self, target: Q, offset: T) -> Self::IterNearest<'b, Q, SpatialNearestSearch<K, T, N>>
    where
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b + SpatialNearestTarget<T, N>,
    {
        self.iter_nearest_with(SpatialNearest::new(target).with_offset(offset))
    }
    /// The nearest entry at least `offset` away from the shape.
    fn nearest_offset<'b, Q>(&'b self, target: Q, offset: T) -> Option<SpatialEntryRef<'b, K, V, H, T, N>>
    where
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b + SpatialNearestTarget<T, N>,
    {
        self.nearest_with(SpatialNearest::new(target).with_offset(offset))
    }

    /// The other entries, the nearest to the entry `key` first. `None` if there is no such entry.
    fn iter_nearest_key<'b>(&'b self, key: K) -> Option<Self::IterNearest<'b, H, SpatialNearestSearch<K, T, N>>>
    where
        Self: ISpatialGetHitbox<K, H>,
        V: 'b,
        H: 'b,
    {
        let hitbox = self.get_hitbox(key)?;
        Some(self.iter_nearest_with(SpatialNearest::from_hitbox(key, hitbox)))
    }
    /// The other entry nearest to the entry `key`.
    fn nearest_key<'b>(&'b self, key: K) -> Option<SpatialEntryRef<'b, K, V, H, T, N>>
    where
        Self: ISpatialGetHitbox<K, H>,
        V: 'b,
        H: 'b,
    {
        let hitbox = self.get_hitbox(key)?;
        self.nearest_with(SpatialNearest::from_hitbox(key, hitbox))
    }

    /// The other entries, the nearest to the entry first.
    ///
    /// From its hitbox: for a grid cell, use [`Self::iter_nearest_key`] (the hitbox of a cell is its shape).
    fn iter_nearest_entry<'b, E>(&'b self, entry: &SpatialEntryOf<'_, K, E, H, T, N>) -> Self::IterNearest<'b, H, SpatialNearestSearch<K, T, N>>
    where
        V: 'b,
        H: 'b + Clone,
    {
        self.iter_nearest_with(SpatialNearest::from_entry(entry))
    }
    /// The other entry nearest to the entry.
    ///
    /// From its hitbox: for a grid cell, use [`Self::nearest_key`] (the hitbox of a cell is its shape).
    fn nearest_entry<'b, E>(&'b self, entry: &SpatialEntryOf<'_, K, E, H, T, N>) -> Option<SpatialEntryRef<'b, K, V, H, T, N>>
    where
        V: 'b,
        H: 'b + Clone,
    {
        self.nearest_with(SpatialNearest::from_entry(entry))
    }

    /// The entries, the nearest to a hitbox that is not inserted first.
    fn iter_nearest_hitbox<'b>(&'b self, hitbox: &H) -> Self::IterNearest<'b, H, SpatialNearestSearch<K, T, N>>
    where
        V: 'b,
        H: 'b + Clone,
    {
        self.iter_nearest_with(SpatialNearest::new_hitbox(hitbox.clone()))
    }
    /// The entry nearest to a hitbox that is not inserted.
    fn nearest_hitbox<'b>(&'b self, hitbox: &H) -> Option<SpatialEntryRef<'b, K, V, H, T, N>>
    where
        V: 'b,
        H: 'b + Clone,
    {
        self.nearest_with(SpatialNearest::new_hitbox(hitbox.clone()))
    }
    /// The entries inside a hitbox that is not inserted: the ones touching or overlapping it, the smallest key first.
    ///
    /// The exact shape of the hitbox, not its bounding box (a circle...).
    fn iter_in_hitbox<'b>(&'b self, hitbox: &H) -> Self::IterNearest<'b, H, SpatialNearestSearch<K, T, N>>
    where
        V: 'b,
        H: 'b + Clone,
    {
        self.iter_nearest_with(SpatialNearest::new_hitbox(hitbox.clone()).with_max_distance(T::ZERO))
    }
    /// The entries at most `max_distance` away from the shape (a point and a radius for a disc), the nearest first.
    fn iter_within<'b, Q>(&'b self, target: Q, max_distance: T) -> Self::IterNearest<'b, Q, SpatialNearestSearch<K, T, N>>
    where
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b + SpatialNearestTarget<T, N>,
    {
        self.iter_nearest_with(SpatialNearest::new(target).with_max_distance(max_distance))
    }
}

/// The entries of a mutable view or spatial structure, the nearest to a target first: their value can change, not
/// where they are (see [`ISpatialIterNearest`]).
///
/// Built on [`SpatialNearestIds`], like [`ISpatialIterNearestId`] ([`SpatialNearestIter`]).
pub trait ISpatialIterNearestMut<K, V, H, T, const N: usize>
where
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type IterNearestMut<'b, Q, W>: Iterator<Item = SpatialEntryMut<'b, K, V, H, T, N>>
    where
        Self: 'b,
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b,
        W: BorrowMut<SpatialNearestSearch<K, T, N>>;

    /// The same as [`Self::iter_nearest_mut_with`], with the buffer of the search: owned, or borrowed (`&mut`) to reuse its
    /// allocations.
    fn iter_nearest_mut_in<'b, Q, W>(&'b mut self, buffer: W, search: SpatialNearest<K, Q, T, N>) -> Self::IterNearestMut<'b, Q, W>
    where
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b,
        W: BorrowMut<SpatialNearestSearch<K, T, N>>;
    /// The entries of the search, the nearest first.
    fn iter_nearest_mut_with<'b, Q>(&'b mut self, search: SpatialNearest<K, Q, T, N>) -> Self::IterNearestMut<'b, Q, SpatialNearestSearch<K, T, N>>
    where
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b,
    {
        self.iter_nearest_mut_in(SpatialNearestSearch::default(), search)
    }
    /// The nearest entry of the search.
    fn nearest_mut_with<'b, Q>(&'b mut self, search: SpatialNearest<K, Q, T, N>) -> Option<SpatialEntryMut<'b, K, V, H, T, N>>
    where
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b,
    {
        self.iter_nearest_mut_with(search).next()
    }

    /// The entries, the nearest to the shape first.
    fn iter_nearest_mut<'b, Q>(&'b mut self, target: Q) -> Self::IterNearestMut<'b, Q, SpatialNearestSearch<K, T, N>>
    where
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b + SpatialNearestTarget<T, N>,
    {
        self.iter_nearest_mut_with(SpatialNearest::new(target))
    }
    /// The entry nearest to the shape.
    fn nearest_mut<'b, Q>(&'b mut self, target: Q) -> Option<SpatialEntryMut<'b, K, V, H, T, N>>
    where
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b + SpatialNearestTarget<T, N>,
    {
        self.nearest_mut_with(SpatialNearest::new(target))
    }

    /// The entries at least `offset` away from the shape, the nearest first.
    fn iter_nearest_mut_offset<'b, Q>(&'b mut self, target: Q, offset: T) -> Self::IterNearestMut<'b, Q, SpatialNearestSearch<K, T, N>>
    where
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b + SpatialNearestTarget<T, N>,
    {
        self.iter_nearest_mut_with(SpatialNearest::new(target).with_offset(offset))
    }
    /// The nearest entry at least `offset` away from the shape.
    fn nearest_mut_offset<'b, Q>(&'b mut self, target: Q, offset: T) -> Option<SpatialEntryMut<'b, K, V, H, T, N>>
    where
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b + SpatialNearestTarget<T, N>,
    {
        self.nearest_mut_with(SpatialNearest::new(target).with_offset(offset))
    }

    /// The other entries, the nearest to the entry `key` first. `None` if there is no such entry.
    fn iter_nearest_mut_key<'b>(&'b mut self, key: K) -> Option<Self::IterNearestMut<'b, H, SpatialNearestSearch<K, T, N>>>
    where
        Self: ISpatialGetHitbox<K, H>,
        V: 'b,
        H: 'b,
    {
        let hitbox = self.get_hitbox(key)?;
        Some(self.iter_nearest_mut_with(SpatialNearest::from_hitbox(key, hitbox)))
    }
    /// The other entry nearest to the entry `key`.
    fn nearest_mut_key<'b>(&'b mut self, key: K) -> Option<SpatialEntryMut<'b, K, V, H, T, N>>
    where
        Self: ISpatialGetHitbox<K, H>,
        V: 'b,
        H: 'b,
    {
        let hitbox = self.get_hitbox(key)?;
        self.nearest_mut_with(SpatialNearest::from_hitbox(key, hitbox))
    }

    /// The other entries, the nearest to the entry first.
    fn iter_nearest_mut_entry<'b, E>(&'b mut self, entry: &SpatialEntryOf<'_, K, E, H, T, N>) -> Self::IterNearestMut<'b, H, SpatialNearestSearch<K, T, N>>
    where
        V: 'b,
        H: 'b + Clone,
    {
        self.iter_nearest_mut_with(SpatialNearest::from_entry(entry))
    }
    /// The other entry nearest to the entry.
    fn nearest_mut_entry<'b, E>(&'b mut self, entry: &SpatialEntryOf<'_, K, E, H, T, N>) -> Option<SpatialEntryMut<'b, K, V, H, T, N>>
    where
        V: 'b,
        H: 'b + Clone,
    {
        self.nearest_mut_with(SpatialNearest::from_entry(entry))
    }

    /// The entries, the nearest to a hitbox that is not inserted first.
    fn iter_nearest_mut_hitbox<'b>(&'b mut self, hitbox: &H) -> Self::IterNearestMut<'b, H, SpatialNearestSearch<K, T, N>>
    where
        V: 'b,
        H: 'b + Clone,
    {
        self.iter_nearest_mut_with(SpatialNearest::new_hitbox(hitbox.clone()))
    }
    /// The entry nearest to a hitbox that is not inserted.
    fn nearest_mut_hitbox<'b>(&'b mut self, hitbox: &H) -> Option<SpatialEntryMut<'b, K, V, H, T, N>>
    where
        V: 'b,
        H: 'b + Clone,
    {
        self.nearest_mut_with(SpatialNearest::new_hitbox(hitbox.clone()))
    }
    /// The entries inside a hitbox that is not inserted: the ones touching or overlapping it, the smallest key first.
    fn iter_in_hitbox_mut<'b>(&'b mut self, hitbox: &H) -> Self::IterNearestMut<'b, H, SpatialNearestSearch<K, T, N>>
    where
        V: 'b,
        H: 'b + Clone,
    {
        self.iter_nearest_mut_with(SpatialNearest::new_hitbox(hitbox.clone()).with_max_distance(T::ZERO))
    }
    /// The entries at most `max_distance` away from the shape (a point and a radius for a disc), the nearest first.
    fn iter_within_mut<'b, Q>(&'b mut self, target: Q, max_distance: T) -> Self::IterNearestMut<'b, Q, SpatialNearestSearch<K, T, N>>
    where
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b + SpatialNearestTarget<T, N>,
    {
        self.iter_nearest_mut_with(SpatialNearest::new(target).with_max_distance(max_distance))
    }
}

/// The entries of a moving view or spatial structure, the nearest to a target first, given one at a time: their value
/// and their hitbox can change, an entry whose hitbox changed is moved in the index `S` when dropped (see
/// [`ISpatialIterNearest`]). Stops when `f` breaks.
///
/// The order is the one of the hitboxes before any move: an entry is given once, and the ones not given yet didn't
/// move.
pub trait ISpatialIterNearestMove<S, K, V, H, T, const N: usize>
where
    S: SpatialIndexMove<K, T, N>,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    /// The same as [`Self::for_each_nearest_move_with`], with the buffer of the search: owned, or borrowed (`&mut`) to
    /// reuse its allocations.
    fn for_each_nearest_move_in<Q, F, W>(&mut self, buffer: W, search: SpatialNearest<K, Q, T, N>, f: F)
    where
        H: Distance<Q, Output = T>,
        F: FnMut(SpatialEntryMove<'_, S, K, V, H, T, N>) -> ControlFlow<()>,
        W: BorrowMut<SpatialNearestSearch<K, T, N>>;
    /// The entries of the search, the nearest first.
    fn for_each_nearest_move_with<Q, F>(&mut self, search: SpatialNearest<K, Q, T, N>, f: F)
    where
        H: Distance<Q, Output = T>,
        F: FnMut(SpatialEntryMove<'_, S, K, V, H, T, N>) -> ControlFlow<()>,
    {
        self.for_each_nearest_move_in(SpatialNearestSearch::default(), search, f)
    }
    /// The nearest entry of the search.
    fn nearest_move_with<Q>(&mut self, search: SpatialNearest<K, Q, T, N>) -> Option<SpatialEntryMove<'_, S, K, V, H, T, N>>
    where
        H: Distance<Q, Output = T>;

    /// The entries, the nearest to the shape first.
    fn for_each_nearest_move<Q, F>(&mut self, target: Q, f: F)
    where
        H: Distance<Q, Output = T>,
        Q: SpatialNearestTarget<T, N>,
        F: FnMut(SpatialEntryMove<'_, S, K, V, H, T, N>) -> ControlFlow<()>,
    {
        self.for_each_nearest_move_with(SpatialNearest::new(target), f)
    }
    /// The entry nearest to the shape.
    fn nearest_move<Q>(&mut self, target: Q) -> Option<SpatialEntryMove<'_, S, K, V, H, T, N>>
    where
        H: Distance<Q, Output = T>,
        Q: SpatialNearestTarget<T, N>,
    {
        self.nearest_move_with(SpatialNearest::new(target))
    }

    /// The entries at least `offset` away from the shape, the nearest first.
    fn for_each_nearest_move_offset<Q, F>(&mut self, target: Q, offset: T, f: F)
    where
        H: Distance<Q, Output = T>,
        Q: SpatialNearestTarget<T, N>,
        F: FnMut(SpatialEntryMove<'_, S, K, V, H, T, N>) -> ControlFlow<()>,
    {
        self.for_each_nearest_move_with(SpatialNearest::new(target).with_offset(offset), f)
    }
    /// The nearest entry at least `offset` away from the shape.
    fn nearest_move_offset<Q>(&mut self, target: Q, offset: T) -> Option<SpatialEntryMove<'_, S, K, V, H, T, N>>
    where
        H: Distance<Q, Output = T>,
        Q: SpatialNearestTarget<T, N>,
    {
        self.nearest_move_with(SpatialNearest::new(target).with_offset(offset))
    }

    /// The other entries, the nearest to the entry `key` first. Returns `false` if there is no such entry.
    fn for_each_nearest_move_key<F>(&mut self, key: K, f: F) -> bool
    where
        Self: ISpatialGetHitbox<K, H>,
        F: FnMut(SpatialEntryMove<'_, S, K, V, H, T, N>) -> ControlFlow<()>,
    {
        let Some(hitbox) = self.get_hitbox(key) else {
            return false;
        };
        self.for_each_nearest_move_with(SpatialNearest::from_hitbox(key, hitbox), f);
        true
    }
    /// The other entry nearest to the entry `key`.
    fn nearest_move_key(&mut self, key: K) -> Option<SpatialEntryMove<'_, S, K, V, H, T, N>>
    where
        Self: ISpatialGetHitbox<K, H>,
    {
        let hitbox = self.get_hitbox(key)?;
        self.nearest_move_with(SpatialNearest::from_hitbox(key, hitbox))
    }

    /// The entries, the nearest to a hitbox that is not inserted first.
    fn for_each_nearest_move_hitbox<F>(&mut self, hitbox: &H, f: F)
    where
        H: Clone,
        F: FnMut(SpatialEntryMove<'_, S, K, V, H, T, N>) -> ControlFlow<()>,
    {
        self.for_each_nearest_move_with(SpatialNearest::new_hitbox(hitbox.clone()), f)
    }
    /// The entry nearest to a hitbox that is not inserted.
    fn nearest_move_hitbox(&mut self, hitbox: &H) -> Option<SpatialEntryMove<'_, S, K, V, H, T, N>>
    where
        H: Clone,
    {
        self.nearest_move_with(SpatialNearest::new_hitbox(hitbox.clone()))
    }
    /// The entries inside a hitbox that is not inserted: the ones touching or overlapping it, the smallest key first.
    fn for_each_in_hitbox_move<F>(&mut self, hitbox: &H, f: F)
    where
        H: Clone,
        F: FnMut(SpatialEntryMove<'_, S, K, V, H, T, N>) -> ControlFlow<()>,
    {
        self.for_each_nearest_move_with(SpatialNearest::new_hitbox(hitbox.clone()).with_max_distance(T::ZERO), f)
    }
    /// The entries at most `max_distance` away from the shape (a point and a radius for a disc), the nearest first.
    fn for_each_within_move<Q, F>(&mut self, target: Q, max_distance: T, f: F)
    where
        H: Distance<Q, Output = T>,
        Q: SpatialNearestTarget<T, N>,
        F: FnMut(SpatialEntryMove<'_, S, K, V, H, T, N>) -> ControlFlow<()>,
    {
        self.for_each_nearest_move_with(SpatialNearest::new(target).with_max_distance(max_distance), f)
    }
}

/// The entries of a spatial structure moved out, the nearest to a target first (see [`ISpatialIterNearest`]).
pub trait ISpatialIntoIterNearest<K, V, H, T, const N: usize>: Sized
where
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type IntoIterNearest<Q, W>: Iterator<Item = SpatialEntry<K, V, H, T, N>>
    where
        H: Distance<Q, Output = T>,
        W: BorrowMut<SpatialNearestSearch<K, T, N>>;

    /// The same as [`Self::into_iter_nearest_with`], with the buffer of the search: owned, or borrowed (`&mut`) to reuse
    /// its allocations.
    fn into_iter_nearest_in<Q, W>(self, buffer: W, search: SpatialNearest<K, Q, T, N>) -> Self::IntoIterNearest<Q, W>
    where
        H: Distance<Q, Output = T>,
        W: BorrowMut<SpatialNearestSearch<K, T, N>>;
    /// The entries of the search, the nearest first.
    fn into_iter_nearest_with<Q>(self, search: SpatialNearest<K, Q, T, N>) -> Self::IntoIterNearest<Q, SpatialNearestSearch<K, T, N>>
    where
        H: Distance<Q, Output = T>,
    {
        self.into_iter_nearest_in(SpatialNearestSearch::default(), search)
    }
    /// The nearest entry of the search.
    fn into_nearest_with<Q>(self, search: SpatialNearest<K, Q, T, N>) -> Option<SpatialEntry<K, V, H, T, N>>
    where
        H: Distance<Q, Output = T>,
    {
        self.into_iter_nearest_with(search).next()
    }

    /// The entries, the nearest to the shape first.
    fn into_iter_nearest<Q>(self, target: Q) -> Self::IntoIterNearest<Q, SpatialNearestSearch<K, T, N>>
    where
        H: Distance<Q, Output = T>,
        Q: SpatialNearestTarget<T, N>,
    {
        self.into_iter_nearest_with(SpatialNearest::new(target))
    }
    /// The entry nearest to the shape.
    fn into_nearest<Q>(self, target: Q) -> Option<SpatialEntry<K, V, H, T, N>>
    where
        H: Distance<Q, Output = T>,
        Q: SpatialNearestTarget<T, N>,
    {
        self.into_nearest_with(SpatialNearest::new(target))
    }

    /// The entries at least `offset` away from the shape, the nearest first.
    fn into_iter_nearest_offset<Q>(self, target: Q, offset: T) -> Self::IntoIterNearest<Q, SpatialNearestSearch<K, T, N>>
    where
        H: Distance<Q, Output = T>,
        Q: SpatialNearestTarget<T, N>,
    {
        self.into_iter_nearest_with(SpatialNearest::new(target).with_offset(offset))
    }
    /// The nearest entry at least `offset` away from the shape.
    fn into_nearest_offset<Q>(self, target: Q, offset: T) -> Option<SpatialEntry<K, V, H, T, N>>
    where
        H: Distance<Q, Output = T>,
        Q: SpatialNearestTarget<T, N>,
    {
        self.into_nearest_with(SpatialNearest::new(target).with_offset(offset))
    }

    /// The other entries, the nearest to the entry `key` first. Gives back the structure if there is no such entry.
    fn into_iter_nearest_key(self, key: K) -> Result<Self::IntoIterNearest<H, SpatialNearestSearch<K, T, N>>, Self>
    where
        Self: ISpatialGetHitbox<K, H>,
    {
        match self.get_hitbox(key) {
            Some(hitbox) => Ok(self.into_iter_nearest_with(SpatialNearest::from_hitbox(key, hitbox))),
            None => Err(self),
        }
    }
    /// The other entry nearest to the entry `key`.
    fn into_nearest_key(self, key: K) -> Option<SpatialEntry<K, V, H, T, N>>
    where
        Self: ISpatialGetHitbox<K, H>,
    {
        let hitbox = self.get_hitbox(key)?;
        self.into_nearest_with(SpatialNearest::from_hitbox(key, hitbox))
    }

    /// The other entries, the nearest to the entry first.
    fn into_iter_nearest_entry<E>(self, entry: &SpatialEntryOf<'_, K, E, H, T, N>) -> Self::IntoIterNearest<H, SpatialNearestSearch<K, T, N>>
    where
        H: Clone,
    {
        self.into_iter_nearest_with(SpatialNearest::from_entry(entry))
    }
    /// The other entry nearest to the entry.
    fn into_nearest_entry<E>(self, entry: &SpatialEntryOf<'_, K, E, H, T, N>) -> Option<SpatialEntry<K, V, H, T, N>>
    where
        H: Clone,
    {
        self.into_nearest_with(SpatialNearest::from_entry(entry))
    }

    /// The entries, the nearest to a hitbox that is not inserted first.
    fn into_iter_nearest_hitbox(self, hitbox: &H) -> Self::IntoIterNearest<H, SpatialNearestSearch<K, T, N>>
    where
        H: Clone,
    {
        self.into_iter_nearest_with(SpatialNearest::new_hitbox(hitbox.clone()))
    }
    /// The entry nearest to a hitbox that is not inserted.
    fn into_nearest_hitbox(self, hitbox: &H) -> Option<SpatialEntry<K, V, H, T, N>>
    where
        H: Clone,
    {
        self.into_nearest_with(SpatialNearest::new_hitbox(hitbox.clone()))
    }
    /// The entries inside a hitbox that is not inserted: the ones touching or overlapping it, the smallest key first.
    fn into_iter_in_hitbox(self, hitbox: &H) -> Self::IntoIterNearest<H, SpatialNearestSearch<K, T, N>>
    where
        H: Clone,
    {
        self.into_iter_nearest_with(SpatialNearest::new_hitbox(hitbox.clone()).with_max_distance(T::ZERO))
    }
    /// The entries at most `max_distance` away from the shape (a point and a radius for a disc), the nearest first.
    fn into_iter_within<Q>(self, target: Q, max_distance: T) -> Self::IntoIterNearest<Q, SpatialNearestSearch<K, T, N>>
    where
        H: Distance<Q, Output = T>,
        Q: SpatialNearestTarget<T, N>,
    {
        self.into_iter_nearest_with(SpatialNearest::new(target).with_max_distance(max_distance))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Debug;

    /// A spatial structure for the tests: the key of an entry is its position, and a query checks every entry.
    #[derive(Clone)]
    struct World<V, T, const N: usize> {
        values: Vec<Option<V>>,
        hitboxes: Vec<Option<RectOf<T, N>>>,
    }

    impl<V, T, const N: usize> World<V, T, N>
    where
        T: Number,
    {
        fn new(entries: impl IntoIterator<Item = (RectOf<T, N>, V)>) -> Self {
            let (hitboxes, values) = entries.into_iter().map(|(hitbox, value)| (Some(hitbox), Some(value))).unzip();
            Self { values, hitboxes }
        }
    }

    /// The keys of the hitboxes overlapping the area (every hitbox for `None`).
    fn query<T: Number, const N: usize>(hitboxes: &[Option<RectOf<T, N>>], area: Option<RectOf<T, N>>) -> std::vec::IntoIter<usize> {
        (0..hitboxes.len())
            .filter(|key| hitboxes[*key].is_some_and(|hitbox| area.is_none_or(|area| overlaps(&hitbox, &area))))
            .collect::<Vec<_>>()
            .into_iter()
    }
    /// The distance from the entry to the target, and its bounding box.
    fn distance<T, Q, const N: usize>(hitboxes: &[Option<RectOf<T, N>>], key: usize, target: &Q) -> Option<(T, RectOf<T, N>)>
    where
        T: Number,
        RectOf<T, N>: Distance<Q, Output = T>,
    {
        let hitbox = hitboxes.get(key).copied().flatten()?;
        Some((hitbox.distance_to(target), hitbox))
    }

    /// Every entry, by ref.
    impl<'b, V, T, const N: usize> SpatialNearestSource<usize, RectOf<T, N>, T, N> for &'b World<V, T, N>
    where
        T: Number,
    {
        fn nearest_len(&self) -> usize {
            self.hitboxes.iter().flatten().count()
        }
        fn nearest_view(&self) -> Option<RectOf<T, N>> {
            None
        }
        fn nearest_query(&self, area: Option<RectOf<T, N>>) -> impl Iterator<Item = usize> {
            query(&self.hitboxes, area)
        }
        fn nearest_distance<Q>(&self, key: usize, target: &Q) -> Option<(T, RectOf<T, N>)>
        where
            RectOf<T, N>: Distance<Q, Output = T>,
        {
            distance(&self.hitboxes, key, target)
        }
    }

    impl<V, T, const N: usize> ISpatialGetHitbox<usize, RectOf<T, N>> for World<V, T, N>
    where
        T: Copy,
    {
        fn get_hitbox(&self, key: usize) -> Option<RectOf<T, N>> {
            self.hitboxes.get(key).copied().flatten()
        }
    }
    impl<V, T, const N: usize> CollectionIndex<usize> for World<V, T, N>
    where
        T: Number,
    {
        type Output = V;
        type Ref<'a>
            = SpatialEntryRef<'a, usize, V, RectOf<T, N>, T, N>
        where
            Self: 'a;
    }
    impl<V, T, const N: usize> Get<usize> for World<V, T, N>
    where
        T: Number,
    {
        fn get<'a>(&'a self, key: usize) -> Option<Self::Ref<'a>>
        where
            V: 'a,
        {
            let hitbox = self.hitboxes.get(key)?.as_ref()?;
            Some(SpatialEntryOf::new_with_bounding_box(key, self.values[key].as_ref()?, hitbox, *hitbox))
        }
    }
    impl<V, T, const N: usize> ISpatialGetValue<usize, V, RectOf<T, N>, T, N> for World<V, T, N>
    where
        T: Number,
    {
        fn to_entry<'a>(entry: Self::Ref<'a>) -> SpatialEntryRef<'a, usize, V, RectOf<T, N>, T, N>
        where
            Self: 'a,
        {
            entry
        }
    }
    /// By [`Get`]: the entries of the keys of [`ISpatialIterNearestId`].
    impl<V, T, const N: usize> ISpatialIterNearest<usize, V, RectOf<T, N>, T, N> for World<V, T, N>
    where
        T: Number,
        RectOf<T, N>: SpatialHitbox<T, N>,
    {
        type IterNearest<'b, Q, W>
            = SpatialNearestRefs<'b, Self, <Self as ISpatialIterNearestId<usize, RectOf<T, N>, T, N>>::IterNearestId<'b, Q, W>, usize, V, RectOf<T, N>, T, N>
        where
            Self: 'b,
            V: 'b,
            RectOf<T, N>: 'b + Distance<Q, Output = T>,
            Q: 'b,
            W: BorrowMut<SpatialNearestSearch<usize, T, N>>;

        fn iter_nearest_in<'b, Q, W>(&'b self, buffer: W, search: SpatialNearest<usize, Q, T, N>) -> Self::IterNearest<'b, Q, W>
        where
            V: 'b,
            RectOf<T, N>: 'b + Distance<Q, Output = T>,
            Q: 'b,
            W: BorrowMut<SpatialNearestSearch<usize, T, N>>,
        {
            SpatialNearestRefs::new(self, self.iter_nearest_id_in(buffer, search))
        }
    }
    impl<V, T, const N: usize> ISpatialIterNearestId<usize, RectOf<T, N>, T, N> for World<V, T, N>
    where
        T: Number,
        RectOf<T, N>: SpatialHitbox<T, N>,
    {
        type IterNearestId<'b, Q, W>
            = SpatialNearestIds<usize, RectOf<T, N>, T, N, Q, &'b Self, W>
        where
            Self: 'b,
            RectOf<T, N>: 'b + Distance<Q, Output = T>,
            Q: 'b,
            W: BorrowMut<SpatialNearestSearch<usize, T, N>>;

        fn iter_nearest_id_in<'b, Q, W>(&'b self, buffer: W, search: SpatialNearest<usize, Q, T, N>) -> Self::IterNearestId<'b, Q, W>
        where
            RectOf<T, N>: 'b + Distance<Q, Output = T>,
            Q: 'b,
            W: BorrowMut<SpatialNearestSearch<usize, T, N>>,
        {
            SpatialNearestIds::new_in(buffer, self, search)
        }
    }

    /// Every entry, by mut: the values not given yet.
    struct WorldMut<'b, V, T, const N: usize> {
        values: Vec<Option<&'b mut V>>,
        hitboxes: &'b [Option<RectOf<T, N>>],
    }
    impl<'b, V, T, const N: usize> SpatialNearestSource<usize, RectOf<T, N>, T, N> for WorldMut<'b, V, T, N>
    where
        T: Number,
    {
        fn nearest_len(&self) -> usize {
            self.hitboxes.iter().flatten().count()
        }
        fn nearest_view(&self) -> Option<RectOf<T, N>> {
            None
        }
        fn nearest_query(&self, area: Option<RectOf<T, N>>) -> impl Iterator<Item = usize> {
            query(self.hitboxes, area)
        }
        fn nearest_distance<Q>(&self, key: usize, target: &Q) -> Option<(T, RectOf<T, N>)>
        where
            RectOf<T, N>: Distance<Q, Output = T>,
        {
            distance(self.hitboxes, key, target)
        }
    }
    impl<'b, V, T, const N: usize> SpatialNearestTake<usize> for WorldMut<'b, V, T, N>
    where
        T: Number,
    {
        type Item = SpatialEntryMut<'b, usize, V, RectOf<T, N>, T, N>;
        fn nearest_take(&mut self, key: usize) -> Option<Self::Item> {
            let hitbox = self.hitboxes[key].as_ref()?;
            Some(SpatialEntryOf::new_with_bounding_box(key, self.values[key].take()?, hitbox, *hitbox))
        }
    }
    impl<V, T, const N: usize> ISpatialIterNearestMut<usize, V, RectOf<T, N>, T, N> for World<V, T, N>
    where
        T: Number,
        RectOf<T, N>: SpatialHitbox<T, N>,
    {
        type IterNearestMut<'b, Q, W>
            = SpatialNearestIter<usize, RectOf<T, N>, T, N, Q, WorldMut<'b, V, T, N>, W>
        where
            Self: 'b,
            V: 'b,
            RectOf<T, N>: 'b + Distance<Q, Output = T>,
            Q: 'b,
            W: BorrowMut<SpatialNearestSearch<usize, T, N>>;

        fn iter_nearest_mut_in<'b, Q, W>(&'b mut self, buffer: W, search: SpatialNearest<usize, Q, T, N>) -> Self::IterNearestMut<'b, Q, W>
        where
            V: 'b,
            RectOf<T, N>: 'b + Distance<Q, Output = T>,
            Q: 'b,
            W: BorrowMut<SpatialNearestSearch<usize, T, N>>,
        {
            let source = WorldMut { values: self.values.iter_mut().map(Option::as_mut).collect(), hitboxes: &self.hitboxes };
            SpatialNearestIter::new_in(buffer, source, search)
        }
    }

    /// Every entry, by value.
    struct WorldInto<V, T, const N: usize>(World<V, T, N>);
    impl<V, T, const N: usize> SpatialNearestSource<usize, RectOf<T, N>, T, N> for WorldInto<V, T, N>
    where
        T: Number,
    {
        fn nearest_len(&self) -> usize {
            self.0.hitboxes.iter().flatten().count()
        }
        fn nearest_view(&self) -> Option<RectOf<T, N>> {
            None
        }
        fn nearest_query(&self, area: Option<RectOf<T, N>>) -> impl Iterator<Item = usize> {
            query(&self.0.hitboxes, area)
        }
        fn nearest_distance<Q>(&self, key: usize, target: &Q) -> Option<(T, RectOf<T, N>)>
        where
            RectOf<T, N>: Distance<Q, Output = T>,
        {
            distance(&self.0.hitboxes, key, target)
        }
    }
    impl<V, T, const N: usize> SpatialNearestTake<usize> for WorldInto<V, T, N>
    where
        T: Number,
        RectOf<T, N>: SpatialHitbox<T, N>,
    {
        type Item = SpatialEntry<usize, V, RectOf<T, N>, T, N>;
        fn nearest_take(&mut self, key: usize) -> Option<Self::Item> {
            Some(SpatialEntry::new(key, self.0.values[key].take()?, self.0.hitboxes[key]?))
        }
    }
    impl<V, T, const N: usize> ISpatialIntoIterNearest<usize, V, RectOf<T, N>, T, N> for World<V, T, N>
    where
        T: Number,
        RectOf<T, N>: SpatialHitbox<T, N>,
    {
        type IntoIterNearest<Q, W>
            = SpatialNearestIter<usize, RectOf<T, N>, T, N, Q, WorldInto<V, T, N>, W>
        where
            RectOf<T, N>: Distance<Q, Output = T>,
            W: BorrowMut<SpatialNearestSearch<usize, T, N>>;

        fn into_iter_nearest_in<Q, W>(self, buffer: W, search: SpatialNearest<usize, Q, T, N>) -> Self::IntoIterNearest<Q, W>
        where
            RectOf<T, N>: Distance<Q, Output = T>,
            W: BorrowMut<SpatialNearestSearch<usize, T, N>>,
        {
            SpatialNearestIter::new_in(buffer, WorldInto(self), search)
        }
    }

    /// Only type checked: no structure of the tests moves its entries.
    #[allow(dead_code)]
    fn nearest_move<S, W>(world: &mut W) -> Option<usize>
    where
        S: SpatialIndexMove<usize, f32, 2>,
        W: ISpatialIterNearestMove<S, usize, char, RectOf<f32, 2>, f32, 2>,
    {
        let mut keys = Vec::new();
        world.for_each_nearest_move(vector2(0f32, 0.), |mut entry| {
            entry.hitbox_mut().pos += vector2(1., 0.);
            keys.push(entry.key());
            if keys.len() < 3 { ControlFlow::Continue(()) } else { ControlFlow::Break(()) }
        });
        let mut entry = world.nearest_move(vector2(0f32, 0.))?;
        entry.hitbox_mut().pos += vector2(1., 0.);
        Some(entry.key())
    }

    /// The entries of the tests, moved by `shift` (to be positive for an unsigned number).
    fn world<T: Number>(c: &impl Fn(i32) -> T, shift: i32) -> World<usize, T, 2> {
        let rects = [
            (0, 0, 1, 1),
            (5, 2, 2, 1),
            (-7, 3, 1, 4),
            (10, -10, 3, 3),
            (2, 8, 1, 1),
            (-3, -3, 2, 2),
            (20, 0, 1, 1),
            (0, 15, 4, 1),
            (-12, -12, 1, 1),
            (7, 7, 0, 0),
            (1, 1, 1, 1),
            (-1, 4, 6, 2),
        ];
        World::new(rects.into_iter().enumerate().map(|(value, (x, y, w, h))| (rectangle2(c(x + shift), c(y + shift), c(w), c(h)), value)))
    }

    /// The entries come once each, the nearest first: like every entry at least `offset` away, sorted.
    #[track_caller]
    fn check<T, Q>(world: &World<usize, T, 2>, target: Q, offset: T)
    where
        T: Number + Debug,
        RectOf<T, 2>: SpatialHitbox<T, 2> + Distance<Q, Output = T>,
        Q: SpatialNearestTarget<T, 2> + Clone + Debug,
    {
        let distance = |hitbox: &RectOf<T, 2>| hitbox.distance_to(&target);
        let mut expected: Vec<T> = world.hitboxes.iter().flatten().map(distance).filter(|d| *d >= offset).collect();
        expected.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let by_id: Vec<T> = world.iter_nearest_id_offset(target.clone(), offset).map(|key| distance(&world.get_hitbox(key).unwrap())).collect();
        assert_eq!(by_id, expected, "{target:?} {offset:?}");
        let by_ref: Vec<T> = world.iter_nearest_offset(target.clone(), offset).map(|entry| distance(entry.hitbox())).collect();
        assert_eq!(by_ref, expected, "{target:?} {offset:?}");
        let nearest = world.nearest_offset(target.clone(), offset).map(|entry| distance(entry.hitbox()));
        assert_eq!(nearest, expected.first().copied(), "{target:?} {offset:?}");

        let by_mut: Vec<T> = world.clone().iter_nearest_mut_offset(target.clone(), offset).map(|entry| distance(entry.hitbox())).collect();
        assert_eq!(by_mut, expected, "{target:?} {offset:?}");
        let by_value: Vec<T> = world.clone().into_iter_nearest_offset(target.clone(), offset).map(|entry| distance(&entry.hitbox)).collect();
        assert_eq!(by_value, expected, "{target:?} {offset:?}");

        // At most a distance (the offset is also used as one): the same, cut where the next one is too far.
        let mut every: Vec<T> = world.hitboxes.iter().flatten().map(distance).collect();
        every.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let within: Vec<T> = every.iter().copied().filter(|d| *d <= offset).collect();
        let by_id: Vec<T> = world.iter_id_within(target.clone(), offset).map(|key| distance(&world.get_hitbox(key).unwrap())).collect();
        assert_eq!(by_id, within, "{target:?} within {offset:?}");
        let by_ref: Vec<T> = world.iter_within(target.clone(), offset).map(|entry| distance(entry.hitbox())).collect();
        assert_eq!(by_ref, within, "{target:?} within {offset:?}");
        let by_mut: Vec<T> = world.clone().iter_within_mut(target.clone(), offset).map(|entry| distance(entry.hitbox())).collect();
        assert_eq!(by_mut, within, "{target:?} within {offset:?}");
        let by_value: Vec<T> = world.clone().into_iter_within(target.clone(), offset).map(|entry| distance(&entry.hitbox)).collect();
        assert_eq!(by_value, within, "{target:?} within {offset:?}");
        // Between the offset and a distance.
        let between: Vec<T> = expected.iter().copied().filter(|d| *d <= offset + offset).collect();
        let by_ref: Vec<T> = world.iter_nearest_with(SpatialNearest::new(target.clone()).with_offset(offset).with_max_distance(offset + offset)).map(|entry| distance(entry.hitbox())).collect();
        assert_eq!(by_ref, between, "{target:?} from {offset:?} to twice");
    }

    /// Every shape, with the coordinates moved by `shift`.
    fn check_targets<T>(c: impl Fn(i32) -> T, shift: i32)
    where
        T: DistanceScalar + Debug,
        DistanceDefault: DistancePolicy<T>,
    {
        let world = world(&c, shift);
        let pos = |x: i32, y: i32| vector2(c(x + shift), c(y + shift));
        let rect = rectangle2(c(3 + shift), c(3 + shift), c(2), c(2));
        let segment = Segment::new(pos(0, 0), pos(6, 3));
        for offset in [c(0), c(3)] {
            check(&world, pos(1, 1), offset);
            check(&world, rect, offset);
            check(&world, MinMax::from(rect), offset);
            check(&world, Circle::new(pos(4, 4), c(2)), offset);
            check(&world, Ellipse::new(pos(4, 4), vector2(c(3), c(1))), offset);
            check(&world, Line::new(pos(0, 1), pos(1, 2)), offset);
            check(&world, Ray::new(pos(0, 1), pos(1, 2)), offset);
            check(&world, segment, offset);
            check(&world, LineRange::from(segment), offset);
            check(&world, Tickness::new(LineRange::from(segment), [c(1), c(2)]), offset);
            check(&world, Tickness::new(segment, c(1)), offset);
            check(&world, Tickness::new(rect, c(1)), offset);
        }
    }

    #[test]
    fn every_target_float_and_integer() {
        check_targets(|x| x as f32, 0);
        check_targets(|x| x as f64, 0);
        check_targets(|x| x, 0);
        check_targets(|x| x as i64, 0);
        check_targets(|x| x as i8, 0);
        check_targets(|x| x as u32, 20);
        check_targets(|x| x as u8, 20);
    }

    #[test]
    fn by_key_entry_mut_and_value() {
        let mut world = world(&|x| x, 0);
        let origin = vector2(0, 0);

        // By key: the entry itself is skipped.
        let from = world.get_hitbox(10).unwrap();
        let mut expected: Vec<i32> = world.hitboxes.iter().enumerate().filter(|(key, _)| *key != 10).filter_map(|(_, hitbox)| hitbox.map(|hitbox| hitbox.distance_to(&from))).collect();
        expected.sort();
        let by_key: Vec<i32> = world.iter_nearest_key(10).unwrap().map(|entry| entry.hitbox().distance_to(&from)).collect();
        assert_eq!(by_key, expected);
        assert!(world.iter_nearest_key(100).is_none());
        assert_eq!(world.nearest_id_key(0), Some(10));
        let without: Vec<usize> = world.iter_nearest_id_with(SpatialNearest::new(origin).without(0)).collect();
        assert_eq!(without.len(), 11);
        assert!(without.iter().all(|key| *key != 0));

        // From an entry: the one at the origin, then the one touching it.
        let entry = world.nearest(origin).unwrap();
        assert_eq!((entry.key(), *entry), (0, 0));
        assert_eq!(world.nearest_entry(&entry).unwrap().key(), 10);
        assert_eq!(world.nearest_key(0).unwrap().key(), 10);

        // By mut: the 3 nearest, at 0, 2 and 2.
        for mut entry in world.iter_nearest_mut(origin).take(3) {
            *entry += 100;
        }
        let changed: Vec<usize> = world.values.iter().flatten().copied().filter(|value| *value >= 100).collect();
        assert_eq!(changed, [100, 105, 110]);
        assert_eq!(*world.nearest_mut_key(0).unwrap(), 110);

        // By value.
        let keys: Vec<usize> = world.clone().into_iter_nearest(origin).map(|entry| entry.key).collect();
        assert_eq!(keys.len(), 12);
        assert_eq!(keys[0], 0);
        let first = world.clone().into_nearest(origin).unwrap();
        assert_eq!((first.key, first.value), (0, 100));
        assert!(world.clone().into_iter_nearest_key(100).is_err());
        assert_eq!(world.into_nearest_key(0).unwrap().key, 10);
    }

    /// A hitbox that is not inserted: the nearest entries, and the ones inside it (touching or overlapping).
    #[test]
    fn from_a_hitbox_that_is_not_inserted() {
        let world = world(&|x| x, 0);
        let hitbox = rectangle2(3, 3, 3, 2);
        let distance = |entry: &RectOf<i32, 2>| entry.distance_to(&hitbox);
        let mut expected: Vec<i32> = world.hitboxes.iter().flatten().map(distance).collect();
        expected.sort();
        let inside: Vec<usize> = (0..12).filter(|key| distance(&world.hitboxes[*key].unwrap()) == 0).collect();
        // The test means something: some are inside, some are not.
        assert!(inside.len() >= 2 && inside.len() < 12, "{inside:?}");

        // The nearest.
        let nearest: Vec<i32> = world.iter_nearest_hitbox(&hitbox).map(|entry| distance(entry.hitbox())).collect();
        assert_eq!(nearest, expected);
        assert_eq!(world.iter_nearest_id_hitbox(&hitbox).map(|key| distance(&world.get_hitbox(key).unwrap())).collect::<Vec<_>>(), expected);
        assert_eq!(world.nearest_hitbox(&hitbox).map(|entry| distance(entry.hitbox())), Some(0));
        assert_eq!(world.nearest_id_hitbox(&hitbox).map(|key| distance(&world.get_hitbox(key).unwrap())), Some(0));
        assert_eq!(world.clone().iter_nearest_mut_hitbox(&hitbox).map(|entry| distance(entry.hitbox())).collect::<Vec<_>>(), expected);
        assert_eq!(world.clone().nearest_mut_hitbox(&hitbox).map(|entry| distance(entry.hitbox())), Some(0));
        assert_eq!(world.clone().into_iter_nearest_hitbox(&hitbox).map(|entry| distance(&entry.hitbox)).collect::<Vec<_>>(), expected);
        assert_eq!(world.clone().into_nearest_hitbox(&hitbox).map(|entry| distance(&entry.hitbox)), Some(0));

        // Inside: at distance zero, the smallest key first.
        assert_eq!(world.iter_id_in_hitbox(&hitbox).collect::<Vec<_>>(), inside);
        assert_eq!(world.iter_in_hitbox(&hitbox).map(|entry| entry.key()).collect::<Vec<_>>(), inside);
        assert_eq!(world.clone().iter_in_hitbox_mut(&hitbox).map(|entry| entry.key()).collect::<Vec<_>>(), inside);
        assert_eq!(world.clone().into_iter_in_hitbox(&hitbox).map(|entry| entry.key).collect::<Vec<_>>(), inside);

        // An empty hitbox is a point: the entry containing it.
        let point = rectangle2(5, 2, 0, 0);
        assert_eq!(world.iter_id_in_hitbox(&point).collect::<Vec<_>>(), world.iter_id_within(vector2(5, 2), 0).collect::<Vec<_>>());
    }

    /// Far apart integers: the search doesn't overflow.
    #[test]
    fn far_integers() {
        let world = World::new([
            (rectangle2(1_000_000_000, 0, 1, 1), 'a'),
            (rectangle2(-1_000_000_000, 5, 1, 1), 'b'),
            (rectangle2(3, 3, 1, 1), 'c'),
        ]);
        let values: Vec<char> = world.iter_nearest(vector2(0, 0)).map(|entry| *entry).collect();
        assert_eq!(values, ['c', 'a', 'b']);
    }

    /// A cropped view: only the entries overlapping it.
    #[test]
    fn in_a_view() {
        let world = world(&|x| x, 0);
        let (view, target) = (rectangle2(-5, -5, 10, 10), vector2(0, 0));
        let source = &world;
        let mut search = SpatialNearestSearch::from_source(&SpatialNearest::new(target), &source).with_view(view);
        let mut found = Vec::new();
        while let Some(key) = search.next_from(&source, &target) {
            let hitbox = world.hitboxes[key].unwrap();
            assert!(overlaps(&hitbox, &view));
            found.push(hitbox.distance_to(&target));
        }
        let mut expected: Vec<i32> = world.hitboxes.iter().flatten().filter(|hitbox| overlaps(hitbox, &view)).map(|hitbox| hitbox.distance_to(&target)).collect();
        expected.sort();
        assert_eq!(found, expected);
    }
}

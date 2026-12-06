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
/// point), [`Rectangle`], [`MinMax`], [`Line`], [`Ray`], [`Segment`], [`LineRange`], and a [`Tickness`] around each of
/// them ([`Circle`], [`Ellipse`], [`TickLineRange`]...).
///
/// The distance from an entry to it is the one of its hitbox ([`Distance`]).
pub trait SpatialNearestTarget<T, const N: usize>
where
    T: Number,
{
    /// The rectangle containing the shape: the entries are searched around it. `None` when the shape is infinite (a
    /// line, a ray): every entry is checked once.
    fn target_bounding_box(&self) -> Option<Rectangle<T, N>>;
}

/// The rectangle between two corners, in any order.
fn corners_box<T: Number, const N: usize>(a: Vector<T, N>, b: Vector<T, N>) -> Rectangle<T, N> {
    let min = a.map_with(b, Min::min);
    Rectangle::new(min, a.map_with(b, Max::max) - min)
}

/// The rectangle grown by `margin` on each side.
fn grown<T: Number, const N: usize>(rect: Rectangle<T, N>, margin: Vector<T, N>) -> Rectangle<T, N> {
    Rectangle::new(rect.pos - margin, rect.size + margin + margin)
}

impl<T, const N: usize> SpatialNearestTarget<T, N> for Vector<T, N>
where
    T: Number,
{
    fn target_bounding_box(&self) -> Option<Rectangle<T, N>> {
        Some(Rectangle::new(*self, Vector::ZERO))
    }
}
impl<T, const N: usize> SpatialNearestTarget<T, N> for Rectangle<T, N>
where
    T: Number,
{
    fn target_bounding_box(&self) -> Option<Rectangle<T, N>> {
        Some(corners_box(self.min_corner(), self.max_corner()))
    }
}
impl<T, const N: usize> SpatialNearestTarget<T, N> for MinMax<T, N>
where
    T: Number,
{
    fn target_bounding_box(&self) -> Option<Rectangle<T, N>> {
        Some(corners_box(self.min_corner(), self.max_corner()))
    }
}

/// Infinite (`None`), unless it is a segment or a point.
fn line_bounding_box<L, T, const N: usize>(line: &L) -> Option<Rectangle<T, N>>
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
                fn target_bounding_box(&self) -> Option<Rectangle<T, N>> {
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
    fn target_bounding_box(&self) -> Option<Rectangle<T, N>> {
        Some(grown(self.value.target_bounding_box()?, Vector::splat(Max::max(self.radius, T::ZERO))))
    }
}
/// A radius going from `radius[0]` to `radius[1]` along a line ([`TickLineRange`]...).
impl<X, T, const N: usize> SpatialNearestTarget<T, N> for Tickness<X, [T; 2]>
where
    X: SpatialNearestTarget<T, N>,
    T: Number,
{
    fn target_bounding_box(&self) -> Option<Rectangle<T, N>> {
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
    fn target_bounding_box(&self) -> Option<Rectangle<T, N>> {
        Some(grown(self.value.target_bounding_box()?, self.radius.map(Abs::abs)))
    }
}
impl<S, P, T, const N: usize> SpatialNearestTarget<T, N> for ShapeWithDistance<S, P>
where
    S: SpatialNearestTarget<T, N>,
    T: Number,
{
    fn target_bounding_box(&self) -> Option<Rectangle<T, N>> {
        self.value.target_bounding_box()
    }
}

/// A search of the nearest entries of a spatial structure ([`ISpatialIterNearest::iter_nearest_with`]...): the entries
/// nearest to the target first, at least `offset` away from it, without the skipped entry.
///
/// ```ignore
/// spatial.iter_nearest_with(SpatialNearest::new(vec2(0., 0.)).with_offset(2.).without(id))
/// ```
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SpatialNearest<K, Q, T, const N: usize> {
    target: Q,
    target_bounding_box: Option<Rectangle<T, N>>,
    offset: T,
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
        Self { target, target_bounding_box, offset: T::ZERO, skip: None }
    }
    /// The other entries, the nearest to the hitbox of the entry `key`.
    pub fn from_hitbox(key: K, hitbox: Q) -> Self
    where
        Q: SpatialHitbox<T, N>,
    {
        Self { target_bounding_box: Some(hitbox.bounding_box()), target: hitbox, offset: T::ZERO, skip: Some(key) }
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
    /// Without the entry `key`.
    pub fn without(self, key: K) -> Self {
        Self { skip: Some(key), ..self }
    }

    /// The shape the distance is measured from.
    pub fn target(&self) -> &Q {
        &self.target
    }
    pub fn into_target(self) -> Q {
        self.target
    }
    /// The rectangle containing the target, `None` when it is infinite.
    pub fn target_bounding_box(&self) -> Option<Rectangle<T, N>> {
        self.target_bounding_box
    }
    /// The entries closer to the target are skipped.
    pub fn offset(&self) -> T {
        self.offset
    }
    /// The entry skipped.
    pub fn skipped(&self) -> Option<K>
    where
        K: Copy,
    {
        self.skip
    }
}

/// An entry found by a [`SpatialNearestSearch`], not given yet: the nearest first in a [`BinaryHeap`], then the first
/// found.
struct Candidate<K, T> {
    distance: T,
    order: usize,
    key: K,
}
impl<K, T: PartialOrd> Ord for Candidate<K, T> {
    fn cmp(&self, other: &Self) -> Ordering {
        // Reversed: a `BinaryHeap` gives the largest first.
        other.distance.partial_cmp(&self.distance).unwrap_or(Ordering::Equal).then_with(|| other.order.cmp(&self.order))
    }
}
impl<K, T: PartialOrd> PartialOrd for Candidate<K, T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl<K, T: PartialOrd> PartialEq for Candidate<K, T> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl<K, T: PartialOrd> Eq for Candidate<K, T> {}

/// Finds the entries of a [`SpatialNearest`], the nearest first, with any index ([`SpatialIndexQuery`]): for the
/// implementations of [`ISpatialIterNearest`]... Lazy, and for floats and integers (no overflow).
///
/// Queries the bounding box of the target grown by a radius, doubling the radius until it found entries closer than
/// it: the distance of an entry is at least the gap between its bounding box and the one of the target, so nothing
/// outside can be closer. An infinite target (a line...) checks every entry once.
pub struct SpatialNearestSearch<K, T, const N: usize> {
    /// The bounding box of the target, `None` when it is infinite.
    target: Option<Rectangle<T, N>>,
    offset: T,
    skip: Option<K>,
    /// Only the entries overlapping it (a cropped view), `None` for every entry.
    view: Option<Rectangle<T, N>>,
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
    /// The number of candidates found.
    order: usize,
}

impl<K, T, const N: usize> SpatialNearestSearch<K, T, N>
where
    K: SpatialKey + Eq + Hash,
    T: Number + MinValue + MaxValue,
{
    /// - `len`: the number of entries of the spatial structure.
    /// - `first_radius`: the radius of the first search around the target, about the size of an entry (`1` by default).
    pub fn new<Q>(search: &SpatialNearest<K, Q, T, N>, len: usize, first_radius: Option<T>) -> Self {
        let first_radius = first_radius.filter(|radius| *radius > T::ZERO && radius.is_finite()).unwrap_or(T::ONE);
        Self {
            target: search.target_bounding_box,
            offset: search.offset,
            skip: search.skip,
            view: None,
            // Nothing closer than the offset is given.
            first_radius: Max::max(first_radius, search.offset),
            radius: None,
            done: len == 0,
            seen: HashSet::new(),
            len,
            found: BinaryHeap::new(),
            order: 0,
        }
    }

    /// Only the entries overlapping the rectangle (touching it included): a cropped view.
    pub fn with_view(self, view: Rectangle<T, N>) -> Self {
        Self { view: Some(view), ..self }
    }

    /// The key of the next entry: the nearest, then the first found. `None` once every entry was given.
    ///
    /// - `query`: the keys of the entries whose bounding box overlaps the rectangle (touching it included), or of every
    ///   entry for `None`. A key can come more than once.
    /// - `entry`: the distance from the entry to the target, and the bounding box of the entry (`None` to skip it).
    ///   Called once per entry.
    pub fn next<I>(
        &mut self,
        mut query: impl FnMut(Option<Rectangle<T, N>>) -> I,
        mut entry: impl FnMut(K) -> Option<(T, Rectangle<T, N>)>,
    ) -> Option<K>
    where
        I: IntoIterator<Item = K>,
    {
        loop {
            match self.found.peek() {
                // Inside the radius searched: nothing outside can be closer.
                Some(nearest) if self.done || self.radius.is_some_and(|radius| nearest.distance <= radius) => {
                    return self.found.pop().map(|candidate| candidate.key);
                }
                None if self.done => return None,
                _ => self.search(&mut query, &mut entry),
            }
        }
    }

    /// The bounding box of the target grown by the next radius (doubled), `None` when it covers every value of `T`.
    fn grow(&mut self, target: Rectangle<T, N>) -> Option<Rectangle<T, N>> {
        let radius = match self.radius {
            None => self.first_radius,
            Some(radius) if radius > T::MAX / (T::ONE + T::ONE) => T::MAX,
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
        (!too_large && !everything).then(|| Rectangle::new(start, end - start))
    }

    /// Searches a radius twice larger than the last one, or every entry.
    fn search<I>(&mut self, query: &mut impl FnMut(Option<Rectangle<T, N>>) -> I, entry: &mut impl FnMut(K) -> Option<(T, Rectangle<T, N>)>)
    where
        I: IntoIterator<Item = K>,
    {
        let area = match self.target {
            Some(target) => self.grow(target),
            None => None,
        };
        let Self { skip, offset, view, seen, found, order, .. } = self;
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
            found.push(Candidate { distance, order: *order, key });
            *order += 1;
        }
        self.done = match area {
            Some(area) => self.seen.len() >= self.len || self.view.is_some_and(|view| contains(&area, &view)),
            None => true,
        };
    }
}

/// The hitbox of an entry, by its key: to search the entries nearest to it ([`ISpatialIterNearest::iter_nearest_key`]...).
pub trait ISpatialGetHitbox<K, H> {
    /// A copy of the hitbox of the entry `key`, `None` if there is no such entry.
    fn get_hitbox(&self, key: K) -> Option<H>;
}

/// The entries of a read only view or spatial structure, the nearest to a target first.
///
/// Searched from a shape ([`SpatialNearestTarget`]: a point, a rectangle, a circle, an ellipse, a line, a ray, a
/// segment...), from an entry (by its key or the entry itself, which is skipped), or with a [`SpatialNearest`] (only
/// the entries at least some distance away...). The distance of an entry is the one from its hitbox to the target
/// ([`Distance`]): `0` when they touch or overlap. It works with floats and integers.
///
/// [`Self::iter_nearest_with`] gives them lazily ([`SpatialNearestSearch`] finds them in any index). The nearest one
/// ([`Self::nearest_with`]) is the first of them by default: an implementation can find it faster.
///
/// By mut: [`ISpatialIterNearestMut`], by move: [`ISpatialIterNearestMove`], by value: [`ISpatialIntoIterNearest`].
pub trait ISpatialIterNearest<K, V, H, T, const N: usize>
where
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type IterNearest<'b, Q>: Iterator<Item = SpatialEntryRef<'b, K, V, H, T, N>>
    where
        Self: 'b,
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b;

    /// The entries of the search, the nearest first.
    fn iter_nearest_with<'b, Q>(&'b self, search: SpatialNearest<K, Q, T, N>) -> Self::IterNearest<'b, Q>
    where
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b;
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
    fn iter_nearest<'b, Q>(&'b self, target: Q) -> Self::IterNearest<'b, Q>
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
    fn iter_nearest_offset<'b, Q>(&'b self, target: Q, offset: T) -> Self::IterNearest<'b, Q>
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
    fn iter_nearest_key<'b>(&'b self, key: K) -> Option<Self::IterNearest<'b, H>>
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
    fn iter_nearest_entry<'b, E>(&'b self, entry: &SpatialEntryOf<'_, K, E, H, T, N>) -> Self::IterNearest<'b, H>
    where
        V: 'b,
        H: 'b + Clone,
    {
        self.iter_nearest_with(SpatialNearest::from_entry(entry))
    }
    /// The other entry nearest to the entry.
    fn nearest_entry<'b, E>(&'b self, entry: &SpatialEntryOf<'_, K, E, H, T, N>) -> Option<SpatialEntryRef<'b, K, V, H, T, N>>
    where
        V: 'b,
        H: 'b + Clone,
    {
        self.nearest_with(SpatialNearest::from_entry(entry))
    }
}

/// The entries of a mutable view or spatial structure, the nearest to a target first: their value can change, not
/// where they are (see [`ISpatialIterNearest`]).
pub trait ISpatialIterNearestMut<K, V, H, T, const N: usize>
where
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type IterNearestMut<'b, Q>: Iterator<Item = SpatialEntryMut<'b, K, V, H, T, N>>
    where
        Self: 'b,
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b;

    /// The entries of the search, the nearest first.
    fn iter_nearest_mut_with<'b, Q>(&'b mut self, search: SpatialNearest<K, Q, T, N>) -> Self::IterNearestMut<'b, Q>
    where
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b;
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
    fn iter_nearest_mut<'b, Q>(&'b mut self, target: Q) -> Self::IterNearestMut<'b, Q>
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
    fn iter_nearest_mut_offset<'b, Q>(&'b mut self, target: Q, offset: T) -> Self::IterNearestMut<'b, Q>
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
    fn iter_nearest_mut_key<'b>(&'b mut self, key: K) -> Option<Self::IterNearestMut<'b, H>>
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
    fn iter_nearest_mut_entry<'b, E>(&'b mut self, entry: &SpatialEntryOf<'_, K, E, H, T, N>) -> Self::IterNearestMut<'b, H>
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
}

/// The entries of a moving view or spatial structure, the nearest to a target first: their value and their hitbox can
/// change, an entry whose hitbox changed is moved in the index `S` when dropped (see [`ISpatialIterNearest`]).
///
/// The order is the one of the hitboxes before any move.
pub trait ISpatialIterNearestMove<S, K, V, H, T, const N: usize>
where
    S: SpatialIndexMove<K, T, N>,
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type IterNearestMove<'b, Q>: Iterator<Item = SpatialEntryMove<'b, S, K, V, H, T, N>>
    where
        Self: 'b,
        S: 'b,
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b;

    /// The entries of the search, the nearest first.
    fn iter_nearest_move_with<'b, Q>(&'b mut self, search: SpatialNearest<K, Q, T, N>) -> Self::IterNearestMove<'b, Q>
    where
        S: 'b,
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b;
    /// The nearest entry of the search.
    fn nearest_move_with<'b, Q>(&'b mut self, search: SpatialNearest<K, Q, T, N>) -> Option<SpatialEntryMove<'b, S, K, V, H, T, N>>
    where
        S: 'b,
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b,
    {
        self.iter_nearest_move_with(search).next()
    }

    /// The entries, the nearest to the shape first.
    fn iter_nearest_move<'b, Q>(&'b mut self, target: Q) -> Self::IterNearestMove<'b, Q>
    where
        S: 'b,
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b + SpatialNearestTarget<T, N>,
    {
        self.iter_nearest_move_with(SpatialNearest::new(target))
    }
    /// The entry nearest to the shape.
    fn nearest_move<'b, Q>(&'b mut self, target: Q) -> Option<SpatialEntryMove<'b, S, K, V, H, T, N>>
    where
        S: 'b,
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b + SpatialNearestTarget<T, N>,
    {
        self.nearest_move_with(SpatialNearest::new(target))
    }

    /// The entries at least `offset` away from the shape, the nearest first.
    fn iter_nearest_move_offset<'b, Q>(&'b mut self, target: Q, offset: T) -> Self::IterNearestMove<'b, Q>
    where
        S: 'b,
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b + SpatialNearestTarget<T, N>,
    {
        self.iter_nearest_move_with(SpatialNearest::new(target).with_offset(offset))
    }
    /// The nearest entry at least `offset` away from the shape.
    fn nearest_move_offset<'b, Q>(&'b mut self, target: Q, offset: T) -> Option<SpatialEntryMove<'b, S, K, V, H, T, N>>
    where
        S: 'b,
        V: 'b,
        H: 'b + Distance<Q, Output = T>,
        Q: 'b + SpatialNearestTarget<T, N>,
    {
        self.nearest_move_with(SpatialNearest::new(target).with_offset(offset))
    }

    /// The other entries, the nearest to the entry `key` first. `None` if there is no such entry.
    fn iter_nearest_move_key<'b>(&'b mut self, key: K) -> Option<Self::IterNearestMove<'b, H>>
    where
        Self: ISpatialGetHitbox<K, H>,
        S: 'b,
        V: 'b,
        H: 'b,
    {
        let hitbox = self.get_hitbox(key)?;
        Some(self.iter_nearest_move_with(SpatialNearest::from_hitbox(key, hitbox)))
    }
    /// The other entry nearest to the entry `key`.
    fn nearest_move_key<'b>(&'b mut self, key: K) -> Option<SpatialEntryMove<'b, S, K, V, H, T, N>>
    where
        Self: ISpatialGetHitbox<K, H>,
        S: 'b,
        V: 'b,
        H: 'b,
    {
        let hitbox = self.get_hitbox(key)?;
        self.nearest_move_with(SpatialNearest::from_hitbox(key, hitbox))
    }

    /// The other entries, the nearest to the entry first.
    fn iter_nearest_move_entry<'b, E>(&'b mut self, entry: &SpatialEntryOf<'_, K, E, H, T, N>) -> Self::IterNearestMove<'b, H>
    where
        S: 'b,
        V: 'b,
        H: 'b + Clone,
    {
        self.iter_nearest_move_with(SpatialNearest::from_entry(entry))
    }
    /// The other entry nearest to the entry.
    fn nearest_move_entry<'b, E>(&'b mut self, entry: &SpatialEntryOf<'_, K, E, H, T, N>) -> Option<SpatialEntryMove<'b, S, K, V, H, T, N>>
    where
        S: 'b,
        V: 'b,
        H: 'b + Clone,
    {
        self.nearest_move_with(SpatialNearest::from_entry(entry))
    }
}

/// The entries of a spatial structure moved out, the nearest to a target first (see [`ISpatialIterNearest`]).
pub trait ISpatialIntoIterNearest<K, V, H, T, const N: usize>: Sized
where
    K: SpatialKey,
    H: SpatialHitbox<T, N>,
    T: Number,
{
    type IntoIterNearest<Q>: Iterator<Item = SpatialEntry<K, V, H, T, N>>
    where
        H: Distance<Q, Output = T>;

    /// The entries of the search, the nearest first.
    fn into_iter_nearest_with<Q>(self, search: SpatialNearest<K, Q, T, N>) -> Self::IntoIterNearest<Q>
    where
        H: Distance<Q, Output = T>;
    /// The nearest entry of the search.
    fn into_nearest_with<Q>(self, search: SpatialNearest<K, Q, T, N>) -> Option<SpatialEntry<K, V, H, T, N>>
    where
        H: Distance<Q, Output = T>,
    {
        self.into_iter_nearest_with(search).next()
    }

    /// The entries, the nearest to the shape first.
    fn into_iter_nearest<Q>(self, target: Q) -> Self::IntoIterNearest<Q>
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
    fn into_iter_nearest_offset<Q>(self, target: Q, offset: T) -> Self::IntoIterNearest<Q>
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
    fn into_iter_nearest_key(self, key: K) -> Result<Self::IntoIterNearest<H>, Self>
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
    fn into_iter_nearest_entry<E>(self, entry: &SpatialEntryOf<'_, K, E, H, T, N>) -> Self::IntoIterNearest<H>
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Debug;

    /// A spatial structure for the tests: the key of an entry is its position, and a query checks every entry.
    #[derive(Clone)]
    struct World<V, T, const N: usize> {
        values: Vec<Option<V>>,
        hitboxes: Vec<Option<Rectangle<T, N>>>,
    }

    impl<V, T, const N: usize> World<V, T, N>
    where
        T: Number,
    {
        fn new(entries: impl IntoIterator<Item = (Rectangle<T, N>, V)>) -> Self {
            let (hitboxes, values) = entries.into_iter().map(|(hitbox, value)| (Some(hitbox), Some(value))).unzip();
            Self { values, hitboxes }
        }
        fn search<Q>(&self, search: &SpatialNearest<usize, Q, T, N>) -> SpatialNearestSearch<usize, T, N>
        where
            T: MinValue + MaxValue,
        {
            SpatialNearestSearch::new(search, self.hitboxes.iter().flatten().count(), None)
        }
    }

    /// The keys of the hitboxes overlapping the area (every hitbox for `None`).
    fn query<T: Number, const N: usize>(hitboxes: &[Option<Rectangle<T, N>>], area: Option<Rectangle<T, N>>) -> Vec<usize> {
        (0..hitboxes.len())
            .filter(|key| hitboxes[*key].is_some_and(|hitbox| area.is_none_or(|area| overlaps(&hitbox, &area))))
            .collect()
    }
    /// The distance from the entry to the target, and its bounding box.
    fn distance<T, Q, const N: usize>(hitboxes: &[Option<Rectangle<T, N>>], key: usize, target: &Q) -> Option<(T, Rectangle<T, N>)>
    where
        T: Number,
        Rectangle<T, N>: Distance<Q, Output = T>,
    {
        let hitbox = hitboxes.get(key).copied().flatten()?;
        Some((hitbox.distance_to(target), hitbox))
    }

    impl<V, T, const N: usize> ISpatialGetHitbox<usize, Rectangle<T, N>> for World<V, T, N>
    where
        T: Copy,
    {
        fn get_hitbox(&self, key: usize) -> Option<Rectangle<T, N>> {
            self.hitboxes.get(key).copied().flatten()
        }
    }

    struct Nearest<'b, V, T, Q, const N: usize> {
        world: &'b World<V, T, N>,
        search: SpatialNearestSearch<usize, T, N>,
        target: Q,
    }
    impl<'b, V, T, Q, const N: usize> Iterator for Nearest<'b, V, T, Q, N>
    where
        T: Number + MinValue + MaxValue,
        Rectangle<T, N>: SpatialHitbox<T, N> + Distance<Q, Output = T>,
    {
        type Item = SpatialEntryRef<'b, usize, V, Rectangle<T, N>, T, N>;

        fn next(&mut self) -> Option<Self::Item> {
            let (world, target) = (self.world, &self.target);
            let key = self.search.next(|area| query(&world.hitboxes, area), |key| distance(&world.hitboxes, key, target))?;
            Some(SpatialEntryOf::new(key, world.values[key].as_ref()?, world.hitboxes[key].as_ref()?))
        }
    }
    impl<V, T, const N: usize> ISpatialIterNearest<usize, V, Rectangle<T, N>, T, N> for World<V, T, N>
    where
        T: Number + MinValue + MaxValue,
        Rectangle<T, N>: SpatialHitbox<T, N>,
    {
        type IterNearest<'b, Q>
            = Nearest<'b, V, T, Q, N>
        where
            Self: 'b,
            V: 'b,
            Rectangle<T, N>: 'b + Distance<Q, Output = T>,
            Q: 'b;

        fn iter_nearest_with<'b, Q>(&'b self, search: SpatialNearest<usize, Q, T, N>) -> Self::IterNearest<'b, Q>
        where
            V: 'b,
            Rectangle<T, N>: 'b + Distance<Q, Output = T>,
            Q: 'b,
        {
            Nearest { world: self, search: self.search(&search), target: search.into_target() }
        }
    }

    struct NearestMut<'b, V, T, Q, const N: usize> {
        /// The values not given yet.
        values: Vec<Option<&'b mut V>>,
        hitboxes: &'b [Option<Rectangle<T, N>>],
        search: SpatialNearestSearch<usize, T, N>,
        target: Q,
    }
    impl<'b, V, T, Q, const N: usize> Iterator for NearestMut<'b, V, T, Q, N>
    where
        T: Number + MinValue + MaxValue,
        Rectangle<T, N>: SpatialHitbox<T, N> + Distance<Q, Output = T>,
    {
        type Item = SpatialEntryMut<'b, usize, V, Rectangle<T, N>, T, N>;

        fn next(&mut self) -> Option<Self::Item> {
            let (hitboxes, target) = (self.hitboxes, &self.target);
            let key = self.search.next(|area| query(hitboxes, area), |key| distance(hitboxes, key, target))?;
            Some(SpatialEntryOf::new(key, self.values[key].take()?, hitboxes[key].as_ref()?))
        }
    }
    impl<V, T, const N: usize> ISpatialIterNearestMut<usize, V, Rectangle<T, N>, T, N> for World<V, T, N>
    where
        T: Number + MinValue + MaxValue,
        Rectangle<T, N>: SpatialHitbox<T, N>,
    {
        type IterNearestMut<'b, Q>
            = NearestMut<'b, V, T, Q, N>
        where
            Self: 'b,
            V: 'b,
            Rectangle<T, N>: 'b + Distance<Q, Output = T>,
            Q: 'b;

        fn iter_nearest_mut_with<'b, Q>(&'b mut self, search: SpatialNearest<usize, Q, T, N>) -> Self::IterNearestMut<'b, Q>
        where
            V: 'b,
            Rectangle<T, N>: 'b + Distance<Q, Output = T>,
            Q: 'b,
        {
            let state = self.search(&search);
            NearestMut {
                values: self.values.iter_mut().map(Option::as_mut).collect(),
                hitboxes: &self.hitboxes,
                search: state,
                target: search.into_target(),
            }
        }
    }

    struct IntoNearest<V, T, Q, const N: usize> {
        world: World<V, T, N>,
        search: SpatialNearestSearch<usize, T, N>,
        target: Q,
    }
    impl<V, T, Q, const N: usize> Iterator for IntoNearest<V, T, Q, N>
    where
        T: Number + MinValue + MaxValue,
        Rectangle<T, N>: SpatialHitbox<T, N> + Distance<Q, Output = T>,
    {
        type Item = SpatialEntry<usize, V, Rectangle<T, N>, T, N>;

        fn next(&mut self) -> Option<Self::Item> {
            let (hitboxes, target) = (&self.world.hitboxes, &self.target);
            let key = self.search.next(|area| query(hitboxes, area), |key| distance(hitboxes, key, target))?;
            Some(SpatialEntry::new(key, self.world.values[key].take()?, self.world.hitboxes[key]?))
        }
    }
    impl<V, T, const N: usize> ISpatialIntoIterNearest<usize, V, Rectangle<T, N>, T, N> for World<V, T, N>
    where
        T: Number + MinValue + MaxValue,
        Rectangle<T, N>: SpatialHitbox<T, N>,
    {
        type IntoIterNearest<Q>
            = IntoNearest<V, T, Q, N>
        where
            Rectangle<T, N>: Distance<Q, Output = T>;

        fn into_iter_nearest_with<Q>(self, search: SpatialNearest<usize, Q, T, N>) -> Self::IntoIterNearest<Q>
        where
            Rectangle<T, N>: Distance<Q, Output = T>,
        {
            IntoNearest { search: self.search(&search), world: self, target: search.into_target() }
        }
    }

    /// Only type checked: no structure of the tests moves its entries.
    #[allow(dead_code)]
    fn nearest_move<S, W>(world: &mut W) -> Option<usize>
    where
        S: SpatialIndexMove<usize, f32, 2>,
        W: ISpatialIterNearestMove<S, usize, char, Rectangle<f32, 2>, f32, 2>,
    {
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
        T: Number + MinValue + MaxValue + Debug,
        Rectangle<T, 2>: SpatialHitbox<T, 2> + Distance<Q, Output = T>,
        Q: SpatialNearestTarget<T, 2> + Clone + Debug,
    {
        let distance = |hitbox: &Rectangle<T, 2>| hitbox.distance_to(&target);
        let mut expected: Vec<T> = world.hitboxes.iter().flatten().map(distance).filter(|d| *d >= offset).collect();
        expected.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let by_ref: Vec<T> = world.iter_nearest_offset(target.clone(), offset).map(|entry| distance(entry.hitbox())).collect();
        assert_eq!(by_ref, expected, "{target:?} {offset:?}");
        let nearest = world.nearest_offset(target.clone(), offset).map(|entry| distance(entry.hitbox()));
        assert_eq!(nearest, expected.first().copied(), "{target:?} {offset:?}");

        let by_mut: Vec<T> = world.clone().iter_nearest_mut_offset(target.clone(), offset).map(|entry| distance(entry.hitbox())).collect();
        assert_eq!(by_mut, expected, "{target:?} {offset:?}");
        let by_value: Vec<T> = world.clone().into_iter_nearest_offset(target.clone(), offset).map(|entry| distance(&entry.hitbox)).collect();
        assert_eq!(by_value, expected, "{target:?} {offset:?}");
    }

    /// Every shape, with the coordinates moved by `shift`.
    fn check_targets<T>(c: impl Fn(i32) -> T, shift: i32)
    where
        T: DistanceScalar + MinValue + MaxValue + Debug,
        DistanceEuclideOrManhattan: DistancePolicy<T>,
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
        let without: Vec<usize> = world.iter_nearest_with(SpatialNearest::new(origin).without(0)).map(|entry| entry.key()).collect();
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
        let mut search = world.search(&SpatialNearest::new(target)).with_view(view);
        let mut found = Vec::new();
        while let Some(key) = search.next(|area| query(&world.hitboxes, area), |key| distance(&world.hitboxes, key, &target)) {
            let hitbox = world.hitboxes[key].unwrap();
            assert!(overlaps(&hitbox, &view));
            found.push(hitbox.distance_to(&target));
        }
        let mut expected: Vec<i32> = world.hitboxes.iter().flatten().filter(|hitbox| overlaps(hitbox, &view)).map(|hitbox| hitbox.distance_to(&target)).collect();
        expected.sort();
        assert_eq!(found, expected);
    }
}

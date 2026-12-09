//! [`SpatialHashGridOf`]: cells of a fixed size, a constant ([`SpatialHashGrid`]), a value ([`SpatialHashGridRuntime`])
//! or a value adapting to the entities ([`SpatialHashGridAdaptive`]).
use super::*;
use std::collections::HashSet;

/// Splits the space in cells of the same size (in the unit of the coordinates) on each axis: a query only checks
/// the entities of the cells it touches. `Policy` gives the size of the cells, in the type of the coordinates (any integer or
/// float): a constant ([`SpatialHashGridPolicyConst`]), a value chosen at runtime ([`SpatialHashGridPolicyRuntime`]), or a value adapting to
/// the entities ([`SpatialHashGridPolicyAdaptive`]).
///
/// Good when the entities are about the size of a cell or smaller. An entity spanning more than
/// [`HashGridIndex::MAX_CELLS`] cells is not put in the cells but checked by every query.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct SpatialHashGridOf<Policy = SpatialHashGridPolicyConst>(PhantomData<Policy>);

/// A [`SpatialHashGridOf`] with cells of `CELL_SIZE`, a constant.
pub type SpatialHashGrid<const CELL_SIZE: usize = 16> = SpatialHashGridOf<SpatialHashGridPolicyConst<CELL_SIZE>>;
/// A [`SpatialHashGridOf`] with a size of the cells chosen at runtime ([`SpatialHashGridPolicyRuntimeOf`]): give it with
/// [`SpatialEntitiesOf::with_index`] (or change it with [`SpatialEntitiesOf::set_index`]), `16` by default.
pub type SpatialHashGridRuntime = SpatialHashGridOf<SpatialHashGridPolicyRuntime>;
/// A [`SpatialHashGridOf`] choosing the size of its cells itself ([`SpatialHashGridPolicyAdaptiveOf`]): smaller when the cells hold
/// too many entities, bigger when the entities span too many cells. Tried again every `EVERY` changes at least.
pub type SpatialHashGridAdaptive<const EVERY: usize = 4096 /*2^12*/> = SpatialHashGridOf<SpatialHashGridPolicyAdaptive<EVERY>>;

impl<Policy: SpatialHashGridPolicy> SpatialAcceleration for SpatialHashGridOf<Policy> {
    type Index<P, const N: usize>
        = HashGridIndex<P, N, Policy>
    where
        P: Number;
}

/// How the size of the cells of a [`SpatialHashGridOf`] is chosen: gives its value for each type of coordinates.
pub trait SpatialHashGridPolicy: Clone + Default + fmt::Debug {
    /// The size of the cells, for coordinates in `P`: stored in the [`HashGridIndex`].
    type Of<P>: SpatialHashGridPolicyOf<P>
    where
        P: Number;
}

/// The size of the cells of a [`HashGridIndex`], in `P`, the type of the coordinates.
pub trait SpatialHashGridPolicyOf<P>: Clone + Default + fmt::Debug {
    /// Positive (and finite for a float).
    fn cell_size(&self) -> P;

    /// `Some`: the index tries a size twice smaller and twice bigger every this many changes (an insertion, a removal,
    /// a move) or every as many changes as half the entities, the most, and keeps the best one with
    /// [`SpatialHashGridPolicyOf::set_cell_size`]. The index then keeps the rectangles of the entities, to be built again.
    ///
    /// `None` by default: the size never changes.
    fn adapt_every(&self) -> Option<usize> {
        None
    }
    /// The size chosen by the index. Only called when [`SpatialHashGridPolicyOf::adapt_every`] is `Some`.
    fn set_cell_size(&mut self, size: P) {
        let _ = size;
    }
}

/// Cells of `SIZE` (at least `1`), a constant: takes no memory. Converted to the type of the coordinates.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct SpatialHashGridPolicyConst<const SIZE: usize = 16>;

impl<const SIZE: usize> SpatialHashGridPolicy for SpatialHashGridPolicyConst<SIZE> {
    type Of<P>
        = Self
    where
        P: Number;
}
impl<P: Number, const SIZE: usize> SpatialHashGridPolicyOf<P> for SpatialHashGridPolicyConst<SIZE> {
    fn cell_size(&self) -> P {
        <P as CastFrom<usize>>::cast_from(Ord::max(SIZE, 1))
    }
}

/// Panics when the size is not positive (and finite for a float).
#[track_caller]
fn check_cell_size<P: Number>(size: P) -> P {
    assert!(size > P::ZERO && size.is_finite(), "the size of a cell must be positive and finite");
    size
}

/// Cells of a size chosen at runtime: a [`SpatialHashGridPolicyRuntimeOf`], in the type of the coordinates.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct SpatialHashGridPolicyRuntime;

impl SpatialHashGridPolicy for SpatialHashGridPolicyRuntime {
    type Of<P>
        = SpatialHashGridPolicyRuntimeOf<P>
    where
        P: Number;
}

/// The size of the cells chosen at runtime, in `P`, the type of the coordinates: `16` by default.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub struct SpatialHashGridPolicyRuntimeOf<P>(P);

impl<P: Number> SpatialHashGridPolicyRuntimeOf<P> {
    /// Panics when the size is not positive (and finite for a float).
    #[track_caller]
    pub fn new(size: P) -> Self {
        Self(check_cell_size(size))
    }
}
impl<P: Number> Default for SpatialHashGridPolicyRuntimeOf<P> {
    fn default() -> Self {
        Self(<P as CastFrom<usize>>::cast_from(16))
    }
}
impl<P: Number> SpatialHashGridPolicyOf<P> for SpatialHashGridPolicyRuntimeOf<P> {
    fn cell_size(&self) -> P {
        self.0
    }
}

/// Cells of a size chosen by the index itself, tried again every `EVERY` changes at least: an
/// [`SpatialHashGridPolicyAdaptiveOf`], in the type of the coordinates.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct SpatialHashGridPolicyAdaptive<const EVERY: usize = 256>;

impl<const EVERY: usize> SpatialHashGridPolicy for SpatialHashGridPolicyAdaptive<EVERY> {
    type Of<P>
        = SpatialHashGridPolicyAdaptiveOf<P, EVERY>
    where
        P: Number;
}

/// The size of the cells chosen by the index, in `P`, the type of the coordinates: starts at `16` by default.
///
/// Every `EVERY` changes (or as many changes as half the entities, the most), the index estimates the work of a query
/// the size of an entity with this size, a size twice smaller and twice bigger: the cells touched, times the
/// entities in a cell. Too many entities in a cell: smaller. The entities spanning too many cells: bigger.
/// Changed when another size is at least 10% better, then the index is built again.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub struct SpatialHashGridPolicyAdaptiveOf<P, const EVERY: usize = 256>(P);

impl<P: Number, const EVERY: usize> SpatialHashGridPolicyAdaptiveOf<P, EVERY> {
    /// Starts with this size. Panics when the size is not positive (and finite for a float).
    #[track_caller]
    pub fn new(size: P) -> Self {
        Self(check_cell_size(size))
    }
}
impl<P: Number, const EVERY: usize> Default for SpatialHashGridPolicyAdaptiveOf<P, EVERY> {
    fn default() -> Self {
        Self(<P as CastFrom<usize>>::cast_from(16))
    }
}
impl<P: Number, const EVERY: usize> SpatialHashGridPolicyOf<P> for SpatialHashGridPolicyAdaptiveOf<P, EVERY> {
    fn cell_size(&self) -> P {
        self.0
    }
    fn adapt_every(&self) -> Option<usize> {
        Some(Ord::max(EVERY, 1))
    }
    fn set_cell_size(&mut self, size: P) {
        self.0 = size;
    }
}

/// The [`SpatialIndex`] of [`SpatialHashGridOf`]: the slots of the entities touching each cell.
pub struct HashGridIndex<P: Number, const N: usize, Policy: SpatialHashGridPolicy = SpatialHashGridPolicyConst> {
    cell_size: Policy::Of<P>,
    cells: HashMap<VecI<N>, Vec<usize>>,
    /// The entities spanning too many cells.
    big: Vec<usize>,
    /// Only for an adaptive size ([`SpatialHashGridPolicyOf::adapt_every`]): the rectangle of each slot, to build the index again.
    rects: Vec<Option<Rectangle<P, N>>>,
    /// Only for an adaptive size: the number of entities, and of changes since the size was last tried.
    len: usize,
    changes: usize,
}

/// The cells touched by a rectangle, both ends included: `cell_of` of its start, and of its end.
type CellRange<const N: usize> = Rectangle<int, N>;

/// The number of cells, saturating. `0` when empty.
fn cell_count<const N: usize>(range: &CellRange<N>) -> u64 {
    (0..N)
        .map(|axis| if range.size[axis] < 0 { 0 } else { (range.size[axis] as u64).saturating_add(1) })
        .fold(1, u64::saturating_mul)
}

/// Every cell, the first axis first.
fn for_each_cell<const N: usize>(range: &CellRange<N>, mut f: impl FnMut(VecI<N>)) {
    let end = range.pos + range.size;
    // `RangeIter` is in `i64`: the cells, clamped by `LIMIT`, fit back in `int`.
    RangeIter::new(std::array::from_fn(|axis| range.pos[axis] as i64), std::array::from_fn(|axis| end[axis] as i64))
        .for_each(|cell: [i64; N]| f(Vector::from(cell.map(|c| c as int))));
}

/// `a` is better than `b` by at least 10%: costs as `(numerator, denominator)`.
fn clearly_better(a: (u128, u128), b: (u128, u128)) -> bool {
    a.0.saturating_mul(b.1).saturating_mul(10) < b.0.saturating_mul(a.1).saturating_mul(9)
}

impl<P, const N: usize, Policy> HashGridIndex<P, N, Policy>
where
    P: Number,
    Policy: SpatialHashGridPolicy,
{
    /// An entity touching more cells than this is checked by every query instead.
    pub const MAX_CELLS: u64 = 256;
    /// The cells are clamped from `-LIMIT` to `LIMIT`: the size of a [`CellRange`] can't overflow [`int`].
    const LIMIT: i64 = (int::MAX / 2) as i64;

    /// An empty index, with cells of this size.
    pub fn new(cell_size: Policy::Of<P>) -> Self {
        Self {
            cell_size,
            cells: HashMap::new(),
            big: Vec::new(),
            rects: Vec::new(),
            len: 0,
            changes: 0,
        }
    }

    /// The size of the cells, in the unit of the coordinates.
    pub fn cell_size(&self) -> P {
        self.cell_size.cell_size()
    }

    /// The cells holding at least one entity, in any order, with their number of entities: to debug or draw it.
    pub fn cells(&self) -> impl Iterator<Item = (VecI<N>, usize)> + '_ {
        self.cells.iter().map(|(cell, slots)| (*cell, slots.len()))
    }
    /// The rectangle of a cell, in the unit of the coordinates. Can overflow for a cell far away (a clamped one):
    /// to debug or draw it.
    pub fn cell_rect(&self, cell: VecI<N>) -> Rectangle<P, N> {
        let size = self.cell_size();
        Rectangle::new(Vector::from(std::array::from_fn(|axis| <P as CastFrom<i64>>::cast_from(cell[axis] as i64) * size)), Vector::splat(size))
    }
    /// The number of entities spanning more than [`Self::MAX_CELLS`] cells: checked by every query.
    pub fn big_len(&self) -> usize {
        self.big.len()
    }

    /// The cell containing the coordinate: `floor(value / cell_size)`, computed in `P`, clamped.
    #[cfg(test)]
    #[allow(unused)]
    pub(crate) fn cell_of(&self, value: P) -> int {
        Self::cell_of_with(value, self.cell_size())
    }

    /// The cell containing the coordinate, with cells of `size`: `floor(value / size)`, computed in `P`, clamped.
    ///
    /// Only needs to be monotonic (never decreasing): then the cells of two overlapping rectangles overlap too,
    /// so a query never misses an entity, even when a float is rounded or a cell is clamped.
    fn cell_of_with(value: P, size: P) -> int {
        // Rounded toward zero by the division for an integer, exact for a float.
        let quotient = value / size;

        // Clamped before the cast to `i64`, compared as a `f64`: an `u64` past `i64::MAX` would wrap. A NaN is
        // neither, and gives the cell `0`.
        let approx: f64 = quotient.cast_into();
        if approx >= Self::LIMIT as f64 {
            return Self::LIMIT as int;
        }
        if approx <= -Self::LIMIT as f64 {
            return -Self::LIMIT as int;
        }

        // Rounded toward zero: exact for an integer, truncated for a float.
        let cell: i64 = quotient.cast_into();
        let rounded = <P as CastFrom<i64>>::cast_from(cell);
        let down = if rounded == quotient {
            // An integer quotient: down when it was rounded up, for a negative integer that is not a multiple, or
            // for a float division rounded up to an integer. (`rounded * size` can't overflow: it is not further
            // from zero than `value`.)
            rounded * size > value
        } else {
            // A float with a fractional part: down when truncated up (negative).
            rounded > quotient
        };
        let cell = if down { cell - 1 } else { cell };
        // Inside `int` once clamped.
        Ord::clamp(cell, -Self::LIMIT, Self::LIMIT) as int
    }

    fn range_with(rect: &Rectangle<P, N>, size: P) -> CellRange<N> {
        let min = Vector::from(std::array::from_fn(|axis| Self::cell_of_with(rect.pos[axis], size)));
        let max = Vector::from(std::array::from_fn(|axis| Self::cell_of_with(rect.pos[axis] + rect.size[axis], size)));
        Rectangle::new(min, max - min)
    }

    fn range_of(&self, rect: &Rectangle<P, N>) -> CellRange<N> {
        Self::range_with(rect, self.cell_size())
    }

    fn insert_cells(&mut self, slot: usize, rect: Rectangle<P, N>) {
        let range = self.range_of(&rect);
        if cell_count(&range) > Self::MAX_CELLS {
            self.big.push(slot);
            return;
        }
        for_each_cell(&range, |cell| self.cells.entry(cell).or_default().push(slot));
    }

    fn remove_cells(&mut self, slot: usize, rect: Rectangle<P, N>) {
        let range = self.range_of(&rect);
        if cell_count(&range) > Self::MAX_CELLS {
            if let Some(i) = self.big.iter().position(|s| *s == slot) {
                self.big.swap_remove(i);
            }
            return;
        }
        for_each_cell(&range, |cell| {
            if let Some(slots) = self.cells.get_mut(&cell) {
                if let Some(i) = slots.iter().position(|s| *s == slot) {
                    slots.swap_remove(i);
                }
                if slots.is_empty() {
                    self.cells.remove(&cell);
                }
            }
        });
    }

    fn is_adaptive(&self) -> bool {
        self.cell_size.adapt_every().is_some()
    }

    /// Counts a change: the size is tried again after enough of them.
    fn changed(&mut self) {
        let Some(every) = self.cell_size.adapt_every() else {
            return;
        };
        self.changes += 1;
        // Half of the entities: while they are inserted, each time their number doubles.
        if self.changes >= Ord::max(every, self.len / 2) {
            self.adapt();
        }
    }

    /// The work of a query the size of an entity, with cells of `size`, as `(numerator, denominator)`: the cells it
    /// touches, times the entities in a cell (and the cell itself), plus the entities checked by every query.
    /// `None` without entities.
    pub(crate) fn cost_with(&self, size: P) -> Option<(u128, u128)> {
        let mut cells = HashSet::new();
        let (mut entries, mut small, mut big) = (0u128, 0u128, 0u128);
        for rect in self.rects.iter().flatten() {
            let range = Self::range_with(rect, size);
            let count = cell_count(&range);
            if count > Self::MAX_CELLS {
                big += 1;
                continue;
            }
            small += 1;
            entries += count as u128;
            for_each_cell(&range, |cell| {
                cells.insert(cell);
            });
        }
        if small == 0 {
            return (big > 0).then_some((big, 1));
        }
        let cells = cells.len() as u128;
        // (entries / small) cells touched, each with (entries / cells) entities, and itself.
        Some((entries * (entries + cells) + big * small * cells, small * cells))
    }

    /// Tries a size twice smaller and twice bigger, and builds the index again with the best one when it is clearly
    /// better. `true` when the size changed. Only for an adaptive size.
    pub(crate) fn adapt(&mut self) -> bool {
        self.changes = 0;
        let size = self.cell_size();
        let Some(current) = self.cost_with(size) else {
            return false;
        };
        let two = P::TWO;
        let smaller = size / two;
        let bigger = (size <= <P as MaxValue>::MAX / two).then(|| size * two);
        let mut best = (size, current);
        for candidate in [Some(smaller), bigger].into_iter().flatten() {
            // An integer size of `1` can't be smaller, a tiny float could round to the same size.
            if !(candidate > P::ZERO && candidate != size && candidate.is_finite()) {
                continue;
            }
            if let Some(cost) = self.cost_with(candidate)
                && clearly_better(cost, best.1)
            {
                best = (candidate, cost);
            }
        }
        if best.0 == size {
            return false;
        }
        self.cell_size.set_cell_size(best.0);
        self.cells.clear();
        self.big.clear();
        for slot in 0..self.rects.len() {
            if let Some(rect) = self.rects[slot] {
                self.insert_cells(slot, rect);
            }
        }
        true
    }

    /// Adapts the size until it stays the same, `steps` times at most. Only for an adaptive size.
    pub(crate) fn adapt_until_stable(&mut self, steps: usize) {
        for _ in 0..steps {
            if !self.adapt() {
                break;
            }
        }
    }

    /// The work of a query: the cells looked at, and the candidates given.
    pub(crate) fn query_work(&self, rect: Rectangle<P, N>) -> usize {
        let mut work = 0;
        self.query_with(rect, &mut |_| {}, &mut work);
        work
    }

    fn query_with(&self, rect: Rectangle<P, N>, candidate: &mut dyn FnMut(usize), work: &mut usize) {
        *work += self.big.len();
        for &slot in &self.big {
            candidate(slot);
        }
        let range = self.range_of(&rect);
        // A big query: going through the used cells is faster than through the queried ones.
        if cell_count(&range) > self.cells.len() as u64 {
            for (cell, slots) in &self.cells {
                *work += 1;
                if range.is_point_inside(*cell) {
                    *work += slots.len();
                    slots.iter().for_each(|&slot| candidate(slot));
                }
            }
        } else {
            for_each_cell(&range, |cell| {
                *work += 1;
                if let Some(slots) = self.cells.get(&cell) {
                    *work += slots.len();
                    slots.iter().for_each(|&slot| candidate(slot));
                }
            });
        }
    }
}

impl<P: Number, const N: usize, Policy: SpatialHashGridPolicy> Default for HashGridIndex<P, N, Policy> {
    fn default() -> Self {
        Self::new(Default::default())
    }
}
impl<P: Number, const N: usize, Policy: SpatialHashGridPolicy> Clone for HashGridIndex<P, N, Policy> {
    fn clone(&self) -> Self {
        Self {
            cell_size: self.cell_size.clone(),
            cells: self.cells.clone(),
            big: self.big.clone(),
            rects: self.rects.clone(),
            len: self.len,
            changes: self.changes,
        }
    }
}
impl<P: Number, const N: usize, Policy: SpatialHashGridPolicy> fmt::Debug for HashGridIndex<P, N, Policy> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HashGridIndex")
            .field("cell_size", &self.cell_size)
            .field("cells", &self.cells.len())
            .field("big", &self.big.len())
            .finish()
    }
}

impl<P, const N: usize, Policy> SpatialIndexInsert<usize, P, N> for HashGridIndex<P, N, Policy>
where
    P: Number,
    Policy: SpatialHashGridPolicy,
{
    fn insert<H>(&mut self, slot: usize, rect: H)
    where
        H: GetRectangle<P, N>,
    {
        let rect = rect.rect();
        if self.is_adaptive() {
            if self.rects.len() <= slot {
                self.rects.resize(slot + 1, None);
            }
            self.rects[slot] = Some(rect);
            self.len += 1;
        }
        self.insert_cells(slot, rect);
        self.changed();
    }
}
impl<P, const N: usize, Policy> SpatialIndexRemove<usize, P, N> for HashGridIndex<P, N, Policy>
where
    P: Number,
    Policy: SpatialHashGridPolicy,
{
    fn remove<H>(&mut self, slot: usize, rect: H)
    where
        H: GetRectangle<P, N>,
    {
        if self.is_adaptive() && self.rects.get_mut(slot).and_then(Option::take).is_some() {
            self.len -= 1;
        }
        self.remove_cells(slot, rect.rect());
        self.changed();
    }
}
impl<P, const N: usize, Policy> SpatialIndexMove<usize, P, N> for HashGridIndex<P, N, Policy>
where
    P: Number,
    Policy: SpatialHashGridPolicy,
{
    fn move_to<H>(&mut self, slot: usize, old: H, new: H)
    where
        H: GetRectangle<P, N>,
    {
        let (old, new) = (old.rect(), new.rect());
        if self.is_adaptive()
            && let Some(rect) = self.rects.get_mut(slot)
        {
            *rect = Some(new);
        }
        // Still in the same cells: nothing else to update.
        if self.range_of(&old) != self.range_of(&new) {
            self.remove_cells(slot, old);
            self.insert_cells(slot, new);
        }
        self.changed();
    }
}
impl<P, const N: usize, Policy> Clear for HashGridIndex<P, N, Policy>
where
    P: Number,
    Policy: SpatialHashGridPolicy,
{
    fn clear(&mut self) {
        // Keeps the size of the cells.
        self.cells.clear();
        self.big.clear();
        self.rects.clear();
        self.len = 0;
        self.changes = 0;
    }
}
impl<P, const N: usize, Policy> SpatialIndexQuery<usize, P, N> for HashGridIndex<P, N, Policy>
where
    P: Number,
    Policy: SpatialHashGridPolicy,
{
    fn query_intersect_rect_non_determinist<'a>(&'a self, rect: Rectangle<P, N>) -> impl Iterator<Item = usize> + 'a {
        let mut slots = Vec::new();
        self.query_with(rect, &mut |slot| slots.push(slot), &mut 0);
        slots.into_iter()
    }
}

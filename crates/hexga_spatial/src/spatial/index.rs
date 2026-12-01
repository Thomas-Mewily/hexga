use super::*;

/// Chooses how a [`SpatialOf`] finds the entities in a rectangle: a zero sized marker, with its [`SpatialIndex`].
pub trait SpatialAcceleration {
    type Index<P, const N: usize>: SpatialIndex<P, N>
    where
        P: SpatialScalar;
}

/// The acceleration structure of a [`SpatialOf`]. It only knows the entities by their slot in the [`GenVec`] and their rectangle.
///
/// [`SpatialIndex::query`] can give too many candidates, and the same one many times:
/// the [`SpatialOf`] removes the duplicates and checks the overlap.
pub trait SpatialIndex<P, const N: usize>: Default + Clone {
    fn insert(&mut self, slot: usize, rect: Rectangle<P, N>);
    /// `rect` is the rectangle of the entity: the one given when inserting or moving it.
    fn remove(&mut self, slot: usize, rect: Rectangle<P, N>);
    /// The entity moved (or was resized) from `old` to `new`.
    fn moved(&mut self, slot: usize, old: Rectangle<P, N>, new: Rectangle<P, N>) {
        self.remove(slot, old);
        self.insert(slot, new);
    }
    fn clear(&mut self);
    /// Gives the slot of every entity that can overlap `rect` (touching it included).
    fn query(&self, rect: Rectangle<P, N>, candidate: &mut dyn FnMut(usize));
}

/// No acceleration: a query checks every entity. Fine for a few entities.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct SpatialLinear;

impl SpatialAcceleration for SpatialLinear {
    type Index<P, const N: usize>
        = LinearIndex
    where
        P: SpatialScalar;
}

/// The [`SpatialIndex`] of [`SpatialLinear`]: the slots in use.
#[derive(Clone, Default, PartialEq, Eq, Hash, Debug)]
pub struct LinearIndex {
    used: Vec<bool>,
}

impl<P, const N: usize> SpatialIndex<P, N> for LinearIndex {
    fn insert(&mut self, slot: usize, _: Rectangle<P, N>) {
        if slot >= self.used.len() {
            self.used.resize(slot + 1, false);
        }
        self.used[slot] = true;
    }
    fn remove(&mut self, slot: usize, _: Rectangle<P, N>) {
        if let Some(used) = self.used.get_mut(slot) {
            *used = false;
        }
    }
    fn moved(&mut self, _: usize, _: Rectangle<P, N>, _: Rectangle<P, N>) {}
    fn clear(&mut self) {
        self.used.clear();
    }
    fn query(&self, _: Rectangle<P, N>, candidate: &mut dyn FnMut(usize)) {
        for (slot, _) in self.used.iter().enumerate().filter(|(_, used)| **used) {
            candidate(slot);
        }
    }
}

/// Splits the space in cells of `CELL_SIZE` (in the unit of the coordinates) on each axis: a query only checks the entities of the cells it touches.
///
/// Good when the entities are about the size of a cell or smaller. An entity spanning more than [`HashGridIndex::MAX_CELLS`] cells
/// is not put in the cells but checked by every query.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct SpatialHashGrid<const CELL_SIZE: usize = 16>;

impl<const CELL_SIZE: usize> SpatialAcceleration for SpatialHashGrid<CELL_SIZE> {
    type Index<P, const N: usize>
        = HashGridIndex<P, N, CELL_SIZE>
    where
        P: SpatialScalar;
}

/// The [`SpatialIndex`] of [`SpatialHashGrid`]: the slots of the entities touching each cell.
pub struct HashGridIndex<P, const N: usize, const CELL_SIZE: usize> {
    cells: HashMap<[i64; N], Vec<usize>>,
    /// The entities spanning too many cells.
    big: Vec<usize>,
    marker: PhantomData<P>,
}

/// The cells touched by a rectangle: from `min` to `max`, both included.
#[derive(Clone, Copy, PartialEq, Eq)]
struct CellRange<const N: usize> {
    min: [i64; N],
    max: [i64; N],
}

impl<const N: usize> CellRange<N> {
    /// Saturating.
    fn count(&self) -> u64 {
        range_count(self.min, self.max)
    }
    fn contains(&self, cell: &[i64; N]) -> bool {
        range_contains(&self.min, &self.max, cell)
    }
    /// Every cell, the first axis first.
    fn for_each(&self, f: impl FnMut([i64; N])) {
        RangeIter::new(self.min, self.max).for_each(f);
    }
}

impl<P, const N: usize, const CELL_SIZE: usize> HashGridIndex<P, N, CELL_SIZE>
where
    P: SpatialScalar,
{
    /// An entity touching more cells than this is checked by every query instead.
    pub const MAX_CELLS: u64 = 256;

    /// The cell containing the coordinate: `floor(value / CELL_SIZE)`, for a float or an integer.
    ///
    /// Only needs to be monotonic (never decreasing): then the cells of two overlapping rectangles overlap too,
    /// so a query never misses an entity, even when a float is rounded.
    pub(crate) fn cell_of(value: P) -> i64 {
        let size = Ord::max(CELL_SIZE, 1) as i64;
        if P::PRIMITIVE_TYPE.is_float() {
            let value: f64 = value.cast_into();
            // Saturates out of the `i64` range, and stays monotonic.
            (value / size as f64).floor() as i64
        } else {
            let value: i64 = value.cast_into();
            value.div_euclid(size)
        }
    }

    fn range_of(rect: &Rectangle<P, N>) -> CellRange<N> {
        CellRange {
            min: std::array::from_fn(|axis| Self::cell_of(rect.pos[axis])),
            max: std::array::from_fn(|axis| Self::cell_of(rect.pos[axis] + rect.size[axis])),
        }
    }
}

impl<P, const N: usize, const CELL_SIZE: usize> Default for HashGridIndex<P, N, CELL_SIZE> {
    fn default() -> Self {
        Self {
            cells: HashMap::new(),
            big: Vec::new(),
            marker: PhantomData,
        }
    }
}
impl<P, const N: usize, const CELL_SIZE: usize> Clone for HashGridIndex<P, N, CELL_SIZE> {
    fn clone(&self) -> Self {
        Self {
            cells: self.cells.clone(),
            big: self.big.clone(),
            marker: PhantomData,
        }
    }
}
impl<P, const N: usize, const CELL_SIZE: usize> fmt::Debug for HashGridIndex<P, N, CELL_SIZE> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HashGridIndex").field("cells", &self.cells.len()).field("big", &self.big.len()).finish()
    }
}

impl<P, const N: usize, const CELL_SIZE: usize> SpatialIndex<P, N> for HashGridIndex<P, N, CELL_SIZE>
where
    P: SpatialScalar,
{
    fn insert(&mut self, slot: usize, rect: Rectangle<P, N>) {
        let range = Self::range_of(&rect);
        if range.count() > Self::MAX_CELLS {
            self.big.push(slot);
            return;
        }
        range.for_each(|cell| self.cells.entry(cell).or_default().push(slot));
    }

    fn remove(&mut self, slot: usize, rect: Rectangle<P, N>) {
        let range = Self::range_of(&rect);
        if range.count() > Self::MAX_CELLS {
            if let Some(i) = self.big.iter().position(|s| *s == slot) {
                self.big.swap_remove(i);
            }
            return;
        }
        range.for_each(|cell| {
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

    fn moved(&mut self, slot: usize, old: Rectangle<P, N>, new: Rectangle<P, N>) {
        // Still in the same cells: nothing to update.
        if Self::range_of(&old) == Self::range_of(&new) {
            return;
        }
        self.remove(slot, old);
        self.insert(slot, new);
    }

    fn clear(&mut self) {
        self.cells.clear();
        self.big.clear();
    }

    fn query(&self, rect: Rectangle<P, N>, candidate: &mut dyn FnMut(usize)) {
        for &slot in &self.big {
            candidate(slot);
        }
        let range = Self::range_of(&rect);
        // A big query: going through the used cells is faster than through the queried ones.
        if range.count() > self.cells.len() as u64 {
            for (cell, slots) in &self.cells {
                if range.contains(cell) {
                    slots.iter().for_each(|&slot| candidate(slot));
                }
            }
        } else {
            range.for_each(|cell| {
                if let Some(slots) = self.cells.get(&cell) {
                    slots.iter().for_each(|&slot| candidate(slot));
                }
            });
        }
    }
}

//! [`InfiniteStorageChunk`]: square chunks of cells, created when a value is stored in them.
use super::*;

/// Stores the values in square chunks of `SIZE` cells per side (`SIZE^N` cells), created when a value is stored
/// in them and removed when they are empty: good for values close to each other (a tile map...), anywhere.
///
/// Every chunk takes the memory of `SIZE^N` cells (`Option<T>`), so keep `SIZE` small in 3D or more.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct InfiniteStorageChunk<const SIZE: usize = 16>;

impl<const SIZE: usize> InfiniteStorage for InfiniteStorageChunk<SIZE> {
    type Store<T, Idx, const N: usize>
        = ChunkStore<T, Idx, N, SIZE>
    where
        Idx: InfiniteGridIdx;
}

/// The [`InfiniteStore`] of [`InfiniteStorageChunk`]: the cells of every chunk in one vector.
#[derive(Clone)]
pub struct ChunkStore<T, Idx, const N: usize, const SIZE: usize> {
    /// The number of each chunk (its place in `cells`), by chunk coordinates.
    numbers: HashMap<[i64; N], usize>,
    /// The coordinates of each chunk, by number. `None` for a free number.
    keys: Vec<Option<[i64; N]>>,
    /// The number of values of each chunk, by number.
    counts: Vec<usize>,
    /// The cells of the chunk `n` are `cells[n * CELLS..(n + 1) * CELLS]`, the first axis first.
    cells: Vec<Option<T>>,
    /// The numbers of the removed chunks, reused first: their cells are empty.
    free: Vec<usize>,
    len: usize,
    marker: PhantomData<Idx>,
}

impl<T, Idx, const N: usize, const SIZE: usize> Default for ChunkStore<T, Idx, N, SIZE> {
    fn default() -> Self {
        Self {
            numbers: HashMap::new(),
            keys: Vec::new(),
            counts: Vec::new(),
            cells: Vec::new(),
            free: Vec::new(),
            len: 0,
            marker: PhantomData,
        }
    }
}

impl<T, Idx, const N: usize, const SIZE: usize> ChunkStore<T, Idx, N, SIZE>
where
    Idx: InfiniteGridIdx,
{
    /// The side of a chunk.
    const SIDE: i64 = if SIZE == 0 { 1 } else { SIZE as i64 };
    /// The number of cells of a chunk: `SIZE^N`.
    pub const CELLS: usize = {
        let mut cells: usize = 1;
        let mut axis = 0;
        while axis < N {
            cells *= Self::SIDE as usize;
            axis += 1;
        }
        cells
    };

    /// The chunk of a position, and the place of its cell in the chunk.
    fn locate(pos: [i64; N]) -> ([i64; N], usize) {
        let mut chunk = [0; N];
        let mut cell = 0;
        let mut stride = 1;
        for axis in 0..N {
            chunk[axis] = pos[axis].div_euclid(Self::SIDE);
            cell += pos[axis].rem_euclid(Self::SIDE) as usize * stride;
            stride *= Self::SIDE as usize;
        }
        (chunk, cell)
    }
    /// The position of a cell of a chunk.
    fn position(chunk: [i64; N], mut cell: usize) -> [i64; N] {
        let side = Self::SIDE as usize;
        std::array::from_fn(|axis| {
            let offset = cell % side;
            cell /= side;
            chunk[axis] * Self::SIDE + offset as i64
        })
    }

    fn cells_of(&self, number: usize) -> &[Option<T>] {
        &self.cells[number * Self::CELLS..(number + 1) * Self::CELLS]
    }

    /// The number of the chunk, created when missing.
    fn number_or_create(&mut self, chunk: [i64; N]) -> usize {
        if let Some(&number) = self.numbers.get(&chunk) {
            return number;
        }
        let number = match self.free.pop() {
            Some(number) => number,
            None => {
                self.keys.push(None);
                self.counts.push(0);
                self.cells.resize_with(self.cells.len() + Self::CELLS, || None);
                self.keys.len() - 1
            }
        };
        self.keys[number] = Some(chunk);
        self.numbers.insert(chunk, number);
        number
    }

    /// The chunks with a cell from `min` to `max` (both included), with their number.
    fn chunks_in(&self, min: [i64; N], max: [i64; N]) -> impl Iterator<Item = ([i64; N], usize)> + '_ {
        let (chunk_min, chunk_max) = (Self::locate(min).0, Self::locate(max).0);
        if range_count(chunk_min, chunk_max) <= self.numbers.len() as u64 {
            // Fewer chunks in the range than chunks: looks each one up.
            Either::Left(RangeIter::new(chunk_min, chunk_max).filter_map(move |chunk| Some((chunk, *self.numbers.get(&chunk)?))))
        } else {
            Either::Right(
                self.numbers
                    .iter()
                    .filter(move |(chunk, _)| range_contains(&chunk_min, &chunk_max, chunk))
                    .map(|(chunk, number)| (*chunk, *number)),
            )
        }
    }

    /// The first and the last position of the rectangle, or an empty range.
    fn range_of(rect: Rectangle<Idx, N>) -> ([i64; N], [i64; N]) {
        rect_to_range(rect).unwrap_or(([0; N], [-1; N]))
    }

    /// The position of the cell at `index` in `cells`, a cell with a value: its chunk is used.
    fn cell_position(keys: &[Option<[i64; N]>], index: usize) -> Vector<Idx, N> {
        let chunk = keys[index / Self::CELLS].expect("a chunk with a value is used");
        pos_from_i64(Self::position(chunk, index % Self::CELLS))
    }
}

/// The values of a [`ChunkStore`] with their position: [`InfiniteStoreRef::iter`].
pub struct ChunkIter<'a, T, Idx, const N: usize, const SIZE: usize> {
    cells: std::iter::Enumerate<std::slice::Iter<'a, Option<T>>>,
    keys: &'a [Option<[i64; N]>],
    marker: PhantomData<Idx>,
}
impl<'a, T, Idx, const N: usize, const SIZE: usize> Iterator for ChunkIter<'a, T, Idx, N, SIZE>
where
    Idx: InfiniteGridIdx,
{
    type Item = (Vector<Idx, N>, &'a T);
    fn next(&mut self) -> Option<Self::Item> {
        let keys = self.keys;
        self.cells.find_map(|(index, value)| {
            let value = value.as_ref()?;
            Some((ChunkStore::<T, Idx, N, SIZE>::cell_position(keys, index), value))
        })
    }
}

/// The values of a [`ChunkStore`] with their position: [`InfiniteStoreMut::iter_mut`].
pub struct ChunkIterMut<'a, T, Idx, const N: usize, const SIZE: usize> {
    cells: std::iter::Enumerate<std::slice::IterMut<'a, Option<T>>>,
    keys: &'a [Option<[i64; N]>],
    marker: PhantomData<Idx>,
}
impl<'a, T, Idx, const N: usize, const SIZE: usize> Iterator for ChunkIterMut<'a, T, Idx, N, SIZE>
where
    Idx: InfiniteGridIdx,
{
    type Item = (Vector<Idx, N>, &'a mut T);
    fn next(&mut self) -> Option<Self::Item> {
        let keys = self.keys;
        self.cells.find_map(|(index, value)| {
            let value = value.as_mut()?;
            Some((ChunkStore::<T, Idx, N, SIZE>::cell_position(keys, index), value))
        })
    }
}

/// The values of a [`ChunkStore`] with their position: its [`IntoIterator`].
pub struct ChunkIntoIter<T, Idx, const N: usize, const SIZE: usize> {
    cells: std::iter::Enumerate<<Vec<Option<T>> as IntoIterator>::IntoIter>,
    keys: Vec<Option<[i64; N]>>,
    marker: PhantomData<Idx>,
}
impl<T, Idx, const N: usize, const SIZE: usize> Iterator for ChunkIntoIter<T, Idx, N, SIZE>
where
    Idx: InfiniteGridIdx,
{
    type Item = (Vector<Idx, N>, T);
    fn next(&mut self) -> Option<Self::Item> {
        let keys = &self.keys;
        self.cells.find_map(|(index, value)| {
            let value = value?;
            Some((ChunkStore::<T, Idx, N, SIZE>::cell_position(keys, index), value))
        })
    }
}

impl<T, Idx, const N: usize, const SIZE: usize> ChunkStore<T, Idx, N, SIZE>
where
    Idx: InfiniteGridIdx,
{
    /// The index in `cells` of a position, when its chunk exists.
    fn cell_index(&self, pos: Vector<Idx, N>) -> Option<usize> {
        let (chunk, cell) = Self::locate(pos_to_i64(pos));
        let number = *self.numbers.get(&chunk)?;
        Some(number * Self::CELLS + cell)
    }
}

impl<T, Idx, const N: usize, const SIZE: usize> CollectionIndex<Vector<Idx, N>> for ChunkStore<T, Idx, N, SIZE>
where
    Idx: InfiniteGridIdx,
{
    type Output = T;
    type Ref<'a>
        = &'a T
    where
        Self: 'a,
        Self::Output: 'a;
}
impl<T, Idx, const N: usize, const SIZE: usize> CollectionIndexMut<Vector<Idx, N>> for ChunkStore<T, Idx, N, SIZE>
where
    Idx: InfiniteGridIdx,
{
    type RefMut<'a>
        = &'a mut T
    where
        Self: 'a,
        Self::Output: 'a;
}
impl<T, Idx, const N: usize, const SIZE: usize> Length for ChunkStore<T, Idx, N, SIZE> {
    fn len(&self) -> usize {
        self.len
    }
}
impl<T, Idx, const N: usize, const SIZE: usize> Get<Vector<Idx, N>> for ChunkStore<T, Idx, N, SIZE>
where
    Idx: InfiniteGridIdx,
{
    fn get<'a>(&'a self, pos: Vector<Idx, N>) -> Option<Self::Ref<'a>>
    where
        T: 'a,
    {
        self.cells[self.cell_index(pos)?].as_ref()
    }
}
impl<T, Idx, const N: usize, const SIZE: usize> GetMut<Vector<Idx, N>> for ChunkStore<T, Idx, N, SIZE>
where
    Idx: InfiniteGridIdx,
{
    fn get_mut<'a>(&'a mut self, pos: Vector<Idx, N>) -> Option<Self::RefMut<'a>>
    where
        T: 'a,
    {
        let index = self.cell_index(pos)?;
        self.cells[index].as_mut()
    }
}
impl<T, Idx, const N: usize, const SIZE: usize> GetManyMut<Vector<Idx, N>> for ChunkStore<T, Idx, N, SIZE>
where
    Idx: InfiniteGridIdx,
{
    fn try_get_many_mut<'a, const K: usize>(&'a mut self, positions: [Vector<Idx, N>; K]) -> Result<[Self::RefMut<'a>; K], ManyMutError>
    where
        T: 'a,
    {
        let mut indices = [0; K];
        for (index, pos) in indices.iter_mut().zip(positions) {
            *index = self.cell_index(pos).ok_or(ManyMutError::IndexOutOfBounds)?;
        }
        let cells = self.cells.get_disjoint_mut(indices)?;
        if cells.iter().any(|cell| cell.is_none()) {
            return Err(ManyMutError::IndexOutOfBounds);
        }
        Ok(cells.map(|cell| cell.as_mut().unwrap()))
    }
}
impl<T, Idx, const N: usize, const SIZE: usize> Insert<Vector<Idx, N>, T> for ChunkStore<T, Idx, N, SIZE>
where
    Idx: InfiniteGridIdx,
{
    fn insert(&mut self, pos: Vector<Idx, N>, value: T) -> Option<T> {
        let (chunk, cell) = Self::locate(pos_to_i64(pos));
        let number = self.number_or_create(chunk);
        let previous = self.cells[number * Self::CELLS + cell].replace(value);
        if previous.is_none() {
            self.counts[number] += 1;
            self.len += 1;
        }
        previous
    }
}
/// Never fails.
impl<T, Idx, const N: usize, const SIZE: usize> TryInsert<Vector<Idx, N>, T> for ChunkStore<T, Idx, N, SIZE>
where
    Idx: InfiniteGridIdx,
{
    type Error = T;
    fn try_insert(&mut self, pos: Vector<Idx, N>, value: T) -> Result<Option<T>, T> {
        Ok(self.insert(pos, value))
    }
}
impl<T, Idx, const N: usize, const SIZE: usize> Remove<Vector<Idx, N>> for ChunkStore<T, Idx, N, SIZE>
where
    Idx: InfiniteGridIdx,
{
    type Output = T;
    fn remove(&mut self, pos: Vector<Idx, N>) -> Option<T> {
        let (chunk, cell) = Self::locate(pos_to_i64(pos));
        let number = *self.numbers.get(&chunk)?;
        let value = self.cells[number * Self::CELLS + cell].take()?;
        self.len -= 1;
        self.counts[number] -= 1;
        if self.counts[number] == 0 {
            // Empty: its number is reused by the next chunk.
            self.numbers.remove(&chunk);
            self.keys[number] = None;
            self.free.push(number);
        }
        Some(value)
    }
}
impl<T, Idx, const N: usize, const SIZE: usize> Clear for ChunkStore<T, Idx, N, SIZE> {
    fn clear(&mut self) {
        self.numbers.clear();
        self.keys.clear();
        self.counts.clear();
        self.cells.clear();
        self.free.clear();
        self.len = 0;
    }
}
impl<T, Idx, const N: usize, const SIZE: usize> IntoIterator for ChunkStore<T, Idx, N, SIZE>
where
    Idx: InfiniteGridIdx,
{
    type Item = (Vector<Idx, N>, T);
    type IntoIter = ChunkIntoIter<T, Idx, N, SIZE>;

    fn into_iter(self) -> Self::IntoIter {
        ChunkIntoIter {
            cells: self.cells.into_iter().enumerate(),
            keys: self.keys,
            marker: PhantomData,
        }
    }
}

impl<T, Idx, const N: usize, const SIZE: usize> InfiniteStoreRef<T, Idx, N> for ChunkStore<T, Idx, N, SIZE>
where
    Idx: InfiniteGridIdx,
{
    type Iter<'a>
        = ChunkIter<'a, T, Idx, N, SIZE>
    where
        Self: 'a,
        T: 'a;

    fn to_ref<'a>(value: StoreRef<'a, Self, Idx, N>) -> &'a T
    where
        Self: 'a,
    {
        value
    }

    fn iter<'a>(&'a self) -> Self::Iter<'a>
    where
        T: 'a,
    {
        ChunkIter {
            cells: self.cells.iter().enumerate(),
            keys: &self.keys,
            marker: PhantomData,
        }
    }
    fn query<'a>(&'a self, rect: Rectangle<Idx, N>) -> impl Iterator<Item = (Vector<Idx, N>, &'a T)>
    where
        T: 'a,
    {
        let (min, max) = Self::range_of(rect);
        self.chunks_in(min, max).flat_map(move |(chunk, number)| {
            self.cells_of(number).iter().enumerate().filter_map(move |(cell, value)| {
                let value = value.as_ref()?;
                let pos = Self::position(chunk, cell);
                if !range_contains(&min, &max, &pos) {
                    return None;
                }
                Some((pos_from_i64(pos), value))
            })
        })
    }
}

impl<T, Idx, const N: usize, const SIZE: usize> InfiniteStoreMut<T, Idx, N> for ChunkStore<T, Idx, N, SIZE>
where
    Idx: InfiniteGridIdx,
{
    type IterMut<'a>
        = ChunkIterMut<'a, T, Idx, N, SIZE>
    where
        Self: 'a,
        T: 'a;

    fn to_mut<'a>(value: StoreRefMut<'a, Self, Idx, N>) -> &'a mut T
    where
        Self: 'a,
    {
        value
    }

    fn iter_mut<'a>(&'a mut self) -> Self::IterMut<'a>
    where
        T: 'a,
    {
        ChunkIterMut {
            cells: self.cells.iter_mut().enumerate(),
            keys: &self.keys,
            marker: PhantomData,
        }
    }
    fn query_mut<'a>(&'a mut self, rect: Rectangle<Idx, N>) -> impl Iterator<Item = (Vector<Idx, N>, &'a mut T)>
    where
        T: 'a,
    {
        let (min, max) = Self::range_of(rect);
        let (chunk_min, chunk_max) = (Self::locate(min).0, Self::locate(max).0);
        self.cells
            .chunks_mut(Self::CELLS)
            .zip(&self.keys)
            .filter_map(move |(cells, chunk)| {
                let chunk = (*chunk)?;
                if !range_contains(&chunk_min, &chunk_max, &chunk) {
                    return None;
                }
                Some((chunk, cells))
            })
            .flat_map(move |(chunk, cells)| {
                cells.iter_mut().enumerate().filter_map(move |(cell, value)| {
                    let value = value.as_mut()?;
                    let pos = Self::position(chunk, cell);
                    if !range_contains(&min, &max, &pos) {
                        return None;
                    }
                    Some((pos_from_i64(pos), value))
                })
            })
    }
}

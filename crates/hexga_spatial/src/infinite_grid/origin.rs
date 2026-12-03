//! [`InfiniteStorageSpanningFromOrigin`]: one vector growing from the origin, shell after shell.
use super::*;

/// Stores the values in one vector growing from the origin, shell after shell (see [`BijectionShell`]):
/// storing a value at a distance `r` from the origin stores `(2r + 1)^N` cells.
///
/// Only good for values packed around the origin: prefer [`InfiniteStorageChunk`].
/// A position too far from the origin can't be stored (its index doesn't fit in a `usize`).
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct InfiniteStorageSpanningFromOrigin;

impl InfiniteStorage for InfiniteStorageSpanningFromOrigin {
    type Store<T, Idx, const N: usize>
        = OriginStore<T, Idx, N>
    where
        Idx: InfiniteGridIdx;
}

/// The [`InfiniteStore`] of [`InfiniteStorageSpanningFromOrigin`]: the cells in a [`BijectiveCollection`].
pub struct OriginStore<T, Idx, const N: usize> {
    cells: BijectiveCollection<Vec<Option<T>>, BijectionShell<Idx, N>>,
    len: usize,
}

impl<T, Idx, const N: usize> Default for OriginStore<T, Idx, N> {
    fn default() -> Self {
        Self {
            cells: BijectiveCollection::new(Vec::new(), ()),
            len: 0,
        }
    }
}
impl<T, Idx, const N: usize> Clone for OriginStore<T, Idx, N>
where
    T: Clone,
{
    fn clone(&self) -> Self {
        Self {
            cells: BijectiveCollection::new(self.cells.values().clone(), ()),
            len: self.len,
        }
    }
}

impl<T, Idx, const N: usize> OriginStore<T, Idx, N>
where
    Idx: InfiniteGridIdx,
{
    fn position(index: usize) -> Option<Vector<Idx, N>> {
        BijectionShell::<Idx, N>::to_source(&(), index)
    }
}

impl<T, Idx, const N: usize> CollectionIndex<Vector<Idx, N>> for OriginStore<T, Idx, N>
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
impl<T, Idx, const N: usize> CollectionIndexMut<Vector<Idx, N>> for OriginStore<T, Idx, N>
where
    Idx: InfiniteGridIdx,
{
    type RefMut<'a>
        = &'a mut T
    where
        Self: 'a,
        Self::Output: 'a;
}
impl<T, Idx, const N: usize> Length for OriginStore<T, Idx, N> {
    fn len(&self) -> usize {
        self.len
    }
}
impl<T, Idx, const N: usize> Get<Vector<Idx, N>> for OriginStore<T, Idx, N>
where
    Idx: InfiniteGridIdx,
{
    fn get<'a>(&'a self, pos: Vector<Idx, N>) -> Option<Self::Ref<'a>>
    where
        T: 'a,
    {
        let index = self.cells.to_target(pos)?;
        self.cells.values().as_slice().get(index)?.as_ref()
    }
}
impl<T, Idx, const N: usize> GetMut<Vector<Idx, N>> for OriginStore<T, Idx, N>
where
    Idx: InfiniteGridIdx,
{
    fn get_mut<'a>(&'a mut self, pos: Vector<Idx, N>) -> Option<Self::RefMut<'a>>
    where
        T: 'a,
    {
        let index = self.cells.to_target(pos)?;
        self.cells.values_mut().as_mut_slice().get_mut(index)?.as_mut()
    }
}
impl<T, Idx, const N: usize> GetManyMut<Vector<Idx, N>> for OriginStore<T, Idx, N>
where
    Idx: InfiniteGridIdx,
{
    fn try_get_many_mut<'a, const K: usize>(&'a mut self, positions: [Vector<Idx, N>; K]) -> Result<[Self::RefMut<'a>; K], ManyMutError>
    where
        T: 'a,
    {
        let mut indices = [0; K];
        for (index, pos) in indices.iter_mut().zip(positions) {
            *index = self.cells.to_target(pos).ok_or(ManyMutError::IndexOutOfBounds)?;
        }
        let cells = self.cells.values_mut().get_disjoint_mut(indices)?;
        if cells.iter().any(|cell| cell.is_none()) {
            return Err(ManyMutError::IndexOutOfBounds);
        }
        Ok(cells.map(|cell| cell.as_mut().unwrap()))
    }
}
/// Drops the value and returns `None` when the position is too far from the origin (see [`TryInsert`]).
impl<T, Idx, const N: usize> Insert<Vector<Idx, N>, T> for OriginStore<T, Idx, N>
where
    Idx: InfiniteGridIdx,
{
    fn insert(&mut self, pos: Vector<Idx, N>, value: T) -> Option<T> {
        self.try_insert(pos, value).ok().flatten()
    }
}
/// `Err(value)` when the position is too far from the origin: its index doesn't fit in a `usize`.
impl<T, Idx, const N: usize> TryInsert<Vector<Idx, N>, T> for OriginStore<T, Idx, N>
where
    Idx: InfiniteGridIdx,
{
    type Error = T;
    fn try_insert(&mut self, pos: Vector<Idx, N>, value: T) -> Result<Option<T>, T> {
        let Some(cell) = self.cells.get_mut_or_grow_with(pos, || None) else {
            return Err(value);
        };
        let previous = cell.replace(value);
        if previous.is_none() {
            self.len += 1;
        }
        Ok(previous)
    }
}
impl<T, Idx, const N: usize> Remove<Vector<Idx, N>> for OriginStore<T, Idx, N>
where
    Idx: InfiniteGridIdx,
{
    type Output = T;
    fn remove(&mut self, pos: Vector<Idx, N>) -> Option<T> {
        let index = self.cells.to_target(pos)?;
        let cells = self.cells.values_mut();
        let value = cells.as_mut_slice().get_mut(index)?.take()?;
        self.len -= 1;
        // The empty cells at the end are not needed anymore.
        let used = cells.iter().rposition(Option::is_some).map_or(0, |last| last + 1);
        cells.truncate(used);
        Some(value)
    }
}
impl<T, Idx, const N: usize> Clear for OriginStore<T, Idx, N> {
    fn clear(&mut self) {
        self.cells.values_mut().clear();
        self.len = 0;
    }
}
impl<T, Idx, const N: usize> IntoIterator for OriginStore<T, Idx, N>
where
    Idx: InfiniteGridIdx,
{
    type Item = (Vector<Idx, N>, T);
    type IntoIter = std::iter::FilterMap<std::iter::Enumerate<<Vec<Option<T>> as IntoIterator>::IntoIter>, fn((usize, Option<T>)) -> Option<(Vector<Idx, N>, T)>>;

    fn into_iter(self) -> Self::IntoIter {
        let entry: fn((usize, Option<T>)) -> Option<(Vector<Idx, N>, T)> = |(index, value)| Some((Self::position(index)?, value?));
        self.cells.into_values().into_iter().enumerate().filter_map(entry)
    }
}

impl<T, Idx, const N: usize> InfiniteStoreRef<T, Idx, N> for OriginStore<T, Idx, N>
where
    Idx: InfiniteGridIdx,
{
    type Iter<'a>
        = std::iter::FilterMap<std::iter::Enumerate<std::slice::Iter<'a, Option<T>>>, fn((usize, &'a Option<T>)) -> Option<(Vector<Idx, N>, &'a T)>>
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
        let entry: fn((usize, &'a Option<T>)) -> Option<(Vector<Idx, N>, &'a T)> = |(index, value)| {
            let value = value.as_ref()?;
            Some((Self::position(index)?, value))
        };
        self.cells.values().as_slice().iter().enumerate().filter_map(entry)
    }
    fn query<'a>(&'a self, rect: Rectangle<Idx, N>) -> impl Iterator<Item = (Vector<Idx, N>, &'a T)>
    where
        T: 'a,
    {
        let positions = rect_to_range(rect).map_or(0, |(min, max)| range_count(min, max));
        if positions <= self.len as u64 {
            // Fewer positions than values: looks each position up.
            Either::Left(rect.iter_index().filter_map(move |pos| Some((pos, Get::get(self, pos)?))))
        } else {
            Either::Right(self.iter().filter(move |(pos, _)| rect.is_inside(*pos)))
        }
    }
}

impl<T, Idx, const N: usize> InfiniteStoreMut<T, Idx, N> for OriginStore<T, Idx, N>
where
    Idx: InfiniteGridIdx,
{
    type IterMut<'a>
        = std::iter::FilterMap<std::iter::Enumerate<std::slice::IterMut<'a, Option<T>>>, fn((usize, &'a mut Option<T>)) -> Option<(Vector<Idx, N>, &'a mut T)>>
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
        let entry: fn((usize, &'a mut Option<T>)) -> Option<(Vector<Idx, N>, &'a mut T)> = |(index, value)| {
            let value = value.as_mut()?;
            Some((Self::position(index)?, value))
        };
        self.cells.values_mut().as_mut_slice().iter_mut().enumerate().filter_map(entry)
    }
    fn query_mut<'a>(&'a mut self, rect: Rectangle<Idx, N>) -> impl Iterator<Item = (Vector<Idx, N>, &'a mut T)>
    where
        T: 'a,
    {
        self.iter_mut().filter(move |(pos, _)| rect.is_inside(*pos))
    }
}

/// The layout of [`InfiniteStorageSpanningFromOrigin`]: the positions sorted by their distance to the origin
/// (the max norm), shell after shell (a square ring in 2D, a cube shell in 3D...).
///
/// Every position at a distance `r` or less from the origin has an index lower than `(2r + 1)^N`.
/// A position whose index doesn't fit in a `usize` isn't mapped.
pub struct BijectionShell<Idx, const N: usize>(PhantomData<Idx>);

impl<Idx, const N: usize> BijectionShell<Idx, N> {
    pub const fn new() -> Self {
        Self(PhantomData)
    }
}
impl<Idx, const N: usize> Default for BijectionShell<Idx, N> {
    fn default() -> Self {
        Self::new()
    }
}
impl<Idx, const N: usize> Clone for BijectionShell<Idx, N> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<Idx, const N: usize> Copy for BijectionShell<Idx, N> {}
impl<Idx, const N: usize> PartialEq for BijectionShell<Idx, N> {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl<Idx, const N: usize> Eq for BijectionShell<Idx, N> {}
impl<Idx, const N: usize> Hash for BijectionShell<Idx, N> {
    fn hash<H: Hasher>(&self, _: &mut H) {}
}
impl<Idx, const N: usize> fmt::Debug for BijectionShell<Idx, N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BijectionShell")
    }
}

/// `0, -1, 1, -2, 2...` to `0, 1, 2, 3, 4...`.
fn zigzag(value: i64) -> u64 {
    ((value << 1) ^ (value >> 63)) as u64
}
fn unzigzag(value: u64) -> i64 {
    ((value >> 1) as i64) ^ -((value & 1) as i64)
}

/// The largest `m` with `m^n <= value`.
fn nth_root(value: u64, n: u32) -> u64 {
    if n <= 1 {
        return value;
    }
    let fits = |m: u64| m.checked_pow(n).is_some_and(|p| p <= value);
    // A float estimate, then corrected.
    let mut m = (value as f64).powf(1.0 / n as f64) as u64;
    while m > 0 && !fits(m) {
        m -= 1;
    }
    while fits(m + 1) {
        m += 1;
    }
    m
}

/// The number of positions of the shell `m` whose first coordinate equal to `m` is on the axis `axis`:
/// the coordinates before it are lower than `m`, the ones after it are up to `m`.
fn shell_part_len<const N: usize>(m: u64, axis: usize) -> Option<u64> {
    m.checked_pow(axis as u32)?.checked_mul(m.checked_add(1)?.checked_pow((N - 1 - axis) as u32)?)
}

/// Positions of `N` natural numbers to indices, shell after shell.
fn shell_to_index<const N: usize>(coords: [u64; N]) -> Option<u64> {
    let Some(&m) = coords.iter().max() else {
        return Some(0);
    };
    let first_max = coords.iter().position(|&c| c == m)?;
    let mut index = m.checked_pow(N as u32)?;
    for axis in 0..first_max {
        index = index.checked_add(shell_part_len::<N>(m, axis)?)?;
    }
    // Inside the part: the other coordinates in a mixed radix, `m` before the axis, `m + 1` after it.
    let mut offset: u64 = 0;
    for (axis, &c) in coords.iter().enumerate() {
        if axis != first_max {
            let radix = if axis < first_max { m } else { m.checked_add(1)? };
            offset = offset.checked_mul(radix)?.checked_add(c)?;
        }
    }
    index.checked_add(offset)
}

fn index_to_shell<const N: usize>(index: u64) -> Option<[u64; N]> {
    if N == 0 {
        return (index == 0).then_some([0; N]);
    }
    let m = nth_root(index, N as u32);
    let mut rest = index - m.checked_pow(N as u32)?;
    let mut first_max = 0;
    while first_max < N {
        let len = shell_part_len::<N>(m, first_max)?;
        if rest < len {
            break;
        }
        rest -= len;
        first_max += 1;
    }
    if first_max == N {
        return None;
    }
    let mut coords = [0; N];
    for axis in (0..N).rev() {
        if axis == first_max {
            coords[axis] = m;
        } else {
            let radix = if axis < first_max { m } else { m + 1 };
            coords[axis] = rest % radix;
            rest /= radix;
        }
    }
    Some(coords)
}

unsafe impl<Idx, const N: usize> BijectionFn<()> for BijectionShell<Idx, N>
where
    Idx: InfiniteGridIdx,
{
    type Source = Vector<Idx, N>;
    type Target = usize;

    fn to_target(_: &(), pos: Vector<Idx, N>) -> Option<usize> {
        let coords = pos_to_i64(pos).map(zigzag);
        usize::try_from(shell_to_index::<N>(coords)?).ok()
    }

    fn to_source(_: &(), index: usize) -> Option<Vector<Idx, N>> {
        let coords = index_to_shell::<N>(u64::try_from(index).ok()?)?.map(unzigzag);
        let pos = pos_from_i64::<Idx, N>(coords);
        // A coordinate too big for `Idx`.
        (pos_to_i64(pos) == coords).then_some(pos)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zigzag_round_trip() {
        for value in [0, 1, -1, 2, -2, i64::MAX, i64::MIN, 123_456_789, -987_654_321] {
            assert_eq!(unzigzag(zigzag(value)), value);
        }
        assert_eq!([0, -1, 1, -2, 2].map(zigzag), [0, 1, 2, 3, 4]);
    }

    /// Every position at a distance `r` or less: a bijection with the indices `0..(2r + 1)^N`.
    fn dense_round_trip<const N: usize>(r: i32) {
        let side = 2 * r + 1;
        let len = (side as usize).pow(N as u32);
        let mut seen = vec![false; len];
        for pos in Vector::<i32, N>::splat(side).iter_index() {
            let pos = pos - Vector::splat(r);
            let index = BijectionShell::<i32, N>::to_target(&(), pos).unwrap();
            assert!(index < len, "{pos:?} is at the index {index}, not dense");
            assert!(!seen[index], "two positions share the index {index}");
            seen[index] = true;
            assert_eq!(BijectionShell::<i32, N>::to_source(&(), index), Some(pos));
        }
        assert!(seen.iter().all(|s| *s));
    }

    #[test]
    fn shell_is_dense_around_the_origin() {
        dense_round_trip::<1>(6);
        dense_round_trip::<2>(5);
        dense_round_trip::<3>(3);
        dense_round_trip::<4>(2);
    }

    #[test]
    fn shell_starts_at_the_origin() {
        assert_eq!(BijectionShell::<i32, 2>::to_target(&(), Vector::from([0, 0])), Some(0));
        // The first shell: the 8 positions around the origin.
        for pos in [[-1, 0], [0, -1], [-1, -1]] {
            assert!(BijectionShell::<i32, 2>::to_target(&(), Vector::from(pos)).unwrap() < 4);
        }
        assert!(BijectionShell::<i32, 2>::to_target(&(), Vector::from([1, 1])).unwrap() < 9);
    }

    #[test]
    fn far_positions() {
        // Every 2D `i32` position fits in a `u64` index.
        for pos in [[i32::MAX, i32::MIN], [i32::MIN, 0], [123_456, -7]].map(Vector::from) {
            let index = BijectionShell::<i32, 2>::to_target(&(), pos).unwrap();
            assert_eq!(BijectionShell::<i32, 2>::to_source(&(), index), Some(pos));
        }
        // Too far: `(2r + 1)^2` values can't be stored anyway.
        assert_eq!(BijectionShell::<i64, 2>::to_target(&(), Vector::from([i64::MAX, 0])), None);
        // Too big for `i8`.
        let index = BijectionShell::<i32, 1>::to_target(&(), Vector::from([200])).unwrap();
        assert_eq!(BijectionShell::<i8, 1>::to_source(&(), index), None);
    }
}

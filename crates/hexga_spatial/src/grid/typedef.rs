use super::*;

// TODO: use a better compact policy by default with Eq + PartialOrd for compressing the grid ?

pub type Grid1<T> = Grid<T, 1>;
pub type Grid2<T> = Grid<T, 2>;
pub type Grid3<T> = Grid<T, 3>;
pub type Grid4<T> = Grid<T, 4>;

pub type Grid<T, const N: usize, A = AllocGlobal> = GridOf<T, int, N, BijectionVectorToUsize, (), FmtGrid, SerdeGrid, A>;
pub type GridError<const N: usize> = super::GridErrorOf<int, N>;

use super::*;

/// What packs its rectangles in pages of the same size, that are added and removed as needed: [`Packers`] (a page is a
/// packer), the atlas of textures of a graphics library (a page is a gpu texture)...
///
/// `T` is the type of the positions, `N` the number of dimensions, like for a [`RectAllocator`].
pub trait Pages<T: Number = int, const N: usize = 2> {
    /// The size of a page: no rectangle is bigger.
    fn page_size(&self) -> Vector<T, N>;

    /// How many pages exist now.
    fn page_len(&self) -> usize;
}

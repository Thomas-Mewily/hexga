use super::*;

/// Identifies a rectangle given by a [`RectAllocator`], until it is given back: its position, and the index of its packer
/// (always `0` for an allocator that is a single packer).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PackID<T = int, const N: usize = 2> {
    pub packer: usize,
    pub pos: Vector<T, N>,
}

/// Why a [`RectAllocator`] can't allocate or give back a rectangle: the error of [`AllocFromLayout`] and [`DeallocFromLayout`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PackError {
    /// The rectangle is empty: it has no size on an axis.
    Empty,
    /// The rectangle is bigger than what the allocator accepts: it can't be allocated, even when it is empty.
    TooBig,
    /// There is no free place for the rectangle.
    NoSpace,
    /// Giving back a rectangle that is not allocated (not given by this allocator, or already given back).
    NotAllocated,
}
impl core::fmt::Display for PackError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Empty => "the rectangle is empty",
            Self::TooBig => "the rectangle is too big",
            Self::NoSpace => "no free place for the rectangle",
            Self::NotAllocated => "the rectangle is not allocated",
        })
    }
}
impl std::error::Error for PackError {}

/// A rectangle given by a [`RectAllocator`], and the packer it is in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Packed<T: Number = int, const N: usize = 2> {
    pub packer: usize,
    /// Inside the packer.
    pub rect: Rectangle<Vector<T, N>>,
}
impl<T: Number, const N: usize> Packed<T, N> {
    /// To give it back: [`DeallocFromLayout::dealloc_layout`], with the size of the rectangle.
    pub fn id(&self) -> PackID<T, N> {
        PackID { packer: self.packer, pos: self.rect.pos }
    }
}

/// The policy to find, in a bigger rectangle (or box...), a place for smaller ones. `T` is the type of the positions,
/// `N` the number of dimensions.
///
/// It is an allocator of rectangles: [`AllocFromLayout`] with the size of the rectangle as its layout, and
/// [`DeallocFromLayout`] with the position (and packer) as its pointer, like for memory. It has no method of its own, and is
/// implemented for everything that has these traits (with the right types): to make one, implement them. The contract, that an
/// implementation must keep:
/// - It is made from the size of the whole rectangle ([`From`]), that is its [`GetSize::size`]. A [`Default`] one has no size:
///   nothing can be allocated.
/// - [`AllocFromLayout::alloc_layout`] gives a rectangle of the asked size, inside `(0, ..)..size`, not overlapping any other
///   rectangle that is still allocated. It fails when there is no place for it, or when it is empty.
/// - A rectangle never moves nor changes while it is allocated: what uses it can rely on its position.
///   (Only [`DeallocFromLayout::realloc_layout`] gives another one.)
/// - [`DeallocFromLayout::dealloc_layout`] frees the place, which can be given again, with the [`Packed::id`] and the size of the
///   rectangle. Giving back something that is not allocated fails with [`PackError::NotAllocated`].
pub trait RectAllocator<T: Number = int, const N: usize = 2>: AllocFromLayout<Vector<T, N>, Output = Packed<T, N>, Error = PackError> + DeallocFromLayout<Vector<T, N>, PackID<T, N>> + GetSize<T, N> + Default + From<Vector<T, N>> {}

impl<T: Number, const N: usize, A> RectAllocator<T, N> for A where A: AllocFromLayout<Vector<T, N>, Output = Packed<T, N>, Error = PackError> + DeallocFromLayout<Vector<T, N>, PackID<T, N>> + GetSize<T, N> + Default + From<Vector<T, N>> {}

/// The [`DeallocFromLayout::realloc_layout`] of an allocator that can't resize a rectangle: allocates the new one, then frees the
/// old one. When there is no place for the new one, the old one is kept.
pub fn realloc_by_moving<T: Number, const N: usize, A>(allocator: &mut A, ptr: PackID<T, N>, old_layout: Vector<T, N>, new_layout: Vector<T, N>) -> Result<Packed<T, N>, PackError>
where
    A: AllocFromLayout<Vector<T, N>, Output = Packed<T, N>, Error = PackError> + DeallocFromLayout<Vector<T, N>, PackID<T, N>> + ?Sized,
{
    let new = allocator.alloc_layout(new_layout)?;
    allocator.dealloc_layout(ptr, old_layout)?;
    Ok(new)
}

/// `a` if it is the smaller, else `b`.
pub(crate) fn smaller<T: PartialOrd>(a: T, b: T) -> T {
    if b < a { b } else { a }
}
/// `a` if it is the bigger, else `b`.
pub(crate) fn bigger<T: PartialOrd>(a: T, b: T) -> T {
    if b > a { b } else { a }
}

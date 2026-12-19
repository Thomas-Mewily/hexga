use super::*;
use core::marker::PhantomData;

/// How big each packer of [`Packers`] is: a size known at runtime (a [`Vector`]), or known at compile time ([`Fixed`], [`Square`]).
pub trait PackerSize<T: Number, const N: usize>: Sized {
    fn size(&self) -> Vector<T, N>;

    /// The policy for packers of `size`. A policy fixed at compile time only accepts its own size.
    fn from_size(size: Vector<T, N>) -> Self;
}

/// A different size can be given for each [`Packers`].
impl<T: Number, const N: usize> PackerSize<T, N> for Vector<T, N> {
    fn size(&self) -> Vector<T, N> {
        *self
    }
    fn from_size(size: Vector<T, N>) -> Self {
        size
    }
}

/// A size known at compile time, for [`Fixed`].
pub trait ConstPackerSize<T: Number, const N: usize> {
    const SIZE: Vector<T, N>;
}

/// A [`PackerSize`] known at compile time, given by `C`: the packers of every [`Packers`] of this type have this size.
pub struct Fixed<C>(PhantomData<C>);
impl<C> Default for Fixed<C> {
    fn default() -> Self {
        Self(PhantomData)
    }
}
impl<C> Clone for Fixed<C> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<C> Copy for Fixed<C> {}
impl<C> core::fmt::Debug for Fixed<C> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("Fixed")
    }
}
impl<T: Number, const N: usize, C: ConstPackerSize<T, N>> PackerSize<T, N> for Fixed<C> {
    fn size(&self) -> Vector<T, N> {
        C::SIZE
    }
    fn from_size(size: Vector<T, N>) -> Self {
        assert_eq!(size, C::SIZE, "the size of the packers is fixed");
        Self::default()
    }
}

/// A [`PackerSize`] known at compile time, with the same side on every axis: `Packers<int, 2, A, Square<2048>>`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Square<const SIDE: int>;
impl<const SIDE: int, const N: usize> PackerSize<int, N> for Square<SIDE> {
    fn size(&self) -> Vector<int, N> {
        Vector([SIDE; N])
    }
    fn from_size(size: Vector<int, N>) -> Self {
        assert_eq!(size, Vector([SIDE; N]), "the size of the packers is fixed");
        Self
    }
}

/// Several packers, `A` being the policy of each: another one is added when the others are full. They have the same size,
/// unless it was changed meanwhile (see [`Self::set_size_policy`]): a packer keeps the size it was created with.
/// It is a [`RectAllocator`] itself (with a [`Default`] policy): the packer is in the [`Packed`] and the [`PackID`].
///
/// An allocation tries the newest packer first, then the older ones, and adds a new one at the end when none has room. A
/// packer never moves nor grows, and neither do the rectangles in it. A packer that becomes empty is removed (but the last
/// one), the index of the other ones doesn't change: see [`Self::has_packer`].
///
/// The size of the packers is the [`PackerSize`] `S`: a [`Vector`] chosen at runtime, or one known at compile time ([`Fixed`],
/// [`Square`]).
///
/// A rectangle bigger than [`Self::max_rect_size`] is refused: it would waste most of a packer. By default, it is half of it,
/// on any axis.
#[derive(Clone, Debug)]
pub struct Packers<T: Number = int, const N: usize = 2, A: RectAllocator<T, N> = GuillotineAllocator<T, N>, S: PackerSize<T, N> = Vector<T, N>> {
    size: S,
    max_rect_size: Vector<T, N>,
    packers: Vec<Option<Packer<A>>>,
}

/// A packer of [`Packers`], and how many rectangles are allocated in it: a [`RectAllocator`] can't tell if it is empty.
#[derive(Clone, Debug)]
struct Packer<A> {
    allocator: A,
    live: usize,
}

impl<T: Number, const N: usize, A: RectAllocator<T, N>, S: PackerSize<T, N>> Packers<T, N, A, S> {
    /// No packer yet: the first one is created by the first allocation.
    pub fn with_size_policy(size: S) -> Self {
        let max_rect_size = Vector(core::array::from_fn(|i| PackerSize::size(&size).0[i] / T::TWO));
        Self { size, max_rect_size, packers: Vec::new() }
    }

    /// Refuses the rectangles bigger than `max_rect_size` (on any axis), even if they fit in a packer.
    pub fn with_max_rect_size(mut self, max_rect_size: Vector<T, N>) -> Self {
        let size = PackerSize::size(&self.size);
        self.max_rect_size = Vector(core::array::from_fn(|i| smaller(max_rect_size.0[i], size.0[i])));
        self
    }

    pub fn size_policy(&self) -> &S {
        &self.size
    }

    /// Changes the size of the packers created from now on: the ones that exist keep theirs, and so do their rectangles.
    /// [`Self::max_rect_size`] becomes half of the new size, the default (see [`Self::with_max_rect_size`]).
    pub fn set_size_policy(&mut self, size: S) {
        self.max_rect_size = Vector(core::array::from_fn(|i| PackerSize::size(&size).0[i] / T::TWO));
        self.size = size;
    }

    pub fn max_rect_size(&self) -> Vector<T, N> {
        self.max_rect_size
    }

    /// The packer exists: it was created by an allocation and is not removed yet.
    pub fn has_packer(&self, packer: usize) -> bool {
        matches!(self.packers.get(packer), Some(Some(_)))
    }

    /// Whether a rectangle of `size` can be allocated (it is not empty, and not bigger than [`Self::max_rect_size`]).
    pub fn accepts(&self, size: Vector<T, N>) -> bool {
        (0..N).all(|i| size.0[i] > T::ZERO && size.0[i] <= self.max_rect_size.0[i])
    }
}

impl<T: Number, const N: usize, A: RectAllocator<T, N>, S: PackerSize<T, N>> From<Vector<T, N>> for Packers<T, N, A, S> {
    /// Packers of `size`: it has to be the size of the policy if it is fixed (see [`PackerSize::from_size`]).
    fn from(size: Vector<T, N>) -> Self {
        Self::with_size_policy(S::from_size(size))
    }
}

impl<T: Number, const N: usize, A: RectAllocator<T, N>, S: PackerSize<T, N> + Default> Default for Packers<T, N, A, S> {
    fn default() -> Self {
        Self::with_size_policy(S::default())
    }
}

/// The size of a packer.
impl<T: Number, const N: usize, A: RectAllocator<T, N>, S: PackerSize<T, N>> GetSize<T, N> for Packers<T, N, A, S> {
    fn size(&self) -> Vector<T, N> {
        PackerSize::size(&self.size)
    }
}

/// A page is a packer: the size of the packers created from now on (see [`Packers::set_size_policy`]), and how many exist now
/// (the ones that are removed don't count).
impl<T: Number, const N: usize, A: RectAllocator<T, N>, S: PackerSize<T, N>> Pages<T, N> for Packers<T, N, A, S> {
    fn page_size(&self) -> Vector<T, N> {
        self.size()
    }

    fn page_len(&self) -> usize {
        self.packers.iter().flatten().count()
    }
}

unsafe impl<T: Number, const N: usize, A: RectAllocator<T, N>, S: PackerSize<T, N>> AllocFromLayout<Vector<T, N>> for Packers<T, N, A, S> {
    type Output = Packed<T, N>;
    type Error = PackError;

    /// Fails when [`Self::accepts`] is `false`: with [`PackError::Empty`], or [`PackError::TooBig`].
    fn alloc_layout(&mut self, size: Vector<T, N>) -> Result<Packed<T, N>, PackError> {
        if !(0..N).all(|i| size.0[i] > T::ZERO) {
            return Err(PackError::Empty);
        }
        if !self.accepts(size) {
            return Err(PackError::TooBig);
        }
        for (packer, slot) in self.packers.iter_mut().enumerate().rev() {
            let Some(slot) = slot else { continue };
            if let Ok(packed) = slot.allocator.alloc_layout(size) {
                slot.live += 1;
                return Ok(Packed { packer, ..packed });
            }
        }
        let mut allocator = A::from(PackerSize::size(&self.size));
        let packed = allocator.alloc_layout(size)?;
        self.packers.push(Some(Packer { allocator, live: 1 }));
        Ok(Packed { packer: self.packers.len() - 1, ..packed })
    }
}

unsafe impl<T: Number, const N: usize, A: RectAllocator<T, N>, S: PackerSize<T, N>> DeallocFromLayout<Vector<T, N>, PackID<T, N>> for Packers<T, N, A, S> {
    /// The packer is removed when it is empty, unless it is the last one (to not create and destroy it for each rectangle):
    /// see [`Self::has_packer`].
    fn dealloc_layout(&mut self, ptr: PackID<T, N>, layout: Vector<T, N>) -> Result<(), PackError> {
        let Some(Some(packer)) = self.packers.get_mut(ptr.packer) else { return Err(PackError::NotAllocated) };
        packer.allocator.dealloc_layout(PackID { packer: 0, ..ptr }, layout)?;
        packer.live -= 1;
        if packer.live == 0 && self.page_len() > 1 {
            self.packers[ptr.packer] = None;
            while matches!(self.packers.last(), Some(None)) {
                self.packers.pop();
            }
        }
        Ok(())
    }

    fn realloc_layout(&mut self, ptr: PackID<T, N>, old_layout: Vector<T, N>, new_layout: Vector<T, N>) -> Result<Packed<T, N>, PackError> {
        realloc_by_moving(self, ptr, old_layout, new_layout)
    }
}

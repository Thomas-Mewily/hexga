//! [`EditPolicy`]: told what changes in a spatial structure or a grid.
use super::*;

/// Told what changes in a spatial structure or a grid, to keep something up to date: the dirty region of an image, a
/// copy on the gpu, a history to undo...
///
/// The policy is stored in the structure (the last generic parameter, `()` by default: nothing is told), and never
/// serialized: it is its [`Default`] when deserialized or built again.
///
/// - `K`: the key of an entry (the position for a grid).
/// - `H`: its hitbox (the rectangle of the cell for a grid).
///
/// Every function does nothing by default. The value of an entry is told when it is handed out to be changed, before the
/// change: [`Self::edited`].
pub trait EditPolicy<K, H> {
    /// An entry was inserted.
    fn inserted(&mut self, _key: K, _hitbox: &H) {}
    /// An entry was removed.
    fn removed(&mut self, _key: K, _hitbox: &H) {}
    /// The hitbox of an entry changed.
    fn moved(&mut self, _key: K, _from: &H, _to: &H) {}
    /// The value of an entry is handed out to be changed (a mutable reference, a mutable view, an entry that can be changed...).
    fn edited(&mut self, _key: K, _hitbox: &H) {}
    /// Everything changed, or the change can't be located: all the entries removed, a grid cropped or resized, all its
    /// values handed out at once...
    fn changed_all(&mut self) {}
}

/// Nothing is told.
impl<K, H> EditPolicy<K, H> for () {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DirtyState<Idx, const N: usize> {
    Clean,
    Region(RectOf<Idx, N>),
    All,
}

/// An [`EditPolicy`] remembering where a grid changed: the smallest rectangle containing every cell handed out to be
/// changed, or everything when the change can't be located (see [`SetDirty`]).
///
/// To keep a copy of a grid up to date (a texture on the gpu...): only the [`Self::region`] has to be copied again.
///
/// It is cleaned through a shared reference ([`Self::take`]), so the copy can be updated while the grid is only read (when
/// drawing it).
///
/// ```
/// use hexga_core::prelude::*;
/// use hexga_math::prelude::*;
/// use hexga_spatial::prelude::*;
///
/// let mut grid = Grid2::<int>::from_fn(vec2i(8, 8), |p| p.x).with_policy(DirtyRegion::default());
/// grid[vec2i(1, 2)] = 0;
/// grid[vec2i(4, 3)] = 0;
/// assert_eq!(grid.policy().region(grid.size()), Some(rect2i(1, 2, 4, 2)));
/// // Taken: clean again.
/// assert_eq!(grid.policy().take(grid.size()), Some(rect2i(1, 2, 4, 2)));
/// assert_eq!(grid.policy().region(grid.size()), None);
/// ```
pub struct DirtyRegion<Idx = int, const N: usize = 2> {
    state: std::cell::Cell<DirtyState<Idx, N>>,
}

impl<Idx: Number, const N: usize> DirtyRegion<Idx, N> {
    /// Nothing changed.
    pub const fn new() -> Self {
        Self { state: std::cell::Cell::new(DirtyState::Clean) }
    }

    /// Something changed in `rect` (an empty rectangle changes nothing): it is added to the region.
    pub fn mark_rect(&mut self, rect: RectOf<Idx, N>) {
        if (0..N).any(|axis| rect.size[axis] <= Idx::ZERO) {
            return;
        }
        let state = self.state.get_mut();
        *state = match *state {
            DirtyState::Clean => DirtyState::Region(rect),
            DirtyState::Region(old) => DirtyState::Region(rect_union(old, rect)),
            DirtyState::All => DirtyState::All,
        };
    }
    /// Something changed, anywhere.
    pub fn mark_all(&mut self) {
        *self.state.get_mut() = DirtyState::All;
    }
    /// Nothing changed.
    pub fn clean(&mut self) {
        *self.state.get_mut() = DirtyState::Clean;
    }

    /// Everything changed, or the change can't be located.
    pub fn is_all(&self) -> bool {
        self.state.get() == DirtyState::All
    }

    /// The part to copy again for a grid of this `size`: `None` when nothing changed, the whole grid when it can't be located.
    pub fn region(&self, size: Vector<Idx, N>) -> Option<RectOf<Idx, N>> {
        Self::region_of(self.state.get(), size)
    }
    /// [`Self::region`], and clean again: through a shared reference.
    pub fn take(&self, size: Vector<Idx, N>) -> Option<RectOf<Idx, N>> {
        Self::region_of(self.state.replace(DirtyState::Clean), size)
    }
    fn region_of(state: DirtyState<Idx, N>, size: Vector<Idx, N>) -> Option<RectOf<Idx, N>> {
        match state {
            DirtyState::Clean => None,
            DirtyState::Region(rect) => Some(rect),
            DirtyState::All => Some(RectOf::new(Vector::ZERO, size)),
        }
    }
}

impl<Idx: Number, const N: usize> Default for DirtyRegion<Idx, N> {
    fn default() -> Self {
        Self::new()
    }
}
impl<Idx: Number, const N: usize> Clone for DirtyRegion<Idx, N> {
    fn clone(&self) -> Self {
        Self { state: std::cell::Cell::new(self.state.get()) }
    }
}
impl<Idx: Number, const N: usize> PartialEq for DirtyRegion<Idx, N> {
    fn eq(&self, other: &Self) -> bool {
        self.state.get() == other.state.get()
    }
}
impl<Idx: Number, const N: usize> fmt::Debug for DirtyRegion<Idx, N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.state.get().fmt(f)
    }
}

impl<Idx: Number, const N: usize> EditPolicy<Vector<Idx, N>, RectOf<Idx, N>> for DirtyRegion<Idx, N> {
    fn inserted(&mut self, _: Vector<Idx, N>, hitbox: &RectOf<Idx, N>) {
        self.mark_rect(*hitbox);
    }
    fn removed(&mut self, _: Vector<Idx, N>, hitbox: &RectOf<Idx, N>) {
        self.mark_rect(*hitbox);
    }
    fn moved(&mut self, _: Vector<Idx, N>, from: &RectOf<Idx, N>, to: &RectOf<Idx, N>) {
        self.mark_rect(*from);
        self.mark_rect(*to);
    }
    fn edited(&mut self, _: Vector<Idx, N>, hitbox: &RectOf<Idx, N>) {
        self.mark_rect(*hitbox);
    }
    fn changed_all(&mut self) {
        self.mark_all();
    }
}

impl<Idx: Number, const N: usize> IsDirty for DirtyRegion<Idx, N> {
    fn is_dirty(&self) -> bool {
        self.state.get() != DirtyState::Clean
    }
}
/// Dirty is everything, undirty is nothing.
impl<Idx: Number, const N: usize> SetDirty for DirtyRegion<Idx, N> {
    fn set_dirty(&mut self, used: bool) -> &mut Self {
        *self.state.get_mut() = if used { DirtyState::All } else { DirtyState::Clean };
        self
    }
}

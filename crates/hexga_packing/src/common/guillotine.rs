use super::*;

type Rect<T, const N: usize> = Rectangle<Vector<T, N>>;

/// Splits the free rectangles (or boxes) each time one is used, and merges the neighbors back when one is freed.
///
/// A good default for rectangles of different sizes: the free rectangle with the smallest leftover is picked (the closest to
/// the origin between two as good), and cut along the first axis first: in 2D, the rectangles fill rows from the origin, like
/// text, what is left on the right of a rectangle staying on its row. Works in any dimension, with integers or floats.
///
/// # Credits
///
/// This is an adaptation of the guillotine allocation of [guillotiere](https://github.com/nical/guillotiere), by Nicolas Silva
/// ([nical](https://github.com/nical)): the idea of cutting the free space with guillotine cuts, picking the best fitting free
/// rectangle, and merging the free neighbors back when a rectangle is freed, is theirs. Many thanks for their work.
/// What is adapted here: the allocator is generic over the type of the positions and the number of dimensions, it is a
/// [`RectAllocator`] (the allocation traits of `hexga_core`), and it keeps its free rectangles in a plain list, so it is simpler
/// and slower than guillotiere, which should be preferred for a big number of allocations.
#[derive(Clone, Debug)]
pub struct GuillotineAllocator<T: Number = int, const N: usize = 2> {
    size: Vector<T, N>,
    free: Vec<Rect<T, N>>,
    used: Vec<Rect<T, N>>,
}

impl<T: Number, const N: usize> GuillotineAllocator<T, N> {
    /// The rectangle made by `a` and `b`, if they are equal on every axis but one, on which they touch.
    fn merged(a: &Rect<T, N>, b: &Rect<T, N>) -> Option<Rect<T, N>> {
        let mut axis = None;
        for i in 0..N {
            if a.pos.0[i] == b.pos.0[i] && a.size.0[i] == b.size.0[i] {
                continue;
            }
            if axis.replace(i).is_some() {
                return None;
            }
        }
        let i = axis?;
        let (low, high) = if a.pos.0[i] <= b.pos.0[i] { (a, b) } else { (b, a) };
        if low.pos.0[i] + low.size.0[i] != high.pos.0[i] {
            return None;
        }
        let mut merged = *low;
        merged.size.0[i] = low.size.0[i] + high.size.0[i];
        Some(merged)
    }

    fn push_free(&mut self, rect: Rect<T, N>) {
        if (0..N).all(|i| rect.size.0[i] > T::ZERO) {
            self.free.push(rect);
        }
    }

    fn whole(&self) -> Rect<T, N> {
        Rectangle::new(Vector([T::ZERO; N]), self.size)
    }
}

impl<T: Number, const N: usize> From<Vector<T, N>> for GuillotineAllocator<T, N> {
    fn from(size: Vector<T, N>) -> Self {
        let mut allocator = Self { size, free: Vec::new(), used: Vec::new() };
        allocator.push_free(allocator.whole());
        allocator
    }
}

/// An allocator of an empty rectangle: nothing fits in it.
impl<T: Number, const N: usize> Default for GuillotineAllocator<T, N> {
    fn default() -> Self {
        Self::from(Vector([T::ZERO; N]))
    }
}

impl<T: Number, const N: usize> GetSize<T, N> for GuillotineAllocator<T, N> {
    fn size(&self) -> Vector<T, N> {
        self.size
    }
}

unsafe impl<T: Number, const N: usize> AllocFromLayout<Vector<T, N>> for GuillotineAllocator<T, N> {
    type Output = Packed<T, N>;
    type Error = PackError;

    fn alloc_layout(&mut self, size: Vector<T, N>) -> Result<Packed<T, N>, PackError> {
        if !(0..N).all(|i| size.0[i] > T::ZERO) {
            return Err(PackError::Empty);
        }
        // Best short side fit: the smallest leftover. Between two that fit as well, the one the closest to the origin, by its
        // last axis first: in 2D, the rectangles fill the rows from the origin one by one (like text), whatever the order of
        // the free rectangles.
        let before = |a: &Vector<T, N>, b: &Vector<T, N>| (0..N).rev().find(|&i| a.0[i] != b.0[i]).is_some_and(|i| a.0[i] < b.0[i]);
        let mut best: Option<(usize, (T, T))> = None;
        for (index, free) in self.free.iter().enumerate() {
            if !(0..N).all(|i| free.size.0[i] >= size.0[i]) {
                continue;
            }
            let (mut shortest, mut longest) = (free.size.0[0] - size.0[0], free.size.0[0] - size.0[0]);
            for i in 1..N {
                let left = free.size.0[i] - size.0[i];
                shortest = smaller(shortest, left);
                longest = bigger(longest, left);
            }
            let key = (shortest, longest);
            if best.is_none_or(|(best_index, best_key)| key < best_key || (key == best_key && before(&free.pos, &self.free[best_index].pos))) {
                best = Some((index, key));
            }
        }
        let Some((index, _)) = best else {
            let too_big = (0..N).any(|i| size.0[i] > self.size.0[i]);
            return Err(if too_big { PackError::TooBig } else { PackError::NoSpace });
        };
        let free = self.free.swap_remove(index);

        // Cut along the first axis first: for each axis, in order, what is left on the axis is a rectangle as large as the
        // free one on the axes already cut, and as large as the new one on the others. In 2D: what is left on the right of
        // the new rectangle stays on its row (as high as it), and what is below it takes the whole width, for the next rows.
        for axis in 0..N {
            let mut pos = free.pos;
            pos.0[axis] = free.pos.0[axis] + size.0[axis];
            let mut remainder = size;
            for earlier in 0..axis {
                remainder.0[earlier] = free.size.0[earlier];
            }
            remainder.0[axis] = free.size.0[axis] - size.0[axis];
            self.push_free(Rectangle::new(pos, remainder));
        }

        let rect = Rectangle::new(free.pos, size);
        self.used.push(rect);
        Ok(Packed { packer: 0, rect })
    }
}

unsafe impl<T: Number, const N: usize> DeallocFromLayout<Vector<T, N>, PackID<T, N>> for GuillotineAllocator<T, N> {
    fn dealloc_layout(&mut self, ptr: PackID<T, N>, layout: Vector<T, N>) -> Result<(), PackError> {
        let Some(index) = self.used.iter().position(|used| used.pos == ptr.pos && used.size == layout) else { return Err(PackError::NotAllocated) };
        let mut rect = self.used.swap_remove(index);
        if self.used.is_empty() {
            // Everything is free: back to one rectangle, whatever the cuts were.
            self.free.clear();
            self.push_free(self.whole());
            return Ok(());
        }
        while let Some((index, merged)) = self.free.iter().enumerate().find_map(|(i, free)| Self::merged(&rect, free).map(|m| (i, m))) {
            self.free.swap_remove(index);
            rect = merged;
        }
        self.push_free(rect);
        Ok(())
    }

    fn realloc_layout(&mut self, ptr: PackID<T, N>, old_layout: Vector<T, N>, new_layout: Vector<T, N>) -> Result<Packed<T, N>, PackError> {
        realloc_by_moving(self, ptr, old_layout, new_layout)
    }
}

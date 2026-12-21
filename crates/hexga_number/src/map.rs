use super::*;
use ::core::alloc::Allocator;

// Update it and add `try_map` once stabilized ?
// https://doc.rust-lang.org/std/primitive.array.html#method.try_map

/// Map item inside self.
///
/// Similar to [`Iterator::map`], but for container-like types that keep their shape/type.
/// Best effort is made to reuses the existing allocation when possible. That why [`Map::map`] is easier to use/write than [`MapInto::map_into`].
pub trait Map: Sized {
    type Item;

    /// Apply `f` to each item.
    fn map<F>(self, f: F) -> Self
    where
        F: FnMut(Self::Item) -> Self::Item;
}

/// Map item inside self, while allowing its type to change.
///
/// A borrowed container can implement this trait to produce an owned output.
/// Depending on the type, the output usually needs a fresh allocation (ex: [`Vec`]).
/// If the mapped type is the same type as the item, consider [`Map::map`] instead because it can often reuse the allocation.
pub trait MapInto: Sized {
    type Item;
    type WithType<R>: MapInto<Item = R>;

    /// Elementwise apply `f` to each item, while allowing the item type to change.
    fn map_into<F, R>(self, f: F) -> Self::WithType<R>
    where
        F: FnMut(Self::Item) -> R;
}

/// Map item from multiple self.
///
/// Similar to [`Iterator::map`], but for container-like types that keep their shape/type.
/// Best effort is made to reuses the existing allocation when possible. That why [`MapZip::map_zip`] is easier to use/write than [`MapZipInto::map_zip_into`].
pub trait MapZip: Map {
    /// Elementwise apply `f` to the corresponding items across `M` containers.
    ///
    /// When the shapes differ, only their common part is zipped: the shortest length for a [`Vec`],
    /// the intersection (the smallest size on each axis) for a `Grid`. Nothing panics.
    fn map_zip<F, const M: usize>(this: [Self; M], f: F) -> Self
    where
        F: FnMut([Self::Item; M]) -> Self::Item;

    /// Elementwise apply `f` to `self` and `other`.
    ///
    /// When the shapes differ, only their common part is zipped (see [`MapZip::map_zip`]).
    #[inline(always)]
    fn map_with<F>(self, other: Self, mut f: F) -> Self
    where
        F: FnMut(Self::Item, Self::Item) -> Self::Item,
    {
        Self::map_zip([self, other], |[a, b]| f(a, b))
    }
}

/// Map item from multiple self, while allowing its type to change.
pub trait MapZipInto: MapZip + MapInto<Item = <Self as Map>::Item> {
    /// Elementwise apply `f` to the corresponding items across `M` containers.
    ///
    /// When the shapes differ, only their common part is zipped: the shortest length for a [`Vec`],
    /// the intersection (the smallest size on each axis) for a `Grid`. Nothing panics.
    fn map_zip_into<F, R, const M: usize>(this: [Self; M], f: F) -> Self::WithType<R>
    where
        F: FnMut([<Self as Map>::Item; M]) -> R;

    /// Combine `self` and `other` elementwise with `f`.
    ///
    /// When the shapes differ, only their common part is zipped (see [`MapZipInto::map_zip_into`]).
    #[inline(always)]
    fn map_with_into<F, R>(self, other: Self, mut f: F) -> Self::WithType<R>
    where
        F: FnMut(<Self as Map>::Item, <Self as Map>::Item) -> R,
    {
        Self::map_zip_into([self, other], |[a, b]| f(a, b))
    }
}

// The parallel versions: the same operations, run on many threads when the type can (a big container, with the `rayon`
// feature). Without a parallel implementation, they are the regular ones: a container too small to be worth it, or no `rayon`.
// The functions are `Fn` and `Sync` instead of `FnMut`, and the items `Send`: they are called from many threads, in any order.

/// [`Map`] in parallel when it can.
pub trait ParMap: Map {
    /// Like [`Map::map`], `f` is called from any thread, in any order.
    fn par_map<F>(self, f: F) -> Self
    where
        F: Fn(Self::Item) -> Self::Item + Sync,
        Self::Item: Send,
    {
        self.map(f)
    }
}

/// [`MapInto`] in parallel when it can.
pub trait ParMapInto: MapInto {
    /// Like [`MapInto::map_into`], `f` is called from any thread, in any order.
    fn par_map_into<F, R>(self, f: F) -> Self::WithType<R>
    where
        F: Fn(Self::Item) -> R + Sync,
        R: Send,
        Self::Item: Send,
    {
        self.map_into(f)
    }
}

/// [`MapZip`] in parallel when it can.
pub trait ParMapZip: MapZip + ParMap {
    /// Like [`MapZip::map_zip`], `f` is called from any thread, in any order.
    fn par_map_zip<F, const M: usize>(this: [Self; M], f: F) -> Self
    where
        F: Fn([Self::Item; M]) -> Self::Item + Sync,
        Self::Item: Send,
    {
        Self::map_zip(this, f)
    }

    /// Like [`MapZip::map_with`], `f` is called from any thread, in any order.
    fn par_map_with<F>(self, other: Self, f: F) -> Self
    where
        F: Fn(Self::Item, Self::Item) -> Self::Item + Sync,
        Self::Item: Send,
    {
        Self::par_map_zip([self, other], |[a, b]| f(a, b))
    }
}

/// [`MapZipInto`] in parallel when it can.
pub trait ParMapZipInto: MapZipInto + ParMapZip + ParMapInto {
    /// Like [`MapZipInto::map_zip_into`], `f` is called from any thread, in any order.
    fn par_map_zip_into<F, R, const M: usize>(this: [Self; M], f: F) -> Self::WithType<R>
    where
        F: Fn([<Self as Map>::Item; M]) -> R + Sync,
        R: Send,
        <Self as Map>::Item: Send,
    {
        Self::map_zip_into(this, f)
    }

    /// Like [`MapZipInto::map_with_into`], `f` is called from any thread, in any order.
    fn par_map_with_into<F, R>(self, other: Self, f: F) -> Self::WithType<R>
    where
        F: Fn(<Self as Map>::Item, <Self as Map>::Item) -> R + Sync,
        R: Send,
        <Self as Map>::Item: Send,
    {
        Self::par_map_zip_into([self, other], |[a, b]| f(a, b))
    }
}

impl<T, const N: usize> Map for [T; N] {
    type Item = T;

    #[inline(always)]
    fn map<F>(self, mut f: F) -> Self
    where
        F: FnMut(T) -> T,
    {
        self.map(|v| f(v))
    }
}
impl<T, const N: usize> MapInto for [T; N] {
    type Item = T;
    type WithType<R> = [R; N];

    #[inline(always)]
    fn map_into<F, R>(self, f: F) -> Self::WithType<R>
    where
        F: FnMut(T) -> R,
    {
        self.map(f)
    }
}
impl<T: Copy, const N: usize> MapInto for &[T; N] {
    type Item = T;
    type WithType<R> = [R; N];

    #[inline(always)]
    fn map_into<F, R>(self, mut f: F) -> Self::WithType<R>
    where
        F: FnMut(T) -> R,
    {
        core::array::from_fn(|index| f(self[index]))
    }
}
impl<T, const N: usize> MapZip for [T; N] {
    #[inline(always)]
    fn map_zip<F, const M: usize>(this: [Self; M], mut f: F) -> Self
    where
        F: FnMut([T; M]) -> T,
    {
        let mut iters = this.map(|v| v.into_iter());
        core::array::from_fn(|_| f(core::array::from_fn(|i| unsafe { iters[i].next().unwrap_unchecked() })))
    }
}
impl<T, const N: usize> MapZipInto for [T; N] {
    #[inline(always)]
    fn map_zip_into<F, R, const M: usize>(this: [Self; M], mut f: F) -> Self::WithType<R>
    where
        F: FnMut([T; M]) -> R,
    {
        let mut iters = this.map(|v| v.into_iter());
        core::array::from_fn(|_| f(core::array::from_fn(|i| unsafe { iters[i].next().unwrap_unchecked() })))
    }
}

impl<T, const N: usize> ParMap for [T; N] {}
impl<T, const N: usize> ParMapInto for [T; N] {}
impl<T: Copy, const N: usize> ParMapInto for &[T; N] {}
impl<T, const N: usize> ParMapZip for [T; N] {}
impl<T, const N: usize> ParMapZipInto for [T; N] {}

impl<T, A: Allocator + Clone> Map for Vec<T, A> {
    type Item = T;

    fn map<F>(self, f: F) -> Self
    where
        F: FnMut(T) -> T,
    {
        self.map_into(f)
    }
}
impl<T, A: Allocator + Clone> MapInto for Vec<T, A> {
    type Item = T;
    type WithType<R> = Vec<R, A>;

    fn map_into<F, R>(self, f: F) -> Self::WithType<R>
    where
        F: FnMut(T) -> R,
    {
        let mut result = Vec::with_capacity_in(self.len(), self.allocator().clone());
        result.extend(self.into_iter().map(f));
        result
    }
}
impl<T, A: Allocator + Clone> Map for Box<T, A> {
    type Item = T;

    fn map<F>(self, f: F) -> Self
    where
        F: FnMut(T) -> T,
    {
        self.map_into(f)
    }
}
impl<T, A: Allocator + Clone> MapInto for Box<T, A> {
    type Item = T;
    type WithType<R> = Box<R, A>;

    fn map_into<F, R>(self, f: F) -> Self::WithType<R>
    where
        F: FnMut(T) -> R,
    {
        Box::map(self, f)
    }
}
impl<T: Copy, A: Allocator + Clone> MapInto for &Vec<T, A> {
    type Item = T;
    type WithType<R> = Vec<R, A>;

    fn map_into<F, R>(self, f: F) -> Self::WithType<R>
    where
        F: FnMut(T) -> R,
    {
        let mut result = Vec::with_capacity_in(self.len(), self.allocator().clone());
        result.extend(self.iter().copied().map(f));
        result
    }
}
impl<T, A: Allocator + Clone + Default> MapZip for Vec<T, A> {
    fn map_zip<F, const M: usize>(this: [Self; M], f: F) -> Self
    where
        F: FnMut([T; M]) -> T,
    {
        Self::map_zip_into(this, f)
    }
}
impl<T, A: Allocator + Clone + Default> MapZipInto for Vec<T, A> {
    fn map_zip_into<F, R, const M: usize>(this: [Self; M], mut f: F) -> Self::WithType<R>
    where
        F: FnMut([T; M]) -> R,
    {
        let Some(first) = this.first() else {
            return Vec::new_in(A::default());
        };
        let len = this.iter().map(Vec::len).min().unwrap_or(0);
        let mut result = Vec::with_capacity_in(len, first.allocator().clone());
        let mut iters = this.map(IntoIterator::into_iter);
        for _ in 0..len {
            result.push(f(core::array::from_fn(|i| iters[i].next().unwrap())));
        }
        result
    }
}
impl<T, A: Allocator + Clone + Default> MapZip for Box<T, A> {
    fn map_zip<F, const M: usize>(this: [Self; M], f: F) -> Self
    where
        F: FnMut([T; M]) -> T,
    {
        Self::map_zip_into(this, f)
    }
}
impl<T, A: Allocator + Clone + Default> MapZipInto for Box<T, A> {
    fn map_zip_into<F, R, const M: usize>(this: [Self; M], mut f: F) -> Self::WithType<R>
    where
        F: FnMut([T; M]) -> R,
    {
        Box::new_in(f(this.map(|b| *b)), A::default())
    }
}

impl<T, A: Allocator + Clone> ParMap for Box<T, A> {}
impl<T, A: Allocator + Clone> ParMapInto for Box<T, A> {}
impl<T, A: Allocator + Clone + Default> ParMapZip for Box<T, A> {}
impl<T, A: Allocator + Clone + Default> ParMapZipInto for Box<T, A> {}

// The vectors: the one container big enough to be worth many threads.
//
// A vector is split in indices, each moved out (or written) by one thread. The vector keeps a length of 0 while the
// threads work: if `f` panics, the items are leaked instead of dropped twice, or dropped while uninitialized.
#[cfg(feature = "rayon")]
mod par_vec {
    use super::*;
    use rayon::prelude::*;

    /// A pointer shared by the threads of a parallel loop, where each one only touches its own indices.
    pub(super) struct SharedPtr<T>(*mut T);
    // Safety: the threads never touch the same index, so the items are only moved from a thread to another.
    unsafe impl<T: Send> Send for SharedPtr<T> {}
    unsafe impl<T: Send> Sync for SharedPtr<T> {}
    impl<T> Clone for SharedPtr<T> {
        fn clone(&self) -> Self {
            *self
        }
    }
    impl<T> Copy for SharedPtr<T> {}
    impl<T> SharedPtr<T> {
        /// # Safety
        /// `index` is inside the allocation.
        pub(super) unsafe fn at(self, index: usize) -> *mut T {
            // Not a field access: a closure would capture the raw pointer alone, which is not `Send`.
            unsafe { self.0.add(index) }
        }
    }

    /// Moves the items out of `vec`: the pointer to them, and their number. `vec` is left empty.
    pub(super) fn take_items<T, A: Allocator>(vec: &mut Vec<T, A>) -> (SharedPtr<T>, usize) {
        let len = vec.len();
        let ptr = SharedPtr(vec.as_mut_ptr());
        // Safety: `0 <= len`. The items are now owned by the caller.
        unsafe { vec.set_len(0) };
        (ptr, len)
    }

    /// A vector of `len` items, the one at `index` built by `f(index)`.
    pub(super) fn collect_in<R, A, F>(len: usize, allocator: A, f: F) -> Vec<R, A>
    where
        R: Send,
        A: Allocator,
        F: Fn(usize) -> R + Sync,
    {
        let mut result: Vec<R, A> = Vec::with_capacity_in(len, allocator);
        let dst = SharedPtr(result.as_mut_ptr());
        // Safety: `index < len <= capacity`, and each index is written once.
        (0..len).into_par_iter().for_each(|index| unsafe { dst.at(index).write(f(index)) });
        // Safety: the `len` items were written.
        unsafe { result.set_len(len) };
        result
    }

    pub(super) fn map<T, A, F>(mut values: Vec<T, A>, f: F) -> Vec<T, A>
    where
        T: Send,
        A: Allocator,
        F: Fn(T) -> T + Sync,
    {
        let (ptr, len) = take_items(&mut values);
        // Safety: `index < len`, and each index is read then written by one thread.
        (0..len).into_par_iter().for_each(|index| unsafe {
            let item = ptr.at(index);
            item.write(f(item.read()));
        });
        // Safety: the `len` items were written back.
        unsafe { values.set_len(len) };
        values
    }

    pub(super) fn map_into<T, R, A, F>(mut values: Vec<T, A>, f: F) -> Vec<R, A>
    where
        T: Send,
        R: Send,
        A: Allocator + Clone,
        F: Fn(T) -> R + Sync,
    {
        let allocator = values.allocator().clone();
        let (ptr, len) = take_items(&mut values);
        // Safety: `index < len`, and each index is read by one thread.
        collect_in(len, allocator, |index| f(unsafe { ptr.at(index).read() }))
    }

    pub(super) fn map_copied_into<T, R, A, F>(values: &Vec<T, A>, f: F) -> Vec<R, A>
    where
        T: Copy + Sync,
        R: Send,
        A: Allocator + Clone,
        F: Fn(T) -> R + Sync,
    {
        let slice = values.as_slice();
        collect_in(slice.len(), values.allocator().clone(), |index| f(slice[index]))
    }

    pub(super) fn map_zip_into<T, R, A, B, F, const M: usize>(mut this: [Vec<T, A>; M], f: F, allocator: B) -> Vec<R, B>
    where
        T: Send,
        R: Send,
        A: Allocator,
        B: Allocator,
        F: Fn([T; M]) -> R + Sync,
    {
        let lens = this.each_ref().map(Vec::len);
        let len = lens.iter().copied().min().unwrap_or(0);
        let ptrs = this.each_mut().map(take_items).map(|(ptr, _)| ptr);
        // Safety: `index < len <= lens[i]`, and each index is read by one thread.
        let result = collect_in(len, allocator, |index| f(core::array::from_fn(|i| unsafe { ptrs[i].at(index).read() })));
        for (ptr, vec_len) in ptrs.into_iter().zip(lens) {
            // Safety: the items after `len` of the longer vectors were not moved, they are dropped here.
            unsafe { core::ptr::drop_in_place(core::ptr::slice_from_raw_parts_mut(ptr.at(len), vec_len - len)) };
        }
        result
    }
}

/// Zips vectors, in parallel with the `rayon` feature: the result is in `allocator`, so it doesn't need `A: Default` for
/// an empty `this`, like [`ParMapZipInto::par_map_zip_into`]. It has the length of the shortest vector.
pub fn par_map_zip_into_vec_in<T, R, A, B, F, const M: usize>(this: [Vec<T, A>; M], f: F, allocator: B) -> Vec<R, B>
where
    T: Send,
    R: Send,
    A: Allocator,
    B: Allocator,
    F: Fn([T; M]) -> R + Sync,
{
    #[cfg(feature = "rayon")]
    return par_vec::map_zip_into(this, f, allocator);

    #[cfg(not(feature = "rayon"))]
    {
        let len = this.iter().map(Vec::len).min().unwrap_or(0);
        let mut result = Vec::with_capacity_in(len, allocator);
        let mut iters = this.map(IntoIterator::into_iter);
        for _ in 0..len {
            result.push(f(core::array::from_fn(|i| iters[i].next().unwrap())));
        }
        result
    }
}

#[cfg(feature = "rayon")]
impl<T, A: Allocator + Clone> ParMap for Vec<T, A> {
    fn par_map<F>(self, f: F) -> Self
    where
        F: Fn(T) -> T + Sync,
        T: Send,
    {
        par_vec::map(self, f)
    }
}
#[cfg(feature = "rayon")]
impl<T, A: Allocator + Clone> ParMapInto for Vec<T, A> {
    fn par_map_into<F, R>(self, f: F) -> Self::WithType<R>
    where
        F: Fn(T) -> R + Sync,
        R: Send,
        T: Send,
    {
        par_vec::map_into(self, f)
    }
}
#[cfg(feature = "rayon")]
impl<T: Copy + Sync, A: Allocator + Clone> ParMapInto for &Vec<T, A> {
    fn par_map_into<F, R>(self, f: F) -> Self::WithType<R>
    where
        F: Fn(T) -> R + Sync,
        R: Send,
        T: Send,
    {
        par_vec::map_copied_into(self, f)
    }
}
#[cfg(feature = "rayon")]
impl<T, A: Allocator + Clone + Default> ParMapZip for Vec<T, A> {
    fn par_map_zip<F, const M: usize>(this: [Self; M], f: F) -> Self
    where
        F: Fn([T; M]) -> T + Sync,
        T: Send,
    {
        Self::par_map_zip_into(this, f)
    }
}
#[cfg(feature = "rayon")]
impl<T, A: Allocator + Clone + Default> ParMapZipInto for Vec<T, A> {
    fn par_map_zip_into<F, R, const M: usize>(this: [Self; M], f: F) -> Self::WithType<R>
    where
        F: Fn([T; M]) -> R + Sync,
        R: Send,
        T: Send,
    {
        let allocator = this.first().map_or_else(A::default, |first| first.allocator().clone());
        par_vec::map_zip_into(this, f, allocator)
    }
}
// Without `rayon`: the regular ones.
#[cfg(not(feature = "rayon"))]
impl<T, A: Allocator + Clone> ParMap for Vec<T, A> {}
#[cfg(not(feature = "rayon"))]
impl<T, A: Allocator + Clone> ParMapInto for Vec<T, A> {}
#[cfg(not(feature = "rayon"))]
impl<T: Copy, A: Allocator + Clone> ParMapInto for &Vec<T, A> {}
#[cfg(not(feature = "rayon"))]
impl<T, A: Allocator + Clone + Default> ParMapZip for Vec<T, A> {}
#[cfg(not(feature = "rayon"))]
impl<T, A: Allocator + Clone + Default> ParMapZipInto for Vec<T, A> {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::alloc::System;

    #[test]
    fn maps_and_zips_vectors_with_custom_allocators() {
        let allocator = System;
        let mut values = Vec::new_in(&allocator);
        values.extend([1, 2]);
        let mapped = values.map_into(|value| value.to_string());
        assert_eq!(mapped.as_slice(), ["1", "2"]);
        assert!(core::ptr::eq(*mapped.allocator(), &allocator));

        let mut left = Vec::new_in(System);
        left.extend([1, 2, 3]);
        let mut right = Vec::new_in(System);
        right.extend([4, 5]);
        let zipped = left.map_with(right, |a, b| a + b);
        assert_eq!(zipped.as_slice(), [5, 7]);
        assert!(Vec::<i32, System>::map_zip([], |_| unreachable!()).is_empty());
    }

    #[test]
    fn the_parallel_maps_give_the_regular_ones() {
        let values: Vec<u32> = (0..10_000).collect();
        assert_eq!(values.clone().par_map(|v| v * 2), values.clone().map(|v| v * 2));
        assert_eq!(values.clone().par_map_into(|v| v.to_string()), values.clone().map_into(|v| v.to_string()));
        assert_eq!((&values).par_map_into(|v| v + 1), (&values).map_into(|v| v + 1));

        let other: Vec<u32> = (0..9_000).rev().collect();
        assert_eq!(values.clone().par_map_with(other.clone(), |a, b| a + b), values.clone().map_with(other.clone(), |a, b| a + b));
        assert_eq!(
            Vec::par_map_zip_into([values.clone(), other.clone(), values.clone()], |[a, b, c]| a + b + c),
            Vec::map_zip_into([values.clone(), other.clone(), values.clone()], |[a, b, c]| a + b + c)
        );
        assert_eq!(values.clone().par_map_with_into(other.clone(), |a, b| a * b), values.map_with_into(other, |a, b| a * b));
    }

    #[test]
    fn the_parallel_maps_keep_the_custom_allocator() {
        let allocator = System;
        let mut values = Vec::new_in(&allocator);
        values.extend(0..1_000);
        let mapped = values.par_map_into(|v| v + 1);
        assert_eq!(mapped.len(), 1_000);
        assert_eq!(mapped[999], 1_000);
        assert!(core::ptr::eq(*mapped.allocator(), &allocator));
    }

    #[test]
    fn a_parallel_zip_drops_the_items_it_did_not_use_once() {
        use std::sync::Arc;
        let token = Arc::new(());
        let long: Vec<Arc<()>> = (0..100).map(|_| token.clone()).collect();
        let short: Vec<Arc<()>> = (0..60).map(|_| token.clone()).collect();
        assert_eq!(Arc::strong_count(&token), 161);

        let zipped = Vec::par_map_zip_into([long, short], |[a, b]| {
            drop((a, b));
            1
        });
        assert_eq!(zipped.len(), 60);
        assert_eq!(Arc::strong_count(&token), 1);
    }

    #[test]
    fn a_panic_in_a_parallel_map_never_drops_an_item_twice() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static DROPS: AtomicUsize = AtomicUsize::new(0);
        struct Counted(u32);
        impl Drop for Counted {
            fn drop(&mut self) {
                DROPS.fetch_add(1, Ordering::SeqCst);
            }
        }

        let values: Vec<Counted> = (0..1_000).map(Counted).collect();
        let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
            values.par_map(|v| {
                assert_ne!(v.0, 500, "expected panic");
                v
            })
        }));
        assert!(result.is_err());
        // Items can be leaked, never dropped twice.
        assert!(DROPS.load(Ordering::SeqCst) <= 1_000);
    }
}

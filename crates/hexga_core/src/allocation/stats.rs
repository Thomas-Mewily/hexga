//! What a tracker of allocations counts, shared by [`Memory`](super::Memory) and the other trackers (ex: the gpu of
//! `hexga_wgpu`).
use core::{
    fmt,
    sync::atomic::{AtomicUsize, Ordering},
};

/// The counts of an [`AllocationTracker`] at one moment.
///
/// Two of them give what was allocated in between, ex: during the last second (see [`AllocationStats::since`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AllocationStats {
    /// Successful allocations: only grows.
    pub total_allocations: usize,
    /// Bytes of the successful allocations, and growth of the reallocations: only grows.
    pub total_bytes: usize,
    /// Successful reallocations (each one that grows or shrinks an allocation): only grows. Not in
    /// [`Self::total_allocations`].
    pub total_reallocations: usize,
    /// Allocations not freed yet.
    pub active_allocations: usize,
    /// Bytes held by the allocations not freed yet.
    pub active_bytes: usize,
    /// The most allocations there were at the same time (see [`Self::active_allocations`]).
    pub peak_active_allocations: usize,
    /// The most bytes allocated at the same time (see [`Self::active_bytes`]).
    pub peak_active_bytes: usize,
}

impl AllocationStats {
    /// What was allocated between `earlier` and `self`, two stats of the same tracker: the totals are the ones made in
    /// between (ex: the allocations per second, with stats one second apart), the active and peak counts the ones of `self`.
    ///
    /// The totals are `0` when `earlier` comes after `self`.
    pub fn since(self, earlier: Self) -> Self {
        Self {
            total_allocations: self.total_allocations.saturating_sub(earlier.total_allocations),
            total_bytes: self.total_bytes.saturating_sub(earlier.total_bytes),
            total_reallocations: self.total_reallocations.saturating_sub(earlier.total_reallocations),
            ..self
        }
    }
}

/// Like `3 active allocations (1024 bytes, peak 4096 bytes) | 10 allocations (8192 bytes) and 2 reallocations in total`.
impl fmt::Display for AllocationStats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} active allocations ({} bytes, peak {} bytes) | {} allocations ({} bytes) and {} reallocations in total",
            self.active_allocations, self.active_bytes, self.peak_active_bytes, self.total_allocations, self.total_bytes, self.total_reallocations
        )
    }
}

/// Something that counts its allocations: [`Memory`](super::Memory) (with the global allocator
/// [`AllocTrackBytes`](super::AllocTrackBytes)), the gpu of `hexga_wgpu`, an [`AllocationCounter`]...
///
/// Only [`Self::allocation_stats`] is needed, the other methods read it.
pub trait AllocationTracker {
    /// All the counts. They are read one by one: one may already count an allocation that another doesn't, when another
    /// thread allocates meanwhile.
    fn allocation_stats(&self) -> AllocationStats;

    /// See [`AllocationStats::total_allocations`].
    fn total_allocations(&self) -> usize {
        self.allocation_stats().total_allocations
    }
    /// See [`AllocationStats::total_bytes`].
    fn total_bytes(&self) -> usize {
        self.allocation_stats().total_bytes
    }
    /// See [`AllocationStats::total_reallocations`].
    fn total_reallocations(&self) -> usize {
        self.allocation_stats().total_reallocations
    }
    /// See [`AllocationStats::active_allocations`].
    fn active_allocations(&self) -> usize {
        self.allocation_stats().active_allocations
    }
    /// See [`AllocationStats::active_bytes`].
    fn active_bytes(&self) -> usize {
        self.allocation_stats().active_bytes
    }
    /// See [`AllocationStats::peak_active_allocations`].
    fn peak_active_allocations(&self) -> usize {
        self.allocation_stats().peak_active_allocations
    }
    /// See [`AllocationStats::peak_active_bytes`].
    fn peak_active_bytes(&self) -> usize {
        self.allocation_stats().peak_active_bytes
    }
    /// What was allocated since `earlier`, a previous [`Self::allocation_stats`]: see [`AllocationStats::since`].
    fn allocations_since(&self, earlier: AllocationStats) -> AllocationStats {
        self.allocation_stats().since(earlier)
    }
}

/// Counts allocations, frees and reallocations without a lock, for an [`AllocationTracker`]: can be a `static`.
#[derive(Debug, Default)]
pub struct AllocationCounter {
    total_allocations: AtomicUsize,
    total_bytes: AtomicUsize,
    total_reallocations: AtomicUsize,
    active_allocations: AtomicUsize,
    active_bytes: AtomicUsize,
    peak_active_allocations: AtomicUsize,
    peak_active_bytes: AtomicUsize,
}

impl AllocationCounter {
    pub const fn new() -> Self {
        Self {
            total_allocations: AtomicUsize::new(0),
            total_bytes: AtomicUsize::new(0),
            total_reallocations: AtomicUsize::new(0),
            active_allocations: AtomicUsize::new(0),
            active_bytes: AtomicUsize::new(0),
            peak_active_allocations: AtomicUsize::new(0),
            peak_active_bytes: AtomicUsize::new(0),
        }
    }

    /// Adds `bytes` to the active bytes, and keeps the peak.
    fn grow(&self, bytes: usize) {
        self.total_bytes.fetch_add(bytes, Ordering::Relaxed);
        self.peak_active_bytes
            .fetch_max(self.active_bytes.fetch_add(bytes, Ordering::Relaxed) + bytes, Ordering::Relaxed);
    }

    /// An allocation of `bytes` was made.
    pub fn alloc(&self, bytes: usize) {
        self.total_allocations.fetch_add(1, Ordering::Relaxed);
        self.peak_active_allocations
            .fetch_max(self.active_allocations.fetch_add(1, Ordering::Relaxed) + 1, Ordering::Relaxed);
        self.grow(bytes);
    }

    /// An allocation of `bytes`, counted by [`Self::alloc`], was freed.
    pub fn dealloc(&self, bytes: usize) {
        self.active_bytes.fetch_sub(bytes, Ordering::Relaxed);
        self.active_allocations.fetch_sub(1, Ordering::Relaxed);
    }

    /// An allocation of `old_bytes` now has `new_bytes`: only its growth counts in the total bytes.
    pub fn realloc(&self, old_bytes: usize, new_bytes: usize) {
        self.total_reallocations.fetch_add(1, Ordering::Relaxed);
        if new_bytes >= old_bytes {
            self.grow(new_bytes - old_bytes);
        } else {
            self.active_bytes.fetch_sub(old_bytes - new_bytes, Ordering::Relaxed);
        }
    }
}

impl AllocationTracker for AllocationCounter {
    fn allocation_stats(&self) -> AllocationStats {
        let load = |count: &AtomicUsize| count.load(Ordering::Relaxed);
        AllocationStats {
            total_allocations: load(&self.total_allocations),
            total_bytes: load(&self.total_bytes),
            total_reallocations: load(&self.total_reallocations),
            active_allocations: load(&self.active_allocations),
            active_bytes: load(&self.active_bytes),
            peak_active_allocations: load(&self.peak_active_allocations),
            peak_active_bytes: load(&self.peak_active_bytes),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_counter_counts_like_an_allocator() {
        let counter = AllocationCounter::new();
        counter.alloc(100);
        counter.alloc(50);
        counter.realloc(100, 300);
        counter.dealloc(50);
        counter.realloc(300, 200);
        assert_eq!(
            counter.allocation_stats(),
            AllocationStats {
                total_allocations: 2,
                total_bytes: 350,
                total_reallocations: 2,
                active_allocations: 1,
                active_bytes: 200,
                peak_active_allocations: 2,
                peak_active_bytes: 350,
            }
        );
        assert_eq!(counter.active_bytes(), 200);
        assert_eq!(counter.peak_active_bytes(), 350);
    }

    #[test]
    fn since_keeps_what_was_allocated_in_between() {
        let counter = AllocationCounter::new();
        counter.alloc(10);
        let earlier = counter.allocation_stats();
        counter.alloc(20);
        counter.realloc(20, 30);
        let between = counter.allocations_since(earlier);
        assert_eq!((between.total_allocations, between.total_bytes, between.total_reallocations), (1, 30, 1));
        assert_eq!((between.active_allocations, between.active_bytes), (2, 40));
        // Not negative.
        assert_eq!(earlier.since(counter.allocation_stats()).total_bytes, 0);
    }
}

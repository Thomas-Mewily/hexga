//! Tracking wrappers for a process global allocator.
use super::Memory;
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
    sync::{
        OnceLock,
        atomic::{AtomicUsize, Ordering},
    },
};

/*
Can also use Backtrace::force_capture() to go further, but it's an expensive operation to compute.
Maybe for profiling some specific area Backtrace can be enable ?
*/

pub type AllocDefault = System;

static TOTAL_ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
static TOTAL_BYTES: AtomicUsize = AtomicUsize::new(0);
static ACTIVE_ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
static ACTIVE_BYTES: AtomicUsize = AtomicUsize::new(0);
static TOTAL_REALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
static HOOK: OnceLock<fn(&'static str, usize, usize)> = OnceLock::new();
static ZONES: OnceLock<(fn(AllocationAction) -> bool, fn())> = OnceLock::new();
static ZONES_ON: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
static PEAK_ACTIVE_ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
static PEAK_ACTIVE_BYTES: AtomicUsize = AtomicUsize::new(0);
thread_local!(static BUSY: Cell<bool> = const { Cell::new(false) });

fn record<T>(action: impl FnOnce() -> T) -> Option<T> {
    if BUSY.try_with(|busy| busy.replace(true)).unwrap_or(true) {
        return None;
    }
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            let _ = BUSY.try_with(|busy| busy.set(false));
        }
    }
    let _reset = Reset;
    Some(action())
}
/// What [`AllocTrackBytes`] does: the zones of [`Memory::set_allocation_zones`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AllocationAction {
    Alloc,
    AllocZeroed,
    Dealloc,
    Realloc,
}
impl AllocationAction {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Alloc => "alloc",
            Self::AllocZeroed => "alloc_zeroed",
            Self::Dealloc => "dealloc",
            Self::Realloc => "realloc",
        }
    }
}

/// Runs `inner` (the allocation) in a zone of [`Memory::set_allocation_zones`]. The zone begins and ends in the guard of
/// the allocator: what they allocate (a profiler allocates) has no zone, and is not recorded again.
fn zone<T>(action: AllocationAction, inner: impl FnOnce() -> T) -> T {
    let Some((begin, end)) = ZONES.get().filter(|_| ZONES_ON.load(Ordering::Relaxed)) else {
        return inner();
    };
    let begun = record(|| begin(action)).unwrap_or(false);
    let result = inner();
    if begun {
        let _ = record(end);
    }
    result
}

fn emit(action: &'static str, address: usize, size: usize) {
    if let Some(hook) = HOOK.get() {
        let _ = record(|| hook(action, address, size));
    }
}

impl Memory {
    /// Installs a callback for allocation events. The first callback wins.
    pub fn set_allocation_hook(self, hook: fn(&'static str, usize, usize)) -> bool {
        HOOK.set(hook).is_ok()
    }
    /// Puts each allocation, free and reallocation of [`AllocTrackBytes`] in a zone (ex: of a profiler): `begin` begins one
    /// and returns whether it did, `end` ends it. The first call wins.
    ///
    /// Both run in the guard of the allocator: what they allocate has no zone. `begin` must not wait for something the
    /// thread may hold while it allocates (ex: the lock of the profiler, which allocates): return `false` instead.
    pub fn set_allocation_zones(self, begin: fn(AllocationAction) -> bool, end: fn()) -> bool {
        ZONES.set((begin, end)).is_ok()
    }
    /// Turns the zones of [`Memory::set_allocation_zones`] on or off (by default: they would also show the allocations of
    /// the profiler, while it records).
    pub fn enable_allocation_zones(self, enabled: bool) {
        ZONES_ON.store(enabled, Ordering::Relaxed);
    }
    pub fn allocation_zones_enabled(self) -> bool {
        ZONES_ON.load(Ordering::Relaxed)
    }
    /// Number of successful allocations since the process started tracking: only grows.
    pub fn total_allocations(self) -> usize {
        TOTAL_ALLOCATIONS.load(Ordering::Relaxed)
    }
    /// Sum of bytes requested from successful allocations and growth reallocations: only grows.
    pub fn total_bytes(self) -> usize {
        TOTAL_BYTES.load(Ordering::Relaxed)
    }
    /// Number of successful reallocations (each one that grows or shrinks an allocation): only grows. Not in
    /// [`Memory::total_allocations`].
    pub fn total_reallocations(self) -> usize {
        TOTAL_REALLOCATIONS.load(Ordering::Relaxed)
    }
    /// Number of tracked allocations not freed yet.
    pub fn active_allocations(self) -> usize {
        ACTIVE_ALLOCATIONS.load(Ordering::Relaxed)
    }
    /// Bytes currently held by tracked allocations.
    pub fn active_bytes(self) -> usize {
        ACTIVE_BYTES.load(Ordering::Relaxed)
    }
    /// The most allocations there were at the same time (see [`Memory::active_allocations`]).
    pub fn peak_active_allocations(self) -> usize {
        PEAK_ACTIVE_ALLOCATIONS.load(Ordering::Relaxed)
    }
    /// The most bytes allocated at the same time (see [`Memory::active_bytes`]).
    pub fn peak_active_bytes(self) -> usize {
        PEAK_ACTIVE_BYTES.load(Ordering::Relaxed)
    }
}

/// Counts successful allocations and bytes. Usable with `#[global_allocator]`.
pub struct AllocTrackBytes<A = AllocDefault>(pub A);
impl<A> AllocTrackBytes<A> {
    pub const fn new(inner: A) -> Self {
        Self(inner)
    }
}
unsafe impl<A: GlobalAlloc> GlobalAlloc for AllocTrackBytes<A> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = zone(AllocationAction::Alloc, || unsafe { self.0.alloc(layout) });
        if !ptr.is_null() {
            TOTAL_ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
            PEAK_ACTIVE_ALLOCATIONS.fetch_max(ACTIVE_ALLOCATIONS.fetch_add(1, Ordering::Relaxed) + 1, Ordering::Relaxed);
            TOTAL_BYTES.fetch_add(layout.size(), Ordering::Relaxed);
            PEAK_ACTIVE_BYTES.fetch_max(ACTIVE_BYTES.fetch_add(layout.size(), Ordering::Relaxed) + layout.size(), Ordering::Relaxed);
            emit("alloc", ptr as usize, layout.size());
        }
        ptr
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let ptr = zone(AllocationAction::AllocZeroed, || unsafe { self.0.alloc_zeroed(layout) });
        if !ptr.is_null() {
            TOTAL_ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
            PEAK_ACTIVE_ALLOCATIONS.fetch_max(ACTIVE_ALLOCATIONS.fetch_add(1, Ordering::Relaxed) + 1, Ordering::Relaxed);
            TOTAL_BYTES.fetch_add(layout.size(), Ordering::Relaxed);
            PEAK_ACTIVE_BYTES.fetch_max(ACTIVE_BYTES.fetch_add(layout.size(), Ordering::Relaxed) + layout.size(), Ordering::Relaxed);
            emit("alloc_zeroed", ptr as usize, layout.size());
        }
        ptr
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        zone(AllocationAction::Dealloc, || unsafe { self.0.dealloc(ptr, layout) });
        ACTIVE_BYTES.fetch_sub(layout.size(), Ordering::Relaxed);
        ACTIVE_ALLOCATIONS.fetch_sub(1, Ordering::Relaxed);
        emit("dealloc", ptr as usize, layout.size());
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let new_ptr = zone(AllocationAction::Realloc, || unsafe { self.0.realloc(ptr, layout, new_size) });
        if !new_ptr.is_null() {
            TOTAL_REALLOCATIONS.fetch_add(1, Ordering::Relaxed);
            if new_size >= layout.size() {
                let growth = new_size - layout.size();
                TOTAL_BYTES.fetch_add(growth, Ordering::Relaxed);
                PEAK_ACTIVE_BYTES.fetch_max(ACTIVE_BYTES.fetch_add(growth, Ordering::Relaxed) + growth, Ordering::Relaxed);
            } else {
                ACTIVE_BYTES.fetch_sub(layout.size() - new_size, Ordering::Relaxed);
            }
            emit("realloc", new_ptr as usize, new_size);
        }
        new_ptr
    }
}

/// Receives allocation events from [`AllocWrite`].
pub trait AllocWriter: Sync {
    fn write(&self, action: &str, address: usize, size: usize);
}
pub struct PrintAlloc;
impl AllocWriter for PrintAlloc {
    fn write(&self, action: &str, address: usize, size: usize) {
        eprintln!("{action} {address:#x} {size} bytes");
    }
}
pub struct LogAlloc;
impl AllocWriter for LogAlloc {
    fn write(&self, action: &str, address: usize, size: usize) {
        hexga_log::info!("{action} {address:#x} {size} bytes");
    }
}

/// Reports allocation operations to a writer.
pub struct AllocWrite<F, A = AllocDefault>(pub F, pub A);
impl<F, A> AllocWrite<F, A> {
    pub const fn new(writer: F, inner: A) -> Self {
        Self(writer, inner)
    }
}
unsafe impl<F: AllocWriter, A: GlobalAlloc> GlobalAlloc for AllocWrite<F, A> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { self.1.alloc(layout) };
        if !ptr.is_null() {
            record(|| self.0.write("alloc", ptr as usize, layout.size()));
        }
        ptr
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { self.1.alloc_zeroed(layout) };
        if !ptr.is_null() {
            record(|| self.0.write("alloc_zeroed", ptr as usize, layout.size()));
        }
        ptr
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        record(|| self.0.write("dealloc", ptr as usize, layout.size()));
        unsafe { self.1.dealloc(ptr, layout) };
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let new_ptr = unsafe { self.1.realloc(ptr, layout, new_size) };
        if !new_ptr.is_null() {
            record(|| self.0.write("realloc", new_ptr as usize, new_size));
        }
        new_ptr
    }
}
pub type AllocPrint<A = AllocDefault> = AllocWrite<PrintAlloc, A>;
pub type AllocLog<A = AllocDefault> = AllocWrite<LogAlloc, A>;
pub type AllocDebug = AllocTrackBytes;

/// Built with `--cfg hexga_global_alloc_debug`: [`AllocDebug`] is the global allocator, for the statistics of [`Memory`].
/// The website builds its examples for the browser with it, unless they have their own `#[global_allocator]`.
#[cfg(hexga_global_alloc_debug)]
#[global_allocator]
static HEXGA_GLOBAL_ALLOCATOR: AllocDebug = AllocTrackBytes::new(System);

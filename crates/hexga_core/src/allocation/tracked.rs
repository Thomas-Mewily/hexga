//! Tracking wrappers for a process global allocator.
use super::Memory;
use std::{
    alloc::{GlobalAlloc, Layout, System},
    backtrace::Backtrace,
    cell::Cell,
    collections::HashMap,
    sync::{
        LazyLock, Mutex, OnceLock,
        atomic::{AtomicUsize, Ordering},
    },
};

pub type AllocDefault = System;

static ALLOCS: AtomicUsize = AtomicUsize::new(0);
static ALLOCATED: AtomicUsize = AtomicUsize::new(0);
static LIVE: AtomicUsize = AtomicUsize::new(0);
static RECORDS: LazyLock<Mutex<HashMap<usize, AllocationRecord>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static HOOK: OnceLock<fn(&'static str, usize, usize)> = OnceLock::new();
thread_local!(static BUSY: Cell<bool> = const { Cell::new(false) });

/// A live allocation and the stack where it was created.
#[derive(Clone, Debug)]
pub struct AllocationRecord {
    pub address: usize,
    pub size: usize,
    pub align: usize,
    pub stacktrace: String,
}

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
    /// Number of successful allocations since the process started tracking.
    pub fn allocation_count(self) -> usize {
        ALLOCS.load(Ordering::Relaxed)
    }
    /// Sum of bytes requested from successful allocations and growth reallocations.
    pub fn allocated_bytes(self) -> usize {
        ALLOCATED.load(Ordering::Relaxed)
    }
    /// Bytes currently held by tracked allocations.
    pub fn live_bytes(self) -> usize {
        LIVE.load(Ordering::Relaxed)
    }
    /// A snapshot of allocations captured by [`AllocStacktrace`].
    pub fn allocations(self) -> Vec<AllocationRecord> {
        record(|| RECORDS.lock().map(|records| records.values().cloned().collect()).unwrap_or_default()).unwrap_or_default()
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
        let ptr = unsafe { self.0.alloc(layout) };
        if !ptr.is_null() {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
            ALLOCATED.fetch_add(layout.size(), Ordering::Relaxed);
            LIVE.fetch_add(layout.size(), Ordering::Relaxed);
            emit("alloc", ptr as usize, layout.size());
        }
        ptr
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { self.0.alloc_zeroed(layout) };
        if !ptr.is_null() {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
            ALLOCATED.fetch_add(layout.size(), Ordering::Relaxed);
            LIVE.fetch_add(layout.size(), Ordering::Relaxed);
            emit("alloc_zeroed", ptr as usize, layout.size());
        }
        ptr
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { self.0.dealloc(ptr, layout) };
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
        emit("dealloc", ptr as usize, layout.size());
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let new_ptr = unsafe { self.0.realloc(ptr, layout, new_size) };
        if !new_ptr.is_null() {
            if new_size >= layout.size() {
                let growth = new_size - layout.size();
                ALLOCATED.fetch_add(growth, Ordering::Relaxed);
                LIVE.fetch_add(growth, Ordering::Relaxed);
            } else {
                LIVE.fetch_sub(layout.size() - new_size, Ordering::Relaxed);
            }
            emit("realloc", new_ptr as usize, new_size);
        }
        new_ptr
    }
}

/// Captures a backtrace for each live allocation.
pub struct AllocStacktrace<A = AllocDefault>(pub A);
impl<A> AllocStacktrace<A> {
    pub const fn new(inner: A) -> Self {
        Self(inner)
    }
}
unsafe impl<A: GlobalAlloc> GlobalAlloc for AllocStacktrace<A> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { self.0.alloc(layout) };
        if !ptr.is_null() {
            record(|| {
                if let Ok(mut records) = RECORDS.lock() {
                    records.insert(
                        ptr as usize,
                        AllocationRecord {
                            address: ptr as usize,
                            size: layout.size(),
                            align: layout.align(),
                            stacktrace: Backtrace::force_capture().to_string(),
                        },
                    );
                }
            });
        }
        ptr
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { self.0.alloc_zeroed(layout) };
        if !ptr.is_null() {
            record(|| {
                if let Ok(mut records) = RECORDS.lock() {
                    records.insert(
                        ptr as usize,
                        AllocationRecord {
                            address: ptr as usize,
                            size: layout.size(),
                            align: layout.align(),
                            stacktrace: Backtrace::force_capture().to_string(),
                        },
                    );
                }
            });
        }
        ptr
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        record(|| {
            if let Ok(mut records) = RECORDS.lock() {
                records.remove(&(ptr as usize));
            }
        });
        unsafe { self.0.dealloc(ptr, layout) };
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let new_ptr = unsafe { self.0.realloc(ptr, layout, new_size) };
        if !new_ptr.is_null() {
            record(|| {
                if let Ok(mut records) = RECORDS.lock() {
                    records.remove(&(ptr as usize));
                    records.insert(
                        new_ptr as usize,
                        AllocationRecord {
                            address: new_ptr as usize,
                            size: new_size,
                            align: layout.align(),
                            stacktrace: Backtrace::force_capture().to_string(),
                        },
                    );
                }
            });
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
pub type AllocDebug = AllocTrackBytes<AllocStacktrace>;

/// Built with `--cfg hexga_global_alloc_debug`: [`AllocDebug`] is the global allocator, for the statistics of [`Memory`].
/// The website builds its examples for the browser with it, unless they have their own `#[global_allocator]`.
#[cfg(hexga_global_alloc_debug)]
#[global_allocator]
static HEXGA_GLOBAL_ALLOCATOR: AllocDebug = AllocTrackBytes::new(AllocStacktrace::new(System));

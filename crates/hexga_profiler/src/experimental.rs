//! The storage of the [`Profiler`](crate::Profiler) singleton. Experimental: it can change.
use super::*;
use hexga_core::singleton::SingletonLazyMutex;

/// What the [`Profiler`] singleton recorded, for all the threads.
///
/// Locked for a short time when a zone begins or ends: don't keep it locked while running profiled code
/// (beginning or ending a zone would wait forever).
pub static PROFILER: SingletonLazyMutex<ProfilerZones> = SingletonLazyMutex::new(ProfilerZones::default);

//! The frame rate and the profiler export of the app.
use super::*;
use hexga::io::{FileSystemFreePath, FileSystemWrite, Fs, IoResult, Path, PathBuf, PathDiagnostics};
use hexga::singleton::SingletonMutex;
use hexga::time::{SinceLaunch, Time};
use hexga_profiler::{Profiler, ProfilerExport, ProfilerZones, Duration};
use std::sync::Once;

/// [`init_profiler_if_needed`] keeps the samples of the profiler for this long (in seconds), so that an export shows the last moments.
const PROFILER_RETENTION_SECS: Duration = Duration::from_secs(10.);
/// The maximum number of samples [`init_profiler_if_needed`] keeps for each zone, in case a zone is very frequent.
const PROFILER_MAX_SAMPLES: usize = 1_000;

/// Makes the [`Profiler`] keep the last [`PROFILER_RETENTION_SECS`], for [`ProfilerEngineExtension::export_files`].
///
/// Only the first call does it: a retention configured after it is kept. Done when an app starts.
pub(super) fn init_profiler_if_needed() {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        Profiler.set_max_history(PROFILER_MAX_SAMPLES);
        Profiler.set_max_age(Some(PROFILER_RETENTION_SECS));
        // Not on the web: the time of the event is read from JavaScript, and wasm-bindgen allocates while it calls
        // JavaScript (it would be called again, from the allocation, and panic). The counts of the allocator still work.
        #[cfg(not(target_arch = "wasm32"))]
        hexga::allocation::Memory.set_allocation_hook(|action, address, size| {
            Profiler.event("alloc", format!("{action} {address:#x} {size} bytes"));
        });
        hexga::log::set_log_hook(|level, target, message| {
            Profiler.event("log", format!("{level:?} {target}: {message}"));
        });
        #[cfg(target_arch = "wasm32")]
        expose_profiler_to_javascript();
    });
}

/// On the web, there is no file system to export the profiler to: the page of the app asks for it, only while it shows it.
/// `window.hexga_profiler_html()` returns the timeline (the `timeline.html` of [`ProfilerEngineExtension::export_files`]),
/// and `window.hexga_profiler_json()` its new data, to show live without reloading the timeline (its `hexga_profiler_update`).
#[cfg(target_arch = "wasm32")]
fn expose_profiler_to_javascript() {
    use wasm_bindgen::{closure::Closure, JsValue};
    let timeline = Closure::<dyn Fn() -> String>::new(|| Profiler.snapshot().to_timeline_html());
    let _ = js_sys::Reflect::set(&js_sys::global(), &JsValue::from_str("hexga_profiler_html"), timeline.as_ref());
    // Kept for the whole app.
    timeline.forget();
    let data = Closure::<dyn Fn() -> String>::new(|| Profiler.snapshot().to_timeline_json());
    let _ = js_sys::Reflect::set(&js_sys::global(), &JsValue::from_str("hexga_profiler_json"), data.as_ref());
    data.forget();
    let allocations = Closure::<dyn Fn() -> String>::new(|| {
        let memory = hexga::allocation::Memory;
        format!("{},{},{}", memory.allocation_count(), memory.allocated_bytes(), memory.live_bytes())
    });
    let _ = js_sys::Reflect::set(&js_sys::global(), &JsValue::from_str("hexga_alloc_stats"), allocations.as_ref());
    allocations.forget();
}

/// What the engine adds to the [`Profiler`] singleton.
pub trait ProfilerEngineExtension {
    /// The frame rate, and the time taken to update and draw, over the last complete second.
    ///
    /// The same for a whole second: it can be shown each frame (ex: in the window title).
    /// Only the frames of an app made with the engine are measured.
    fn frame_stats(&self) -> FrameStats;

    /// Writes what was recorded in a new directory of [`PathDiagnostics::profiler_dir`], named after the launch of the app:
    /// `timeline.html` to see it in a browser, and the raw samples in `samples.tsv`.
    ///
    /// Returns the path of the timeline.
    fn export_files(&self) -> IoResult<PathBuf>;
}

impl ProfilerEngineExtension for Profiler {
    fn frame_stats(&self) -> FrameStats {
        let mut stats = FRAME_COUNTER.get_mut().last.unwrap_or_default();
        stats.budget = frame_budget();
        stats
    }

    fn export_files(&self) -> IoResult<PathBuf> {
        write_profiler(&Fs, Path::profiler_dir(), &self.snapshot())
    }
}

/// The time between two refreshes of the screen of the window (60 Hz if unknown).
fn frame_budget() -> Time {
    let millihertz = WINDOW.try_get_mut().ok().and_then(|window| window.current_monitor()).and_then(|monitor| monitor.refresh_rate_millihertz());
    Time::from_secs(1000.0 / millihertz.filter(|&rate| rate > 0).unwrap_or(60_000) as float)
}

/// Adds a measured duration to the stats of the current second.
pub(super) type FrameRecord = fn(&mut FrameStats, Time);

pub(super) const UPDATE: FrameRecord = |stats, time| {
    stats.ups += 1;
    stats.update = stats.update + time;
};
pub(super) const DRAW: FrameRecord = |stats, time| {
    stats.fps += 1;
    stats.draw = stats.draw + time;
};

pub(super) const EVENT: FrameRecord = |stats, time| stats.event = stats.event + time;
pub(super) const ENGINE: FrameRecord = |stats, time| stats.engine = stats.engine + time;

/// Records a duration in the stats of the current second.
pub(super) fn record_frame_time(record: FrameRecord, duration: Time) {
    // Never panic (it is called in a drop, which can run while unwinding).
    if let Ok(mut counter) = FRAME_COUNTER.try_get_mut() {
        counter.record(record, Time::since_launch(), duration);
    }
}

/// Measures until dropped. The guards must not be nested: the time would be counted twice.
pub(super) struct FrameGuard {
    record: FrameRecord,
    begin: Time,
}

impl FrameGuard {
    pub(super) fn new(record: FrameRecord) -> Self {
        Self { record, begin: Time::since_launch() }
    }
}

impl Drop for FrameGuard {
    fn drop(&mut self) {
        record_frame_time(self.record, Time::since_launch() - self.begin);
    }
}

/// Sums the times of the current second, and keeps the stats of the last complete one.
struct FrameCounter {
    /// When the current second began. `None` before the first measure.
    second_begin: Option<Time>,
    /// `fps` and `ups` count the calls, the times are sums.
    sums: Option<FrameStats>,
    last: Option<FrameStats>,
}

impl FrameCounter {
    const NEW: Self = Self { second_begin: None, sums: None, last: None };

    fn record(&mut self, record: FrameRecord, now: Time, duration: Time) {
        let second_begin = *self.second_begin.get_or_insert(now);
        let elapsed = (now - second_begin).secs();
        if elapsed >= 1.0 {
            let sums = self.sums.take().unwrap_or_default();
            let frames = Ord::max(sums.fps, 1) as float;
            self.last = Some(FrameStats {
                fps: (sums.fps as float / elapsed).round() as usize,
                ups: (sums.ups as float / elapsed).round() as usize,
                draw: sums.draw / frames,
                update: sums.update / Ord::max(sums.ups, 1) as float,
                event: sums.event / frames,
                engine: sums.engine / frames,
                // Known when read: see `frame_budget`.
                budget: Time::default(),
                total: (sums.draw + sums.update + sums.event + sums.engine) / frames,
            });
            self.second_begin = Some(now);
        }
        record(self.sums.get_or_insert_default(), duration);
    }
}

static FRAME_COUNTER: SingletonMutex<FrameCounter> = SingletonMutex::new(FrameCounter::NEW);

/// Writes the export of [`ProfilerEngineExtension::export_files`] in a new directory of `directory`, named after the launch.
/// Returns the path of the timeline.
fn write_profiler(fs: &impl FileSystemWrite, directory: &Path, profiler: &ProfilerZones) -> IoResult<PathBuf> {
    let export = fs.free_path_now_at(directory, "")?;
    fs.write_bytes_at(export.join("samples.tsv"), profiler.to_tsv().into_bytes())?;
    let timeline = export.join("timeline.html");
    fs.write_bytes_at(&timeline, profiler.to_timeline_html().into_bytes())?;
    Ok(timeline)
}

#[cfg(test)]
mod tests {
    use super::*;
    use hexga::io::{FileSystemRead, FsMemory};
    use hexga::time::prelude::*;
    use hexga_profiler::ZoneName;

    #[test]
    fn each_export_has_its_own_directory() {
        let profiler = ProfilerZones::default();
        let mut scopes = &profiler;
        scopes.scope_with(ZoneName::Borrowed("frame/draw"), |_| {});

        let fs = FsMemory::default();
        let launch = TimeOf::<f64>::launch_since_unix_epoch().to_utc_path_name();
        let timeline = write_profiler(&fs, Path::new("diagnostics"), &profiler).expect("export profiler");
        let export = Path::new("diagnostics").join(&launch);
        assert_eq!(timeline, export.join("timeline.html"));
        // A second export doesn't replace the first one.
        let second = write_profiler(&fs, Path::new("diagnostics"), &profiler).expect("export profiler again");
        assert_eq!(second, Path::new("diagnostics").join(format!("{launch}_1")).join("timeline.html"));

        assert_eq!(&*fs.read_bytes_at(export.join("samples.tsv")).unwrap(), profiler.to_tsv().as_bytes());
        assert_eq!(&*fs.read_bytes_at(&timeline).unwrap(), profiler.to_timeline_html().as_bytes());
    }

    #[test]
    fn frame_stats_cover_the_last_complete_second() {
        let mut counter = FrameCounter::NEW;
        let ms = |ms: float| Time::from_secs(ms / 1000.0);
        for frame in 0..60 {
            let now = ms(frame as float * 1000.0 / 60.0);
            counter.record(UPDATE, now, ms(1.0));
            counter.record(DRAW, now, ms(2.0));
            counter.record(EVENT, now, ms(0.5));
            counter.record(ENGINE, now, ms(1.5));
        }
        assert_eq!(counter.last, None);
        counter.record(DRAW, ms(1000.0), ms(2.0));
        let mut stats = counter.last.expect("a complete second");
        assert_eq!((stats.fps, stats.ups), (60, 60));
        let near = |time: Time, expected: float| (time.secs() - expected / 1000.0).abs() < 1e-5;
        assert!(near(stats.draw, 2.0) && near(stats.update, 1.0) && near(stats.event, 0.5) && near(stats.engine, 1.5));
        assert!(near(stats.total, 5.0));
        stats.budget = ms(10.0);
        assert!(near(stats.remaining_budget(), 5.0) && (stats.used_coef().value - 0.5).abs() < 1e-3);
        assert!(stats.to_string().starts_with("60 FPS (draw 2.00 ms) | 60 UPS (update 1.00 ms)"));
    }

    #[test]
    fn only_the_first_init_sets_the_retention() {
        init_profiler_if_needed();
        let max_age = Profiler.snapshot().max_age();
        assert_eq!(max_age, Some(PROFILER_RETENTION_SECS));
        Profiler.set_max_age(None);
        // Only the first call.
        init_profiler_if_needed();
        assert_eq!(Profiler.snapshot().max_age(), None);
    }

    #[test]
    fn a_frame_guard_records_a_frame() {
        drop(FrameGuard::new(DRAW));
        assert!(FRAME_COUNTER.get_mut().sums.is_some_and(|sums| sums.fps >= 1));
    }
}

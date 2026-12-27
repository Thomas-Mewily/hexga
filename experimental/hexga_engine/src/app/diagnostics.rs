//! The frame rate and the profiler exports of the app.
use super::*;
use hexga::io::{FileSystemFreePath, FileSystemProfile, FileSystemWrite, Fs, FsSnapshotLimit, IoError, IoErrorKind, IoResult, Path, PathBuf, PathDiagnostics};
use hexga_graphics::texture::{TexturePacker, TexturePackerExt, TexturePackerSnapshot, TexturePageID};
use hexga::allocation::{AllocationStats, AllocationTracker, Memory};
use hexga_graphics::gpu::{Gpu, GpuMemory, GpuTransferStats};
use hexga::singleton::SingletonMutex;
use hexga::time::{SinceLaunch, Time};
use hexga_profiler::{Profiler, ProfilerExport, ProfilerZones, Duration};
use std::sync::Once;

/// [`init_profiler_if_needed`] keeps the samples of the profiler for this long (in seconds), so that an export shows the last moments.
const PROFILER_RETENTION_SECS: Duration = Duration::from_secs(10.);
/// The maximum number of samples [`init_profiler_if_needed`] keeps for each zone, in case a zone is very frequent.
const PROFILER_MAX_SAMPLES: usize = 1_024;

/// Counts the allocations, for [`FrameStats::memory`]. Already in `hexga_core` with `--cfg hexga_global_alloc_debug`.
#[cfg(all(feature = "cpu_track_alloc", not(hexga_global_alloc_debug)))]
#[global_allocator]
static GLOBAL_ALLOCATOR: hexga::allocation::AllocDebug = hexga::allocation::AllocTrackBytes::new(std::alloc::System);

#[cfg(feature = "cpu_track_alloc")]
thread_local! {
    /// The zone of the allocation being made by the thread (see [`init_profiler_if_needed`]): never more than one, the
    /// allocations made in it have none.
    static ALLOCATION_ZONE: std::cell::Cell<Option<hexga_profiler::ProfilerGlobalGuard>> = const { std::cell::Cell::new(None) };
}

/// Makes the [`Profiler`] keep the last [`PROFILER_RETENTION_SECS`], for [`ProfilerEngineExtension::export_files`].
///
/// Only the first call does it: a retention configured after it is kept. Done when an app starts.
pub(super) fn init_profiler_if_needed() {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        Profiler.set_max_history(PROFILER_MAX_SAMPLES);
        Profiler.set_max_age(Some(PROFILER_RETENTION_SECS));
        // Once asked with `Memory.enable_allocation_zones(true)`: each allocation, free and reallocation in a zone of the profiler
        // (`alloc`, `alloc_zeroed`, `dealloc`, `realloc`), in the zone where it happens. None while the profiler is in use:
        // it allocates. The clock read once first: its first read, on the web, calls JavaScript in a way that allocates.
        #[cfg(feature = "cpu_track_alloc")]
        {
            let _ = Time::since_launch();
            hexga::allocation::Memory.set_allocation_zones(
                |action| match Profiler.try_scope(action.name()) {
                    Some(guard) => {
                        ALLOCATION_ZONE.with(|zone| zone.set(Some(guard)));
                        true
                    }
                    None => false,
                },
                || drop(ALLOCATION_ZONE.with(|zone| zone.take())),
            );
        }
        hexga::log::set_log_hook(|level, target, message| {
            Profiler.event("log", format!("{level:?} {target}: {message}"));
            DebugMenu::log(level, target, message);
        });
        #[cfg(target_arch = "wasm32")]
        expose_profiler_to_javascript();
    });
}

/// The directory that [`ProfilerEvent::FileSystem`] exports without one: the current directory of [`Fs`].
fn file_system_root() -> PathBuf {
    Fs.current_dir().to_path_buf()
}

/// The pixels of the pages of the [`TexturePacker`] read back from the gpu, by id: a browser can't wait for the gpu, so they
/// are read in the background (see [`texture_page_rgba`]).
#[cfg(target_arch = "wasm32")]
#[derive(Default)]
struct PagePixels {
    /// The rgba bytes of the last read, and when it ended.
    last: Option<(Vec<u8>, Time)>,
    /// A read is running.
    reading: bool,
}
#[cfg(target_arch = "wasm32")]
thread_local! {
    static PAGE_PIXELS: std::cell::RefCell<std::collections::HashMap<TexturePageID, PagePixels>> = Default::default();
}

/// The rgba bytes of a page of the [`TexturePacker`], its top row first, read back from the gpu less than a second ago.
///
/// `None` while they are read (the page asks again a bit later), or when the page doesn't exist or can't be read back (see
/// [`TexturePage::read_back_then`](hexga_graphics::texture::TexturePage::read_back_then)).
#[cfg(target_arch = "wasm32")]
fn texture_page_rgba(id: TexturePageID) -> Option<Vec<u8>> {
    let now = Time::since_launch();
    let start = PAGE_PIXELS.with_borrow_mut(|pages| {
        let page = pages.entry(id).or_default();
        if let Some((rgba, read)) = &page.last
            && (now - *read).secs() < 1.0
        {
            return Err(rgba.clone());
        }
        Ok(!std::mem::replace(&mut page.reading, true))
    });
    let start = match start {
        Err(rgba) => return Some(rgba),
        Ok(start) => start,
    };
    if start {
        let Some(page) = TexturePacker.page(id) else {
            PAGE_PIXELS.with_borrow_mut(|pages| pages.remove(&id));
            return None;
        };
        page.read_back_then(move |image| {
            let rgba = image.ok().map(|image| image.pixels().iter().flat_map(|pixel| [pixel.r, pixel.g, pixel.b, pixel.a]).collect());
            PAGE_PIXELS.with_borrow_mut(|pages| {
                let page = pages.entry(id).or_default();
                page.reading = false;
                if let Some(rgba) = rgba {
                    page.last = Some((rgba, Time::since_launch()));
                }
            });
        });
    }
    None
}

/// On the web, there is no file system to export the profiler to: the page of the app asks for it, only while it shows it.
/// `window.hexga_profiler_html()` returns the timeline (the `timeline.html` of [`ProfilerEngineExtension::export_files`]),
/// and `window.hexga_profiler_json(begin, end)` its new data, to show live without reloading the timeline (its
/// `hexga_profiler_update`): only between `begin` and `end` (in seconds since the app started, each optional), what the
/// timeline shows (see [`ProfilerExport::to_timeline_json_between`]).
#[cfg(target_arch = "wasm32")]
fn expose_profiler_to_javascript() {
    use wasm_bindgen::{closure::Closure, JsValue};
    let timeline = Closure::<dyn Fn() -> String>::new(|| Profiler.snapshot().to_timeline_html());
    let _ = js_sys::Reflect::set(&js_sys::global(), &JsValue::from_str("hexga_profiler_html"), timeline.as_ref());
    // Kept for the whole app.
    timeline.forget();
    let data = Closure::<dyn Fn(Option<f64>, Option<f64>) -> String>::new(|begin: Option<f64>, end: Option<f64>| {
        let seconds = |time: Option<f64>| time.map(|time| Duration::from_secs(time as _));
        Profiler.snapshot().to_timeline_json_between(seconds(begin), seconds(end))
    });
    let _ = js_sys::Reflect::set(&js_sys::global(), &JsValue::from_str("hexga_profiler_json"), data.as_ref());
    data.forget();
    // The allocations of the memory (`hexga_alloc_stats()`) and of the gpu (`hexga_gpu_stats()`), in json: see `memory_stats_json`
    // and `gpu_stats_json`.
    let total_frames = || FRAME_COUNTER.try_get_mut().map_or(0, |counter| counter.total_frames);
    let allocations = Closure::<dyn Fn() -> String>::new(move || memory_stats_json(total_frames()));
    let _ = js_sys::Reflect::set(&js_sys::global(), &JsValue::from_str("hexga_alloc_stats"), allocations.as_ref());
    allocations.forget();
    let gpu = Closure::<dyn Fn() -> String>::new(move || gpu_stats_json(total_frames()));
    let _ = js_sys::Reflect::set(&js_sys::global(), &JsValue::from_str("hexga_gpu_stats"), gpu.as_ref());
    gpu.forget();
    // The frames per second and where their time goes (`hexga_frame_stats()`), and what they draw (`hexga_draw_stats()`), in json:
    // see `frame_stats_json` and `draw_stats_json`.
    let frames = Closure::<dyn Fn() -> String>::new(|| frame_stats_json(&frame_stats()));
    let _ = js_sys::Reflect::set(&js_sys::global(), &JsValue::from_str("hexga_frame_stats"), frames.as_ref());
    frames.forget();
    let draws = Closure::<dyn Fn() -> String>::new(move || draw_stats_json(&last_frame_draw_stats(), &frame_stats().draw_stats, total_frames()));
    let _ = js_sys::Reflect::set(&js_sys::global(), &JsValue::from_str("hexga_draw_stats"), draws.as_ref());
    draws.forget();

    // The file system: `hexga_fs_html(contents)` gives its page (see `FsSnapshot::to_html`), with the content of the small files
    // if `contents` (for a page that can't read them later), `hexga_fs_json()` its new data, without the content of the files:
    // `hexga_fs_read(path)` reads one when the page shows it.
    let set = |name: &str, value: &JsValue| {
        let _ = js_sys::Reflect::set(&js_sys::global(), &JsValue::from_str(name), value);
    };
    let snapshot = |limit| Fs.snapshot_at(file_system_root(), limit);
    let fs_html = Closure::<dyn Fn(Option<bool>) -> Option<String>>::new(move |contents: Option<bool>| {
        let limit = if contents == Some(true) { FsSnapshotLimit::default() } else { FsSnapshotLimit::TREE };
        snapshot(limit).ok().map(|snapshot| snapshot.to_html())
    });
    set("hexga_fs_html", fs_html.as_ref());
    fs_html.forget();
    let fs_json = Closure::<dyn Fn() -> Option<String>>::new(move || snapshot(FsSnapshotLimit::TREE).ok().map(|snapshot| snapshot.to_json()));
    set("hexga_fs_json", fs_json.as_ref());
    fs_json.forget();
    let fs_read = Closure::<dyn Fn(String) -> Option<Vec<u8>>>::new(|path: String| {
        use hexga::io::FileSystemRead;
        Fs.read_bytes_at(path).ok().map(|bytes| bytes.into_owned())
    });
    set("hexga_fs_read", fs_read.as_ref());
    fs_read.forget();

    // The texture packer: `hexga_texture_packer_html()` gives its page (see `TexturePackerSnapshot::to_html`),
    // `hexga_texture_packer_json()` its new data, and `hexga_texture_page_rgba(id)` the pixels of a page when the page shows it.
    let packer_html = Closure::<dyn Fn() -> String>::new(|| TexturePacker.snapshot().to_html(|_| None));
    set("hexga_texture_packer_html", packer_html.as_ref());
    packer_html.forget();
    let packer_json = Closure::<dyn Fn() -> String>::new(|| TexturePacker.snapshot().to_json(|_| None));
    set("hexga_texture_packer_json", packer_json.as_ref());
    packer_json.forget();
    let page_rgba = Closure::<dyn Fn(f64) -> Option<Vec<u8>>>::new(|id: f64| texture_page_rgba(id as TexturePageID));
    set("hexga_texture_page_rgba", page_rgba.as_ref());
    page_rgba.forget();
}

/// The counts of an [`AllocationTracker`], as the fields of a json object. Named: the page of the website doesn't depend on
/// their order.
fn allocation_json_fields(stats: &AllocationStats) -> String {
    format!(
        r#""cumulative_allocations":{},"cumulative_bytes":{},"cumulative_reallocations":{},"active_allocations":{},"active_bytes":{},"peak_active_allocations":{},"peak_active_bytes":{}"#,
        stats.cumulative_allocations,
        stats.cumulative_bytes,
        stats.cumulative_reallocations,
        stats.active_allocations,
        stats.active_bytes,
        stats.peak_active_allocations,
        stats.peak_active_bytes,
    )
}

/// The frames of the last second in json, the times in milliseconds: what the website shows. `fps` is `0` before a whole second.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn frame_stats_json(stats: &FrameStats) -> String {
    let ms = |time: Duration| time.secs() as f64 * 1000.;
    format!(
        r#"{{"fps":{},"ups":{},"total_ms":{},"draw_ms":{},"update_ms":{},"event_ms":{},"engine_ms":{},"interval_ms":{},"budget_ms":{}}}"#,
        stats.fps,
        stats.ups,
        ms(stats.total),
        ms(stats.draw),
        ms(stats.update),
        ms(stats.event),
        ms(stats.engine),
        ms(stats.interval),
        ms(stats.budget),
    )
}

/// The counts of [`DrawStats`], as a json object. Named: the page of the website doesn't depend on their order.
fn draw_stats_json_object(stats: &DrawStats) -> String {
    format!(
        r#"{{"draw_calls":{},"mesh_draws":{},"clears":{},"vertices":{},"indices":{},"mesh_vertices":{},"mesh_indices":{},"shaders":{},"shader_changes":{},"textures":{},"texture_changes":{},"targets":{},"target_changes":{}}}"#,
        stats.draw_calls,
        stats.mesh_draws,
        stats.clears,
        stats.vertices,
        stats.indices,
        stats.mesh_vertices,
        stats.mesh_indices,
        stats.shaders,
        stats.shader_changes,
        stats.textures,
        stats.texture_changes,
        stats.targets,
        stats.target_changes,
    )
}

/// What the last frame drew (`frame`), and the busiest frame of the last second (`second_max`), in json: what the website shows.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn draw_stats_json(frame: &DrawStats, second_max: &DrawStats, total_frames: usize) -> String {
    format!(r#"{{"frame":{},"second_max":{},"total_frames":{total_frames}}}"#, draw_stats_json_object(frame), draw_stats_json_object(second_max))
}

/// The allocations of the [`Memory`] in json, with the frames drawn (for the allocations per frame): what the website shows.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn memory_stats_json(total_frames: usize) -> String {
    format!("{{{},\"total_frames\":{total_frames}}}", allocation_json_fields(&Memory.allocation_stats()))
}

/// The allocations of the gpu in json (all of them, then the `buffers` and the `textures`, see [`GpuMemory`]), what was
/// sent to it and read back from it (see [`Gpu::transfer_stats`]), and the frames drawn: what the website shows.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn gpu_stats_json(total_frames: usize) -> String {
    let transfers = Gpu.transfer_stats();
    format!(
        r#"{{{},"buffers":{{{}}},"textures":{{{}}},"cumulative_uploads":{},"cumulative_uploaded_bytes":{},"cumulative_downloads":{},"cumulative_downloaded_bytes":{},"total_frames":{total_frames}}}"#,
        allocation_json_fields(&Gpu.allocation_stats()),
        allocation_json_fields(&GpuMemory::Buffers.allocation_stats()),
        allocation_json_fields(&GpuMemory::Textures.allocation_stats()),
        transfers.cumulative_uploads,
        transfers.cumulative_uploaded_bytes,
        transfers.cumulative_downloads,
        transfers.cumulative_downloaded_bytes,
    )
}

/// Exports what a profiler recorded (see [`ProfilerEvent`]), in the directory of its kind in [`PathDiagnostics::run_dir`]:
/// every export of a run is in the same directory, however long they take.
/// Returns the path of the page that shows it (or of the summary of the allocations).
///
/// Done by the engine when it gets the event, before the app.
pub fn export_profiler(event: &ProfilerEvent) -> IoResult<PathBuf> {
    match event {
        ProfilerEvent::Timeline { begin, end } => write_profiler(&Fs, Path::profiler_dir(), &Profiler.snapshot(), *begin, *end),
        ProfilerEvent::Allocations => export_allocations().map(|dir| dir.join("summary.txt")),
        ProfilerEvent::FileSystem { dir } => {
            let dir = dir.clone().unwrap_or_else(file_system_root);
            write_file_system(&Fs, Path::file_system_dir(), &Fs.snapshot_at(dir, FsSnapshotLimit::default())?)
        }
        ProfilerEvent::TexturePacker { page, outlines } => {
            let snapshot = TexturePacker.snapshot();
            let snapshot = match page {
                Some(id) if snapshot.page(*id).is_none() => return Err(IoError::new(IoErrorKind::NotFound, format!("the texture packer has no page {id}: see `TexturePacker.page_ids()`"))),
                Some(id) => snapshot.only(*id),
                None => snapshot,
            };
            write_texture_packer(&Fs, Path::texture_packer_dir(), &snapshot, *outlines)
        }
        _ => Err(IoError::new(IoErrorKind::Unsupported, "this profiler can't be exported")),
    }
}

/// What the engine adds to the [`Profiler`] singleton.
pub trait ProfilerEngineExtension {
    /// Writes what was recorded in [`PathDiagnostics::profiler_dir`] (`profiler_1`, `profiler_2`... for the next exports):
    /// `timeline.html` to see it in a browser, and the raw samples in `samples.tsv`.
    ///
    /// Returns the path of the timeline.
    fn export_files(&self) -> IoResult<PathBuf>;
}

impl ProfilerEngineExtension for Profiler {
    fn export_files(&self) -> IoResult<PathBuf> {
        write_profiler(&Fs, Path::profiler_dir(), &self.snapshot(), None, None)
    }
}

/// The measurements of the last complete second, with the current display's frame budget.
/// Returns zero counts until a complete second has been measured.
pub fn frame_stats() -> FrameStats {
    let mut stats = FRAME_COUNTER.get_mut().last.unwrap_or_default();
    stats.budget = frame_budget();
    stats
}

/// The measurements of the last complete second, without the budget. `None` until a complete second has been measured.
pub(super) fn last_second_stats() -> Option<FrameStats> {
    FRAME_COUNTER.get_mut().last
}

/// The time between two refreshes of the screen of the window (60 Hz if unknown).
pub(super) fn frame_budget() -> Time {
    let millihertz = CurrentWindow::try_with(|window| window.current_monitor()).flatten().and_then(|monitor| monitor.refresh_rate_millihertz());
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

/// What the frame drew, once the app drew it: see [`last_frame_draw_stats`].
pub(super) fn record_draw_stats(stats: DrawStats) {
    if let Ok(mut counter) = FRAME_COUNTER.try_get_mut() {
        counter.last_draw = stats;
        counter.second_draw = counter.second_draw.max(stats);
    }
}

/// What the last frame drew: its draw calls, vertices, indices, shaders... ([`Draw.draw_stats()`](GetDrawStats::draw_stats)
/// gives the ones of the current frame so far, and [`frame_stats`] the busiest frame of the last second).
pub fn last_frame_draw_stats() -> DrawStats {
    FRAME_COUNTER.try_get_mut().map_or_else(|_| DrawStats::default(), |counter| counter.last_draw)
}

/// The app asks for a frame: see [`FrameCounter::interval`].
pub(crate) fn draw_requested() {
    if let Ok(mut counter) = FRAME_COUNTER.try_get_mut() {
        counter.draw_requested.get_or_insert(Time::since_launch());
    }
}

/// Since when the app waits for the frame it asked for, if it waits for one.
pub(super) fn draw_requested_since() -> Option<Time> {
    FRAME_COUNTER.try_get_mut().ok().and_then(|counter| counter.draw_requested)
}

/// A frame begins.
pub(super) fn draw_begins() {
    if let Ok(mut counter) = FRAME_COUNTER.try_get_mut() {
        counter.draw_begins(Time::since_launch());
    }
}

/// The frame is presented.
pub(super) fn draw_ends() {
    if let Ok(mut counter) = FRAME_COUNTER.try_get_mut() {
        counter.draw_end = Some(Time::since_launch());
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
    /// When the last frame began.
    draw_begin: Option<Time>,
    draw_end: Option<Time>,
    /// The first time the app asked for a frame since then.
    draw_requested: Option<Time>,
    /// How many [`FrameStats::interval`] are in `sums`.
    intervals: usize,
    /// The frames drawn since the app started.
    total_frames: usize,
    /// What was counted when the current second began.
    second_counts: Option<AllocationCounts>,
    /// What the last frame drew.
    last_draw: DrawStats,
    /// The most of each count of the frames of the current second.
    second_draw: DrawStats,
    /// The times of the current frame, summed like `sums`.
    frame: Option<FrameStats>,
    /// The times of the last frames: see [`FrameHistory::get`].
    history: Option<FrameHistory>,
}

/// The number of frames in a [`FrameHistory`]: 4 seconds at 60 frames per second.
pub const FRAME_HISTORY: usize = 240;

/// Where the time of one frame went: see [`FrameHistory`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameTimes {
    /// The time of the app to draw.
    pub draw: Duration,
    /// The time of the app to update: all its updates since the previous frame.
    pub update: Duration,
    /// The time of the app to handle the other events.
    pub event: Duration,
    /// The time of the engine itself, without the wait for the screen.
    pub engine: Duration,
    /// From the previous frame to this one, waits included: `0` when unknown (after a pause, or when the app only draws from
    /// time to time).
    pub interval: Duration,
}
impl FrameTimes {
    /// The work of the frame: [`Self::draw`], [`Self::update`], [`Self::event`] and [`Self::engine`], without the waits.
    pub fn total(&self) -> Duration {
        self.draw + self.update + self.event + self.engine
    }
}

/// The times of the last [`FRAME_HISTORY`] frames, to show them like a timeline: see [`Self::get`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameHistory {
    frames: [FrameTimes; FRAME_HISTORY],
    len: usize,
    /// Where the next frame goes.
    next: usize,
}
impl FrameHistory {
    fn new() -> Self {
        Self { frames: [FrameTimes::default(); FRAME_HISTORY], len: 0, next: 0 }
    }
    fn push(&mut self, frame: FrameTimes) {
        self.frames[self.next] = frame;
        self.next = (self.next + 1) % FRAME_HISTORY;
        self.len = Ord::min(self.len + 1, FRAME_HISTORY);
    }
    /// The last frames drawn, without the current one: empty before the second one.
    pub fn get() -> Self {
        FRAME_COUNTER.try_get_mut().ok().and_then(|counter| counter.history).unwrap_or_else(Self::new)
    }
    /// The number of frames.
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    /// The frames, the oldest one first.
    pub fn iter(&self) -> impl Iterator<Item = &FrameTimes> + Clone {
        let start = (self.next + FRAME_HISTORY - self.len) % FRAME_HISTORY;
        (0..self.len).map(move |i| &self.frames[(start + i) % FRAME_HISTORY])
    }
}

/// What the memory and the gpu counted at one moment: see [`FrameStats::memory`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct AllocationCounts {
    memory: AllocationStats,
    gpu: AllocationStats,
    gpu_transfers: GpuTransferStats,
}

impl AllocationCounts {
    fn now() -> Self {
        Self { memory: Memory.allocation_stats(), gpu: Gpu.allocation_stats(), gpu_transfers: Gpu.transfer_stats() }
    }

    /// What was counted between `begin` and `self`, `elapsed` seconds apart, for one second.
    fn per_second(self, begin: Self, elapsed: float) -> Self {
        let scale = |count: usize| (count as f64 / elapsed as f64).round() as usize;
        let allocations = |now: AllocationStats, begin| {
            let between = now.since(begin);
            AllocationStats {
                cumulative_allocations: scale(between.cumulative_allocations),
                cumulative_bytes: scale(between.cumulative_bytes),
                cumulative_reallocations: scale(between.cumulative_reallocations),
                ..between
            }
        };
        let transfers = self.gpu_transfers.since(begin.gpu_transfers);
        Self {
            memory: allocations(self.memory, begin.memory),
            gpu: allocations(self.gpu, begin.gpu),
            gpu_transfers: GpuTransferStats {
                cumulative_uploads: scale(transfers.cumulative_uploads),
                cumulative_uploaded_bytes: scale(transfers.cumulative_uploaded_bytes),
                cumulative_downloads: scale(transfers.cumulative_downloads),
                cumulative_downloaded_bytes: scale(transfers.cumulative_downloaded_bytes),
            },
        }
    }
}

impl FrameCounter {
    const NEW: Self = Self { second_begin: None, sums: None, last: None, draw_begin: None, draw_end: None, draw_requested: None, intervals: 0, total_frames: 0, second_counts: None, last_draw: DrawStats::ZERO, second_draw: DrawStats::ZERO, frame: None, history: None };

    fn draw_begins(&mut self, now: Time) {
        if self.total_frames == 0 {
            // The time to start (the window, the gpu, the app...) is not the one of a frame.
            *self = Self::NEW;
        }
        self.total_frames += 1;
        let begin = self.draw_begin.replace(now);
        let end = self.draw_end.take();
        let mut frame_interval = Duration::default();
        if let (Some(begin), Some(requested)) = (begin, self.draw_requested.take())
            && let Some(interval) = Self::interval(begin, end.unwrap_or(begin), requested, now)
        {
            let sums = self.sums.get_or_insert_default();
            sums.interval = sums.interval + interval;
            self.intervals += 1;
            frame_interval = interval;
        }
        // The previous frame is over: with the time from it to this one.
        if let Some(frame) = self.frame.take() {
            let times = FrameTimes { draw: frame.draw, update: frame.update, event: frame.event, engine: frame.engine, interval: frame_interval };
            self.history.get_or_insert_with(FrameHistory::new).push(times);
        }
    }

    /// The time taken by a frame that begins `now`, `requested` by the app after the previous one began.
    ///
    /// From the `begin` of the previous frame if it was asked before its `end`, or right after (the app draws continuously), else from the request: the time
    /// where the app had nothing to draw doesn't count. `None` if the frames were stopped (hidden tab, paused...).
    fn interval(begin: Time, end: Time, requested: Time, now: Time) -> Option<Duration> {
        let continuous = (requested - end).secs() < 1.0 / 60.0;
        let interval = now - if continuous { begin } else { requested };
        (interval.secs() < 1.0).then_some(interval)
    }

    fn record(&mut self, record: FrameRecord, now: Time, duration: Time) {
        self.record_with(record, now, duration, AllocationCounts::now);
    }

    /// [`Self::record`], with what the memory and the gpu count now.
    fn record_with(&mut self, record: FrameRecord, now: Time, duration: Time, counts: impl Fn() -> AllocationCounts) {
        if self.second_begin.is_none() {
            self.second_counts = Some(counts());
        }
        let second_begin = *self.second_begin.get_or_insert(now);
        let elapsed = (now - second_begin).secs();
        if elapsed >= 1.0 {
            let sums = self.sums.take().unwrap_or_default();
            let counts = counts();
            let second = counts.per_second(self.second_counts.replace(counts).unwrap_or(counts), elapsed);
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
                interval: sums.interval / Ord::max(std::mem::take(&mut self.intervals), 1) as float,
                total: (sums.draw + sums.update + sums.event + sums.engine) / frames,
                memory: second.memory,
                gpu: second.gpu,
                gpu_transfers: second.gpu_transfers,
                draw_stats: std::mem::take(&mut self.second_draw),
            });
            self.second_begin = Some(now);
        }
        record(self.sums.get_or_insert_default(), duration);
        record(self.frame.get_or_insert_default(), duration);
    }
}

static FRAME_COUNTER: SingletonMutex<FrameCounter> = SingletonMutex::new(FrameCounter::NEW);

/// Writes the counts of the allocations in `summary.txt`, in [`PathDiagnostics::alloc_dir`] (`alloc_1`, `alloc_2`... for the
/// next exports): the ones of the [`Memory`], then the ones of the gpu, starting with `gpu ` (see [`GpuMemory`] and
/// [`Gpu::transfer_stats`]). Returns the directory.
pub fn export_allocations() -> IoResult<PathBuf> {
    write_allocations(&Fs, Path::alloc_dir())
}

fn write_allocations(fs: &impl FileSystemWrite, directory: &Path) -> IoResult<PathBuf> {
    let export = fs.free_path_incremented_at(directory)?;
    let mut summary = String::new();
    allocation_lines(&mut summary, "", &Memory.allocation_stats());
    allocation_lines(&mut summary, "gpu ", &Gpu.allocation_stats());
    allocation_lines(&mut summary, "gpu buffers ", &GpuMemory::Buffers.allocation_stats());
    allocation_lines(&mut summary, "gpu textures ", &GpuMemory::Textures.allocation_stats());
    let transfers = Gpu.transfer_stats();
    summary.push_str(&format!(
        "gpu cumulative uploads\t{}\ngpu cumulative uploaded bytes\t{}\ngpu cumulative downloads\t{}\ngpu cumulative downloaded bytes\t{}\n",
        transfers.cumulative_uploads, transfers.cumulative_uploaded_bytes, transfers.cumulative_downloads, transfers.cumulative_downloaded_bytes
    ));
    fs.write_bytes_at(export.join("summary.txt"), summary.into_bytes())?;
    Ok(export)
}

/// The counts of an [`AllocationTracker`], one per line (`<prefix><name>\t<count>`).
fn allocation_lines(summary: &mut String, prefix: &str, stats: &AllocationStats) {
    let lines = [
        ("cumulative allocations", stats.cumulative_allocations),
        ("cumulative bytes", stats.cumulative_bytes),
        ("cumulative reallocations", stats.cumulative_reallocations),
        ("active allocations", stats.active_allocations),
        ("active bytes", stats.active_bytes),
        ("peak active allocations", stats.peak_active_allocations),
        ("peak active bytes", stats.peak_active_bytes),
    ];
    for (name, count) in lines {
        summary.push_str(&format!("{prefix}{name}\t{count}\n"));
    }
}

/// Writes the export of [`ProfilerEngineExtension::export_files`] in `directory`, or the next free one (`directory_1`...):
/// only between `begin` and `end` (see [`ProfilerExport::to_timeline_json_between`]). Returns the path of the timeline.
fn write_profiler(fs: &impl FileSystemWrite, directory: &Path, profiler: &ProfilerZones, begin: Option<Duration>, end: Option<Duration>) -> IoResult<PathBuf> {
    let export = fs.free_path_incremented_at(directory)?;
    fs.write_bytes_at(export.join("samples.tsv"), profiler.to_tsv_between(begin, end).into_bytes())?;
    let timeline = export.join("timeline.html");
    fs.write_bytes_at(&timeline, profiler.to_timeline_html_between(begin, end).into_bytes())?;
    Ok(timeline)
}

/// Writes a snapshot of a file system in `directory`, or the next free one (`directory_1`...): `file_system.html` to see it in a browser, and
/// `file_system.json` (see [`FsSnapshot::to_json`](hexga::io::FsSnapshot::to_json)). Returns the path of the page.
fn write_file_system(fs: &impl FileSystemWrite, directory: &Path, snapshot: &hexga::io::FsSnapshot) -> IoResult<PathBuf> {
    let export = fs.free_path_incremented_at(directory)?;
    fs.write_bytes_at(export.join("file_system.json"), snapshot.to_json().into_bytes())?;
    let page = export.join("file_system.html");
    fs.write_bytes_at(&page, snapshot.to_html().into_bytes())?;
    Ok(page)
}

/// Writes the pages of the texture packer in `directory`, or the next free one (`directory_1`...): `texture_packer.html` to see them in a browser,
/// `texture_packer.json` (see [`TexturePackerSnapshot::to_json`]) and the pixels of each page that can be read back,
/// `page_<id>.png`. With `outlines`, also `page_<id>_outlines.png` (see [`draw_texture_outlines`]). Returns the path of the page.
fn write_texture_packer(fs: &impl FileSystemWrite, directory: &Path, snapshot: &TexturePackerSnapshot, outlines: bool) -> IoResult<PathBuf> {
    use hexga::encoding::Save;
    let export = fs.free_path_incremented_at(directory)?;
    let mut images = std::collections::HashSet::new();
    if hexga_graphics::gpu::Gpu::is_init() {
        for page in &snapshot.pages {
            let Ok(mut image) = page.to_image() else { continue };
            let Ok((png, _)) = image.save_to_bytes_with_extension(Some("png")) else { continue };
            fs.write_bytes_at(export.join(format!("page_{}.png", page.id)), png)?;
            images.insert(page.id);
            if outlines {
                draw_texture_outlines(&mut image, &page.textures);
                let Ok((png, _)) = image.save_to_bytes_with_extension(Some("png")) else { continue };
                fs.write_bytes_at(export.join(format!("page_{}_outlines.png", page.id)), png)?;
            }
        }
    }
    let image = |page: &hexga_graphics::texture::TexturePage| images.contains(&page.id).then(|| format!("page_{}.png", page.id));
    fs.write_bytes_at(export.join("texture_packer.json"), snapshot.to_json(image).into_bytes())?;
    let page = export.join("texture_packer.html");
    fs.write_bytes_at(&page, snapshot.to_html(image).into_bytes())?;
    Ok(page)
}

/// The color of the outline of each texture in a page of the texture packer.
pub(super) const TEXTURE_OUTLINE: Color = Color::rgba(1., 0.75, 0.1, 0.8);

/// Draws an outline of one pixel in `image` (a page of the texture packer), inside the border of each one of its `textures`.
pub(super) fn draw_texture_outlines(image: &mut Image, textures: &[Rect2i]) {
    let color: ColorU8 = Color::rgb(TEXTURE_OUTLINE.r, TEXTURE_OUTLINE.g, TEXTURE_OUTLINE.b).cast_range_into();
    for rect in textures {
        let (min, max) = (rect.pos, rect.pos + rect.size - Vec2i::ONE);
        if max.x < min.x || max.y < min.y {
            continue;
        }
        let across = (min.x..=max.x).flat_map(|x| [vec2i(x, min.y), vec2i(x, max.y)]);
        let along = (min.y..=max.y).flat_map(|y| [vec2i(min.x, y), vec2i(max.x, y)]);
        for pos in across.chain(along) {
            if let Some(pixel) = image.get_mut(pos) {
                *pixel = color;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hexga::io::{FileSystemRead, FsMemory};
    use hexga::time::prelude::*;
    use hexga_profiler::ZoneName;

    #[cfg(feature = "cpu_track_alloc")]
    #[test]
    fn the_allocations_of_the_memory_are_counted() {
        let before = Memory.allocation_stats();
        let bytes = std::hint::black_box(vec![1_u8; 4096]);
        assert!(Memory.allocations_since(before).cumulative_bytes >= bytes.len());
    }

    #[test]
    fn each_export_has_its_own_directory() {
        let profiler = ProfilerZones::default();
        let mut scopes = &profiler;
        scopes.scope_fn_with(ZoneName::Borrowed("frame/draw"), |_| {});

        let fs = FsMemory::default();
        let export = Path::new("diagnostics/run/profiler");
        let timeline = write_profiler(&fs, export, &profiler, None, None).expect("export profiler");
        assert_eq!(timeline, export.join("timeline.html"));
        // A second export doesn't replace the first one.
        let second = write_profiler(&fs, export, &profiler, None, None).expect("export profiler again");
        assert_eq!(second, Path::new("diagnostics/run/profiler_1/timeline.html"));

        assert_eq!(&*fs.read_bytes_at(export.join("samples.tsv")).unwrap(), profiler.to_tsv().as_bytes());
        assert_eq!(&*fs.read_bytes_at(&timeline).unwrap(), profiler.to_timeline_html().as_bytes());
    }

    #[test]
    fn a_timeline_can_be_exported_between_two_times() {
        let profiler = ProfilerZones::default();
        let mut scopes = &profiler;
        scopes.scope_fn_with(ZoneName::Borrowed("frame/draw"), |_| {});
        let fs = FsMemory::default();
        let late = Some(Duration::from_secs(1e9));
        let timeline = write_profiler(&fs, Path::new("diagnostics"), &profiler, late, None).unwrap();
        let samples = fs.read_bytes_at(timeline.with_file_name("samples.tsv")).unwrap();
        // Only the header: nothing so late.
        assert_eq!(samples.iter().filter(|&&byte| byte == b'\n').count(), 1);
        assert_eq!(&*fs.read_bytes_at(&timeline).unwrap(), profiler.to_timeline_html_between(late, None).as_bytes());
    }

    #[test]
    fn a_file_system_is_exported_as_a_page() {
        use hexga::io::FileSystemProfile;
        let fs = FsMemory::default();
        fs.write_bytes_at("save/slot.txt", b"level 3").unwrap();
        let snapshot = fs.snapshot_at("save", FsSnapshotLimit::default()).unwrap();
        let page = write_file_system(&fs, Path::new("diagnostics"), &snapshot).unwrap();
        assert_eq!(page.file_name().unwrap(), "file_system.html");
        assert_eq!(&*fs.read_bytes_at(&page).unwrap(), snapshot.to_html().as_bytes());
        assert_eq!(&*fs.read_bytes_at(page.with_file_name("file_system.json")).unwrap(), snapshot.to_json().as_bytes());
    }

    #[test]
    fn a_texture_packer_is_exported_as_a_page() {
        let fs = FsMemory::default();
        let snapshot = TexturePackerSnapshot::default();
        let page = write_texture_packer(&fs, Path::new("diagnostics"), &snapshot, true).unwrap();
        assert_eq!(&*fs.read_bytes_at(&page).unwrap(), snapshot.to_html(|_| None).as_bytes());
        assert_eq!(&*fs.read_bytes_at(page.with_file_name("texture_packer.json")).unwrap(), b"{\"pages\":[]}");
    }

    #[test]
    fn the_outline_of_a_texture_is_inside_its_border() {
        let empty = ColorU8::rgba(0, 0, 0, 0);
        let mut image = Image::from_fn(vec2i(6, 5), |_| empty);
        draw_texture_outlines(&mut image, &[Rect2i::new(vec2i(1, 1), vec2i(4, 3)), Rect2i::new(vec2i(5, 4), vec2i(3, 3))]);
        let drawn = |x, y| image[vec2i(x, y)] != empty;
        assert!(drawn(1, 1) && drawn(4, 1) && drawn(1, 3) && drawn(4, 3) && drawn(2, 1) && drawn(1, 2));
        assert!(!drawn(2, 2) && !drawn(3, 2) && !drawn(0, 0) && !drawn(5, 1));
        // Cut by the end of the image.
        assert!(drawn(5, 4));
    }

    #[test]
    fn a_missing_texture_page_is_not_exported() {
        let error = export_profiler(&ProfilerEvent::TexturePacker { page: Some(TexturePageID::MAX), outlines: false }).unwrap_err();
        assert_eq!(error.kind(), IoErrorKind::NotFound);
    }

    #[test]
    fn the_shortcut_exports_each_profiler() {
        let names = ProfilerEvent::ALL.iter().map(|event| event_action_zone_name(event)).collect::<Vec<_>>();
        assert_eq!(names, ["timeline", "allocations", "file_system", "texture_packer"]);
    }

    fn event_action_zone_name(event: &ProfilerEvent) -> &'static str {
        super::super::runner::event_action_zone(&AppEventAction::Profiler(event.clone())).1.unwrap()
    }

    #[test]
    fn only_the_frames_asked_by_the_app_have_an_interval() {
        let ms = |ms: float| Time::from_secs(ms / 1000.0);
        let interval = |begin, end, requested, now| FrameCounter::interval(ms(begin), ms(end), ms(requested), ms(now)).map(|time| time.millis().round() as i32);
        // Asked at the end of the previous frame.
        assert_eq!(interval(100.0, 106.0, 105.0, 133.0), Some(33));
        // Even if it was long to draw.
        assert_eq!(interval(100.0, 140.0, 139.0, 150.0), Some(50));
        // Nothing to draw for a while, then drawn at once.
        assert_eq!(interval(100.0, 106.0, 700.0, 710.0), Some(10));
        // Hidden or paused.
        assert_eq!(interval(100.0, 106.0, 105.0, 5000.0), None);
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
    fn the_start_of_the_app_is_not_in_the_frame_stats() {
        let mut counter = FrameCounter::NEW;
        let secs = Time::from_secs;
        counter.record(EVENT, secs(0.9), secs(0.9));
        counter.record(ENGINE, secs(1.5), secs(0.6));
        counter.draw_begins(secs(1.5));
        counter.record(DRAW, secs(1.5), secs(0.002));
        assert_eq!(counter.last, None);
        counter.draw_begins(secs(2.5));
        counter.record(DRAW, secs(2.5), secs(0.002));
        let stats = counter.last.expect("a complete second");
        assert_eq!((stats.fps, stats.event, stats.engine), (1, Time::default(), Time::default()));
    }

    #[test]
    fn frame_stats_have_what_was_allocated_during_the_second() {
        let mut counter = FrameCounter::NEW;
        let counts = |bytes: usize, uploaded: usize| AllocationCounts {
            memory: AllocationStats { cumulative_allocations: bytes / 10, cumulative_bytes: bytes, active_bytes: bytes, ..Default::default() },
            gpu: AllocationStats { cumulative_bytes: bytes * 2, active_bytes: 7, ..Default::default() },
            gpu_transfers: GpuTransferStats { cumulative_uploads: uploaded / 100, cumulative_uploaded_bytes: uploaded, ..Default::default() },
        };
        counter.record_with(DRAW, Time::from_secs(0.0), Time::from_secs(0.001), || counts(1_000, 500));
        // Two seconds: what was counted is halved, for one second.
        counter.record_with(DRAW, Time::from_secs(2.0), Time::from_secs(0.001), || counts(5_000, 4_500));
        let stats = counter.last.expect("a complete second");
        assert_eq!((stats.memory.cumulative_allocations, stats.memory.cumulative_bytes, stats.memory.active_bytes), (200, 2_000, 5_000));
        assert_eq!((stats.gpu.cumulative_bytes, stats.gpu.active_bytes), (4_000, 7));
        assert_eq!((stats.gpu_transfers.cumulative_uploads, stats.gpu_transfers.cumulative_uploaded_bytes), (20, 2_000));
    }

    #[test]
    fn the_website_gets_the_allocations_of_the_memory_and_of_the_gpu() {
        let memory = memory_stats_json(3);
        assert!(memory.starts_with("{\"cumulative_allocations\":") && memory.ends_with(",\"total_frames\":3}"));
        let gpu = gpu_stats_json(4);
        for key in ["\"peak_active_bytes\":", "\"buffers\":{\"cumulative_allocations\":", "\"textures\":{\"cumulative_allocations\":", "\"cumulative_uploaded_bytes\":", "\"cumulative_downloads\":"] {
            assert!(str::contains(&gpu, key), "{key} in {gpu}");
        }
        assert!(gpu.ends_with(",\"total_frames\":4}"));
        assert_eq!(gpu.matches('{').count(), gpu.matches('}').count());
    }

    #[test]
    fn the_allocations_of_the_gpu_are_exported_after_the_ones_of_the_memory() {
        let fs = FsMemory::default();
        let export = write_allocations(&fs, Path::new("diagnostics")).unwrap();
        let summary = String::from_utf8(fs.read_bytes_at(export.join("summary.txt")).unwrap().into_owned()).unwrap();
        let names: Vec<_> = summary.lines().map(|line| line.split('\t').next().unwrap()).collect();
        assert_eq!(names[0], "cumulative allocations");
        assert_eq!(names[7], "gpu cumulative allocations");
        assert_eq!(names[14], "gpu buffers cumulative allocations");
        assert_eq!(names[21], "gpu textures cumulative allocations");
        assert_eq!(names[28..], ["gpu cumulative uploads", "gpu cumulative uploaded bytes", "gpu cumulative downloads", "gpu cumulative downloaded bytes"]);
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


#[cfg(test)]
mod history_tests {
    use super::*;

    #[test]
    fn the_history_keeps_the_last_frames_oldest_first() {
        let mut history = FrameHistory::new();
        let frame = |ms: float| FrameTimes { draw: Duration::from_secs(ms / 1000.), ..Default::default() };
        for i in 0..FRAME_HISTORY + 2 {
            history.push(frame(i as float));
        }
        assert_eq!(history.len(), FRAME_HISTORY);
        let draws: Vec<_> = history.iter().map(|frame| (frame.draw.secs() * 1000.).round() as usize).collect();
        assert_eq!(draws[0], 2);
        assert_eq!(*draws.last().unwrap(), FRAME_HISTORY + 1);
    }
}

#![doc = include_str!("../README.md")]
use std::{
    fmt::{self, Write as _},
    sync::{Once, OnceLock},
};

use hexga_core::{collections::Length, log::ScopeWith, singleton::SingletonMutex, utils::singleton_zst};
use hexga_io::{FileSystemFreePath, FileSystemWrite, Fs, IoResult, Path, PathBuf};
use hexga_profiler::{Profiler, ProfilerZones, ZoneHistory, ZonePath, ZoneTime};
use hexga_time::{SinceLaunch, Time};

pub mod prelude {
    pub use super::traits::*;
    pub use super::{Diagnostics, FrameKind, FrameStats};
}

pub mod traits {
    pub use hexga_core::log::ScopeWith;
}

singleton_zst!(
    /// The diagnostics of the app, all written in [`Self::DIR`]:
    ///
    /// - its frame rate ([`Self::frame_stats`]), measured with [`ScopeWith<FrameKind>`];
    /// - what the profiler recorded ([`Self::export_profiler`]), kept by [`Self::init_if_needed`];
    /// - the file of the logs ([`Self::log_path`]).
    ///
    /// The files are named after the launch of the app (ex: `diagnostics/logs/2026-12-12_14-03-22.log`, in UTC).
    pub struct Diagnostics;
);

impl Diagnostics {
    /// Where the diagnostics are written, in the current directory of [`Fs`].
    pub const DIR: &str = "diagnostics";
    /// Where [`Self::export_profiler`] writes.
    pub const PROFILER_DIR: &str = "diagnostics/profiler";
    /// Where [`Self::log_path`] is.
    pub const LOG_DIR: &str = "diagnostics/logs";
    /// [`Self::init_if_needed`] keeps the samples of the profiler for this long (in seconds), so that an export shows the last moments.
    pub const PROFILER_RETENTION_SECS: f64 = 10.0;
    /// The maximum number of samples [`Self::init_if_needed`] keeps for each zone, in case a zone is very frequent.
    pub const PROFILER_MAX_SAMPLES: usize = 10_000;

    /// Makes the [`Profiler`] keep the last [`Self::PROFILER_RETENTION_SECS`], for [`Self::export_profiler`].
    ///
    /// Only the first call does it: a retention configured after it is kept. Done when an app starts.
    pub fn init_if_needed(self) {
        static INIT: Once = Once::new();
        INIT.call_once(|| {
            Profiler.set_max_history(Self::PROFILER_MAX_SAMPLES);
            Profiler.set_max_age(Some(ZoneTime::from_secs(Self::PROFILER_RETENTION_SECS)));
        });
    }

    /// The file of the logs of this run: `diagnostics/logs/<launch>.log` (incremented if it already exists).
    ///
    /// The same during the whole run: computed the first time.
    pub fn log_path(self) -> PathBuf {
        static PATH: OnceLock<PathBuf> = OnceLock::new();
        PATH.get_or_init(|| Fs.free_path_launch_time_at(Self::LOG_DIR, "log").unwrap_or_else(|_| Path::new(Self::LOG_DIR).join("app.log")))
            .clone()
    }

    /// The frame rate, and the time taken to update and draw, over the last complete second.
    ///
    /// The same for a whole second: it can be shown each frame (ex: in the window title).
    /// The frames are measured with [`ScopeWith<FrameKind>`] (an app made with the engine is measured by it).
    pub fn frame_stats(self) -> FrameStats {
        FRAME_COUNTER.get_mut().last.unwrap_or_default()
    }

    /// Writes what the profiler recorded in a new directory of [`Self::PROFILER_DIR`], named after the launch of the app:
    /// `timeline.html` to see it in a browser, and the raw samples in `samples.tsv`.
    ///
    /// Returns the path of the timeline.
    pub fn export_profiler(self) -> IoResult<PathBuf> {
        write_profiler(&Fs, Path::new(Self::PROFILER_DIR), &Profiler.snapshot())
    }
}

/// What a frame measured by [`Diagnostics`] does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FrameKind {
    Update,
    Draw,
}

/// Measures an update or a draw for [`Diagnostics::frame_stats`], until the guard is dropped.
///
/// ```ignore
/// Diagnostics.scope_with(FrameKind::Draw, |_| draw_the_frame());
/// ```
impl ScopeWith<FrameKind> for Diagnostics {
    type Guard<'a>
        = FrameGuard
    where
        Self: 'a;

    fn scope_guard_with(&mut self, kind: &FrameKind) -> Self::Guard<'_> {
        FrameGuard { kind: *kind, begin: Time::since_launch() }
    }
}

/// Records an update or a draw in [`Diagnostics::frame_stats`] when dropped.
pub struct FrameGuard {
    kind: FrameKind,
    begin: Time,
}

impl Drop for FrameGuard {
    fn drop(&mut self) {
        let now = Time::since_launch();
        // Never panic in a drop (it can run while unwinding).
        if let Ok(mut counter) = FRAME_COUNTER.try_get_mut() {
            counter.record(self.kind, now, now - self.begin);
        }
    }
}

/// The frame rate, and the time taken to update and draw: see [`Diagnostics::frame_stats`].
///
/// Displayed like `60 FPS (draw 1.20 ms) | 60 UPS (update 0.30 ms)`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameStats {
    /// Frames drawn per second.
    pub fps: usize,
    /// Updates per second.
    pub ups: usize,
    /// The average time to draw a frame. For an app made with the engine: its code and the recording of the draw calls,
    /// not the work of the gpu, nor the wait for the screen.
    pub draw: Time,
    /// The average time to update.
    pub update: Time,
}

impl fmt::Display for FrameStats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ms = |time: Time| time.secs() as f64 * 1000.0;
        write!(f, "{} FPS (draw {:.2} ms) | {} UPS (update {:.2} ms)", self.fps, ms(self.draw), self.ups, ms(self.update))
    }
}

/// Counts the frames of the current second, and keeps the stats of the last complete one.
struct FrameCounter {
    /// When the current second began. `None` before the first frame.
    second_begin: Option<Time>,
    draws: usize,
    draw_secs: f64,
    updates: usize,
    update_secs: f64,
    last: Option<FrameStats>,
}

impl FrameCounter {
    const NEW: Self = Self { second_begin: None, draws: 0, draw_secs: 0.0, updates: 0, update_secs: 0.0, last: None };

    fn record(&mut self, kind: FrameKind, now: Time, duration: Time) {
        let second_begin = *self.second_begin.get_or_insert(now);
        let elapsed = (now - second_begin).secs() as f64;
        if elapsed >= 1.0 {
            let average = |total: f64, count: usize| Time::from_secs((total / Ord::max(count, 1) as f64) as _);
            let last = Some(FrameStats {
                fps: (self.draws as f64 / elapsed).round() as usize,
                ups: (self.updates as f64 / elapsed).round() as usize,
                draw: average(self.draw_secs, self.draws),
                update: average(self.update_secs, self.updates),
            });
            *self = Self { second_begin: Some(now), last, ..Self::NEW };
        }
        let duration = duration.secs() as f64;
        match kind {
            FrameKind::Draw => {
                self.draws += 1;
                self.draw_secs += duration;
            }
            FrameKind::Update => {
                self.updates += 1;
                self.update_secs += duration;
            }
        }
    }
}

static FRAME_COUNTER: SingletonMutex<FrameCounter> = SingletonMutex::new(FrameCounter::NEW);

/// Writes the export of [`Diagnostics::export_profiler`] in a new directory of `directory`, named after the launch.
/// Returns the path of the timeline.
fn write_profiler(fs: &impl FileSystemWrite, directory: &Path, profiler: &ProfilerZones) -> IoResult<PathBuf> {
    let export = fs.free_path_now_at(directory, "")?;
    let zones = profiler.traverse().collect::<Vec<_>>();
    fs.write_bytes_at(export.join("samples.tsv"), samples_tsv(&zones).as_bytes())?;
    let timeline = export.join("timeline.html");
    fs.write_bytes_at(&timeline, timeline_html(&zones).as_bytes())?;
    Ok(timeline)
}

/// One row per sample, from the oldest to the newest for each zone. Times in seconds since the app started.
fn samples_tsv(zones: &[(ZonePath, ZoneHistory)]) -> String {
    let mut output = String::from("zone\tmax_history\tmax_age_s\tsample\tbegin_s\tend_s\tduration_s\n");
    for (path, history) in zones {
        let name = path.to_string().replace('\\', "\\\\").replace('\t', "\\t").replace('\n', "\\n").replace('\r', "\\r");
        let max_age = history.max_age().map(|age| age.secs().to_string()).unwrap_or_default();
        if history.is_empty() {
            let _ = writeln!(output, "{name}\t{}\t{max_age}\t\t\t\t", history.max_history());
        }
        for (index, zone) in history.iter().enumerate() {
            let _ = writeln!(output, "{name}\t{}\t{max_age}\t{index}\t{}\t{}\t{}", history.max_history(), zone.begin.secs(), zone.end.secs(), zone.duration().secs());
        }
    }
    output
}

/// A JSON string, also safe inside a `<script>` (no `<`).
fn json_string(output: &mut String, text: &str) {
    output.push('"');
    for c in text.chars() {
        match c {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '<' => output.push_str("\\u003c"),
            c if (c as u32) < 0x20 => {
                let _ = write!(output, "\\u{:04x}", c as u32);
            }
            c => output.push(c),
        }
    }
    output.push('"');
}

/// A page showing the samples on a timeline, with a summary of each zone. The data is embedded: it works offline.
fn timeline_html(zones: &[(ZonePath, ZoneHistory)]) -> String {
    // `{"paths":[{"name":"event/draw","depth":1,"since":null,"maxAge":10}],"zones":[[path, begin, end]]}`, in seconds.
    // `since`: only set when the history is full, its older samples were then dropped.
    let mut data = String::from("{\"paths\":[");
    for (index, (path, history)) in zones.iter().enumerate() {
        if index != 0 {
            data.push(',');
        }
        data.push_str("{\"name\":");
        json_string(&mut data, &path.to_string());
        let seconds = |time: Option<ZoneTime>| time.map_or_else(|| String::from("null"), |time| time.secs().to_string());
        let since = history.iter().next().filter(|_| history.len() >= history.max_history()).map(|zone| zone.begin);
        let _ = write!(data, ",\"depth\":{},\"since\":{},\"maxAge\":{}}}", path.len().saturating_sub(1), seconds(since), seconds(history.max_age()));
    }
    data.push_str("],\"zones\":[");
    let mut first = true;
    for (index, (_, history)) in zones.iter().enumerate() {
        for zone in history {
            if !first {
                data.push(',');
            }
            first = false;
            let _ = write!(data, "[{index},{},{}]", zone.begin.secs(), zone.end.secs());
        }
    }
    data.push_str("]}");
    TIMELINE_HTML.replace("/*PROFILER_DATA*/", &data)
}

const TIMELINE_HTML: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Hexga profiler</title>
<style>
  body { margin: 0; font: 13px system-ui, sans-serif; background: #16181d; color: #d8dce4; }
  header { padding: 10px 16px; border-bottom: 1px solid #2b2f38; }
  header h1 { font-size: 16px; margin: 0 0 4px; }
  header p { margin: 0; color: #8b93a3; }
  #view { position: relative; }
  canvas { display: block; width: 100%; cursor: grab; }
  canvas.dragging { cursor: grabbing; }
  #tip { position: absolute; pointer-events: none; background: #0d0e11ee; border: 1px solid #3a3f4b; padding: 6px 8px;
         border-radius: 4px; white-space: pre; display: none; font: 12px ui-monospace, monospace; }
  table { border-collapse: collapse; margin: 12px 16px 24px; }
  th, td { padding: 3px 12px; text-align: right; border-bottom: 1px solid #2b2f38; font-variant-numeric: tabular-nums; }
  th { color: #8b93a3; font-weight: 600; cursor: pointer; user-select: none; }
  th:first-child, td:first-child { text-align: left; }
  td:first-child span { display: inline-block; width: 10px; height: 10px; margin-right: 6px; border-radius: 2px; }
</style>
</head>
<body>
<header>
  <h1>Hexga profiler</h1>
  <p id="info"></p>
  <p>Wheel: zoom. Drag: move. Double click: see everything. Each row is a nesting depth of the zones.</p>
</header>
<div id="view"><canvas id="timeline"></canvas><div id="tip"></div></div>
<table id="summary"></table>
<script>
const data = /*PROFILER_DATA*/;
const ROW = 20, AXIS = 22;
const canvas = document.getElementById("timeline"), ctx = canvas.getContext("2d"), tip = document.getElementById("tip");
const zones = data.zones.map(([path, begin, end]) => ({ path, begin, end }));
// Loops, not `Math.min(...array)`: it fails with too many samples.
const depth = data.paths.reduce((max, p) => Math.max(max, p.depth), 0) + 1;
const start = zones.reduce((min, z) => Math.min(min, z.begin), Infinity), stop = zones.reduce((max, z) => Math.max(max, z.end), -Infinity);
const span = zones.length ? Math.max(stop - start, 1e-6) : 1;
let view = { begin: zones.length ? start : 0, end: zones.length ? start + span : 1 };

function color(path) {
  let hash = 0;
  for (const c of data.paths[path].name.split("/").pop()) hash = (hash * 31 + c.charCodeAt(0)) | 0;
  return `hsl(${((hash % 360) + 360) % 360}, 55%, 52%)`;
}
function ms(seconds) { return (seconds * 1000).toFixed(3) + " ms (" + seconds.toFixed(6) + " s)"; }
function niceStep(range, count) {
  const raw = range / count, power = Math.pow(10, Math.floor(Math.log10(raw)));
  return [1, 2, 5, 10].map(m => m * power).find(step => step >= raw);
}

function resize() {
  canvas.width = canvas.clientWidth * devicePixelRatio;
  canvas.style.height = (AXIS + depth * ROW + 4) + "px";
  canvas.height = (AXIS + depth * ROW + 4) * devicePixelRatio;
  draw();
}
function x(time) { return (time - view.begin) / (view.end - view.begin) * canvas.clientWidth; }

function draw() {
  ctx.setTransform(devicePixelRatio, 0, 0, devicePixelRatio, 0, 0);
  const width = canvas.clientWidth;
  ctx.clearRect(0, 0, width, canvas.clientHeight);
  // Time axis, in milliseconds and seconds since the first sample.
  const step = niceStep(view.end - view.begin, Math.max(2, width / 160));
  ctx.fillStyle = "#8b93a3"; ctx.strokeStyle = "#2b2f38"; ctx.font = "11px system-ui";
  for (let t = Math.ceil((view.begin - start) / step) * step; start + t <= view.end; t += step) {
    const px = x(start + t);
    ctx.beginPath(); ctx.moveTo(px, AXIS - 6); ctx.lineTo(px, canvas.clientHeight); ctx.stroke();
    const decimals = step < 1e-3 ? 3 : step < 1e-2 ? 1 : 0;
    ctx.fillText(`${(t * 1000).toFixed(decimals)} ms (${t.toFixed(decimals + 3)} s)`, px + 3, 12);
  }
  // The zones: one row per depth.
  ctx.font = "11px system-ui";
  for (const zone of zones) {
    if (zone.end < view.begin || zone.begin > view.end) continue;
    const left = x(zone.begin), w = Math.max(1, x(zone.end) - left), top = AXIS + data.paths[zone.path].depth * ROW;
    ctx.fillStyle = color(zone.path);
    ctx.fillRect(left, top, w, ROW - 2);
    if (w > 30) {
      ctx.save(); ctx.beginPath(); ctx.rect(left, top, w, ROW - 2); ctx.clip();
      ctx.fillStyle = "#0d0e11";
      ctx.fillText(data.paths[zone.path].name.split("/").pop() + " " + ms(zone.end - zone.begin), left + 3, top + 13);
      ctx.restore();
    }
  }
}

function zoneAt(px, py) {
  const row = Math.floor((py - AXIS) / ROW), time = view.begin + px / canvas.clientWidth * (view.end - view.begin);
  const pixel = (view.end - view.begin) / canvas.clientWidth;
  let best = null;
  for (const zone of zones) {
    if (data.paths[zone.path].depth === row && zone.begin - pixel <= time && time <= zone.end + pixel) {
      if (!best || zone.end - zone.begin < best.end - best.begin) best = zone;
    }
  }
  return best;
}

let drag = null;
canvas.addEventListener("wheel", event => {
  event.preventDefault();
  const at = view.begin + event.offsetX / canvas.clientWidth * (view.end - view.begin);
  const scale = Math.exp(event.deltaY * 0.0015);
  const range = Math.min(span * 1.5, Math.max(1e-7, (view.end - view.begin) * scale));
  const ratio = (at - view.begin) / (view.end - view.begin);
  view = { begin: at - ratio * range, end: at - ratio * range + range };
  draw();
}, { passive: false });
canvas.addEventListener("mousedown", event => { drag = { x: event.offsetX, view: { ...view } }; canvas.classList.add("dragging"); });
window.addEventListener("mouseup", () => { drag = null; canvas.classList.remove("dragging"); });
canvas.addEventListener("dblclick", () => { view = { begin: start, end: start + span }; draw(); });
canvas.addEventListener("mousemove", event => {
  if (drag) {
    const shift = (event.offsetX - drag.x) / canvas.clientWidth * (drag.view.end - drag.view.begin);
    view = { begin: drag.view.begin - shift, end: drag.view.end - shift };
    draw();
  }
  const zone = zoneAt(event.offsetX, event.offsetY);
  if (!zone) { tip.style.display = "none"; return; }
  tip.textContent = `${data.paths[zone.path].name}\nduration ${ms(zone.end - zone.begin)}\nbegin    ${ms(zone.begin - start)}`;
  tip.style.display = "block";
  tip.style.left = Math.min(event.offsetX + 14, canvas.clientWidth - tip.offsetWidth - 4) + "px";
  tip.style.top = (event.offsetY + 14) + "px";
});
canvas.addEventListener("mouseleave", () => { tip.style.display = "none"; });
window.addEventListener("resize", resize);

// Summary: one row per zone path.
const stats = data.paths.map((p, path) => ({ path, name: p.name, count: 0, total: 0, min: Infinity, max: 0, first: Infinity }));
for (const zone of zones) {
  const s = stats[zone.path], d = zone.end - zone.begin;
  s.count++; s.total += d; s.min = Math.min(s.min, d); s.max = Math.max(s.max, d); s.first = Math.min(s.first, zone.begin);
}
// The zones don't keep their samples for the same time: each share is over the time its own samples cover.
for (const s of stats) {
  const { since, maxAge } = data.paths[s.path];
  const from = since ?? (maxAge === null ? start : Math.max(start, Math.min(s.first, stop - maxAge)));
  s.share = s.count ? s.total / Math.max(stop - from, 1e-9) : 0;
}
const columns = [
  ["Zone", s => s.name, s => `<span style="background:${color(s.path)}"></span>${s.name.replace(/&/g, "&amp;").replace(/</g, "&lt;")}`],
  ["Samples", s => s.count, s => s.count],
  ["Total", s => s.total, s => ms(s.total)],
  ["Average", s => s.count ? s.total / s.count : 0, s => s.count ? ms(s.total / s.count) : ""],
  ["Min", s => s.count ? s.min : 0, s => s.count ? ms(s.min) : ""],
  ["Max", s => s.max, s => s.count ? ms(s.max) : ""],
  ["Time share", s => s.share, s => s.count ? (s.share * 100).toFixed(1) + " %" : ""],
];
let order = { column: 2, descending: true };
function summary() {
  const [, key] = columns[order.column];
  const rows = [...stats].sort((a, b) => (key(a) < key(b) ? -1 : key(a) > key(b) ? 1 : 0) * (order.descending ? -1 : 1));
  const table = document.getElementById("summary");
  table.innerHTML = "<tr>" + columns.map(([title], i) => `<th data-i="${i}">${title}${i === order.column ? (order.descending ? " ▼" : " ▲") : ""}</th>`).join("") + "</tr>"
    + rows.map(s => "<tr>" + columns.map(([, , cell]) => `<td>${cell(s)}</td>`).join("") + "</tr>").join("");
  table.querySelectorAll("th").forEach(th => th.onclick = () => {
    const i = Number(th.dataset.i);
    order = { column: i, descending: order.column === i ? !order.descending : i !== 0 };
    summary();
  });
}
document.getElementById("info").textContent =
  `${zones.length} samples of ${data.paths.length} zones, over ${ms(zones.length ? span : 0)} (the last moments kept by the profiler). Time share: over the time covered by the samples of each zone.`;
summary();
resize();
</script>
</body>
</html>
"##;

#[cfg(test)]
mod tests {
    use super::*;
    use hexga_io::{FileSystemRead, FsMemory};
    use hexga_profiler::ZoneName;
    use hexga_time::UtcDateTime;

    #[test]
    fn exports_a_timeline_and_the_raw_samples() {
        let profiler = ProfilerZones::with_max_history(2);
        let mut scopes = &profiler;
        for _ in 0..2 {
            scopes.scope_with(ZoneName::Borrowed("frame/draw<script>"), |_| {});
        }

        let fs = FsMemory::default();
        let launch = UtcDateTime::launch().to_path_name();
        let timeline = write_profiler(&fs, Path::new("diagnostics"), &profiler).expect("export profiler");
        let export = Path::new("diagnostics").join(&launch);
        assert_eq!(timeline, export.join("timeline.html"));
        // A second export doesn't replace the first one.
        let second = write_profiler(&fs, Path::new("diagnostics"), &profiler).expect("export profiler again");
        assert_eq!(second, Path::new("diagnostics").join(format!("{launch}_1")).join("timeline.html"));

        let samples = String::from_utf8(fs.read_bytes_at(export.join("samples.tsv")).unwrap().into_owned()).unwrap();
        assert!(samples.starts_with("zone\tmax_history\tmax_age_s\tsample\tbegin_s\tend_s\tduration_s\n"));
        let draws = samples.lines().filter(|line| line.starts_with("frame/draw<script>\t2\t\t")).collect::<Vec<_>>();
        assert_eq!(draws.len(), 2);
        assert!(draws[0].starts_with("frame/draw<script>\t2\t\t0\t") && draws[1].starts_with("frame/draw<script>\t2\t\t1\t"));

        let html = String::from_utf8(fs.read_bytes_at(&timeline).unwrap().into_owned()).unwrap();
        assert!(!str::contains(&html, "/*PROFILER_DATA*/"));
        // The name can't end the script early.
        assert!(str::contains(&html, r#"{"name":"frame/draw\u003cscript>","depth":1,"since":"#));
        assert_eq!(html.matches("<script>").count(), 1);
    }

    #[test]
    fn frame_stats_cover_the_last_complete_second() {
        let mut counter = FrameCounter::NEW;
        let ms = |ms: f64| Time::from_secs((ms / 1000.0) as _);
        for frame in 0..60 {
            counter.record(FrameKind::Update, ms(frame as f64 * 1000.0 / 60.0), ms(1.0));
            counter.record(FrameKind::Draw, ms(frame as f64 * 1000.0 / 60.0), ms(2.0));
        }
        assert_eq!(counter.last, None);
        counter.record(FrameKind::Draw, ms(1000.0), ms(2.0));
        let stats = counter.last.expect("a complete second");
        assert_eq!((stats.fps, stats.ups), (60, 60));
        assert!((stats.draw.secs() as f64 - 0.002).abs() < 1e-5 && (stats.update.secs() as f64 - 0.001).abs() < 1e-5);
        assert!(stats.to_string().starts_with("60 FPS (draw 2.00 ms) | 60 UPS (update 1.00 ms)"));
    }

    #[test]
    fn the_init_and_the_log_path_stay_the_same() {
        Diagnostics.init_if_needed();
        let max_age = Profiler.snapshot().max_age();
        assert_eq!(max_age, Some(ZoneTime::from_secs(Diagnostics::PROFILER_RETENTION_SECS)));
        Profiler.set_max_age(None);
        // Only the first call.
        Diagnostics.init_if_needed();
        assert_eq!(Profiler.snapshot().max_age(), None);

        let log = Diagnostics.log_path();
        assert_eq!(log, Diagnostics.log_path());
        assert!(log.starts_with(Diagnostics::LOG_DIR) && log.extension().unwrap() == "log");
    }

    #[test]
    fn a_frame_guard_records_a_frame() {
        drop(Diagnostics.scope_guard_with(&FrameKind::Draw));
        assert!(FRAME_COUNTER.get_mut().draws >= 1);
    }
}

#![doc = include_str!("../README.md")]

use std::{
    borrow::Cow,
    cell::{Ref, RefCell},
    collections::{HashMap, VecDeque},
    fmt,
    ops::Deref,
    thread::ThreadId,
};

use hexga_core::{
    collections::{Clear, CollectionIndex, First, Get, Last, Length, PopFront, Push},
    log::ScopeWith,
    utils::singleton_zst,
};
use hexga_time::prelude::*;
pub use hexga_time::Duration;

pub mod experimental;
use experimental::PROFILER;

mod export;
pub use export::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{Profiler, ProfilerGlobalGuard, ProfilerGuard, ProfilerZones, Separator, TimelineEvent, Zone, ZoneHistory, ZoneName, ZonePath, Duration, ZoneTraversal};
}

pub mod traits {
    pub use hexga_core::{
        collections::{Clear, First, Get, Last, Length, Push},
        log::ScopeWith,
    };
    pub use super::ProfilerExport;
}

/// The name of one zone. A zone begun with `a/b/c` is 3 nested zones (see [`ZonePath`]).
pub type ZoneName = Cow<'static, str>;

/// `0` is `1`: every recorded zone stays queryable.
fn at_least_one(max_history: usize) -> usize {
    max_history.max(1)
}

/// The id of the current thread, without cloning its handle each time.
fn current_thread() -> ThreadId {
    thread_local!(static ID: ThreadId = std::thread::current().id());
    ID.with(|id| *id)
}

/// The names of nested zones, from the outermost one: `frame/draw` is the zone `draw` inside the zone `frame`.
///
/// Converted from a `/`-separated text, whose empty names are skipped (`frame//draw/` is `frame/draw`),
/// and displayed the same way.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ZonePath {
    names: Vec<ZoneName>,
}

impl ZonePath {
    /// Between the names of a path in a text.
    pub const SEPARATOR: char = '/';
}

impl Deref for ZonePath {
    type Target = [ZoneName];

    fn deref(&self) -> &Self::Target {
        &self.names
    }
}

impl fmt::Display for ZonePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, name) in self.names.iter().enumerate() {
            if index != 0 {
                write!(f, "{}", Self::SEPARATOR)?;
            }
            f.write_str(name)?;
        }
        Ok(())
    }
}

/// Split at each [`ZonePath::SEPARATOR`]. A borrowed name gives borrowed names (no allocation for the names).
impl From<ZoneName> for ZonePath {
    fn from(text: ZoneName) -> Self {
        match text {
            Cow::Borrowed(text) => text.split(Self::SEPARATOR).filter(|name| !name.is_empty()).map(Cow::Borrowed).collect(),
            Cow::Owned(text) => Self::from(text.as_str()),
        }
    }
}
/// Split at each [`ZonePath::SEPARATOR`].
impl From<&str> for ZonePath {
    fn from(text: &str) -> Self {
        text.split(Self::SEPARATOR).filter(|name| !name.is_empty()).map(|name| Cow::Owned(name.to_owned())).collect()
    }
}
/// Split at each [`ZonePath::SEPARATOR`].
impl From<String> for ZonePath {
    fn from(text: String) -> Self {
        Self::from(text.as_str())
    }
}
/// Split at each [`ZonePath::SEPARATOR`].
impl From<&String> for ZonePath {
    fn from(text: &String) -> Self {
        Self::from(text.as_str())
    }
}
impl From<&ZonePath> for ZonePath {
    fn from(path: &ZonePath) -> Self {
        path.clone()
    }
}
/// The names are used as they are (not split).
impl From<Vec<ZoneName>> for ZonePath {
    fn from(names: Vec<ZoneName>) -> Self {
        Self { names }
    }
}
/// The names are used as they are (not split).
impl FromIterator<ZoneName> for ZonePath {
    fn from_iter<I: IntoIterator<Item = ZoneName>>(names: I) -> Self {
        Self { names: names.into_iter().collect() }
    }
}

/// One completed invocation of a profiling zone.
#[derive(Clone, Debug, PartialEq)]
pub struct Zone {
    /// The instant at which the zone started.
    pub begin: Duration,
    /// The instant at which the zone ended.
    pub end: Duration,
    /// The names of the direct child zones recorded during this invocation, in the order they began, without duplicates.
    pub children: Vec<ZoneName>,
    /// Where this zone was started.
    pub location: Option<(&'static str, u32)>,
}

/// A named boundary in the timeline, such as the start of a frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Separator {
    pub name: ZoneName,
    pub time: Duration,
}

/// A timeline event on the same monotonic clock as zones. `end` is present for a measured zone.
#[derive(Clone, Debug, PartialEq)]
pub struct TimelineEvent {
    pub kind: &'static str,
    pub text: String,
    pub time: Duration,
    pub end: Option<Duration>,
    pub location: Option<(&'static str, u32)>,
}

impl Zone {
    /// The elapsed time of this invocation.
    pub fn duration(&self) -> Duration {
        self.end - self.begin
    }
}

/// Chronological samples of one zone path, from the oldest to the newest: [`First`] is the oldest, [`Last`] the newest,
/// and [`Get`] indexes them from the oldest.
#[derive(Clone, Debug)]
pub struct ZoneHistory {
    max_history: usize,
    max_age: Option<Duration>,
    /// From the oldest to the newest (sorted by end).
    zones: VecDeque<Zone>,
}

impl ZoneHistory {
    /// The default number of samples retained for a zone.
    pub const DEFAULT_MAX_HISTORY: usize = 1;

    /// An empty history retaining at most `max_history` samples (`0` is `1`, so every recorded zone stays queryable).
    pub fn new(max_history: usize) -> Self {
        Self { max_history: at_least_one(max_history), max_age: None, zones: VecDeque::new() }
    }

    /// The maximum number of samples retained.
    pub fn max_history(&self) -> usize {
        self.max_history
    }

    /// Changes the maximum number of samples, and removes the oldest ones over it now.
    ///
    /// Returns the removed samples, from the oldest to the newest: they are removed even if the iterator is not used.
    pub fn set_max_history(&mut self, max_history: usize) -> impl Iterator<Item = Zone> + use<> {
        self.max_history = at_least_one(max_history);
        let excess = self.zones.len().saturating_sub(self.max_history);
        self.zones.drain(..excess).collect::<Vec<_>>().into_iter()
    }

    /// The maximum age of the retained samples, from their end to the newest end. `None`: no limit.
    pub fn max_age(&self) -> Option<Duration> {
        self.max_age
    }

    /// Changes the maximum age of the samples, and removes the expired ones now (see [`Self::purge_expired`]).
    pub fn set_max_age(&mut self, max_age: Option<Duration>) -> impl Iterator<Item = Zone> + use<> {
        self.max_age = max_age;
        self.purge_expired()
    }

    /// Removes the samples older than [`Self::max_age`], from their end to now. Also done when a sample is recorded
    /// (from the end of the newest sample).
    ///
    /// Returns the removed samples, from the oldest to the newest: they are removed even if the iterator is not used.
    pub fn purge_expired(&mut self) -> impl Iterator<Item = Zone> + use<> {
        let mut purged = Vec::new();
        if let Some(max_age) = self.max_age {
            let now = Duration::since_launch();
            while self.zones.front().is_some_and(|zone| now - zone.end > max_age) {
                purged.extend(PopFront::pop_front(&mut self.zones));
            }
        }
        purged.into_iter()
    }

    /// Iterates from the oldest sample to the newest one.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &Zone> {
        self.zones.iter()
    }

    /// The sum of the durations of the retained samples.
    pub fn total_duration(&self) -> Duration {
        self.zones.iter().fold(Duration::from_secs(0.0), |total, zone| total + zone.duration())
    }

    /// The average duration of the retained samples. `None` without samples.
    pub fn average_duration(&self) -> Option<Duration> {
        self.is_not_empty().then(|| Duration::from_secs((self.total_duration().secs() as f64 / self.len() as f64) as _))
    }
}

impl Default for ZoneHistory {
    fn default() -> Self {
        Self::new(Self::DEFAULT_MAX_HISTORY)
    }
}

impl Length for ZoneHistory {
    fn len(&self) -> usize {
        self.zones.len()
    }
}

impl Clear for ZoneHistory {
    fn clear(&mut self) {
        self.zones.clear();
    }
}

impl CollectionIndex<usize> for ZoneHistory {
    type Output = Zone;
    type Ref<'a>
        = &'a Zone
    where
        Self: 'a;
}

/// `0` is the oldest sample.
impl Get<usize> for ZoneHistory {
    fn get<'a>(&'a self, index: usize) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        self.zones.get(index)
    }
}

/// The oldest sample.
impl First<usize> for ZoneHistory {
    fn first<'a>(&'a self) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        self.zones.front()
    }
}

/// The newest sample.
impl Last<usize> for ZoneHistory {
    fn last<'a>(&'a self) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        self.zones.back()
    }
}

/// Adds a completed sample (at its place: sorted by end), and returns one removed sample, if any.
///
/// Cheap: the samples usually come in order, so the place is found from the newest one.
impl Push<Zone> for ZoneHistory {
    type Output = Option<Zone>;

    fn push(&mut self, zone: Zone) -> Self::Output {
        let index = self.zones.iter().rposition(|existing| existing.end <= zone.end).map_or(0, |before| before + 1);
        self.zones.insert(index, zone);

        let mut removed = None;
        if self.zones.len() > self.max_history {
            removed = PopFront::pop_front(&mut self.zones);
        }
        if let Some(max_age) = self.max_age
            && let Some(newest) = self.zones.back().map(|zone| zone.end)
        {
            while self.zones.front().is_some_and(|zone| newest - zone.end > max_age) {
                let expired = PopFront::pop_front(&mut self.zones);
                if removed.is_none() {
                    removed = expired;
                }
            }
        }
        removed
    }
}

impl<'a> IntoIterator for &'a ZoneHistory {
    type Item = &'a Zone;
    type IntoIter = std::collections::vec_deque::Iter<'a, Zone>;

    fn into_iter(self) -> Self::IntoIter {
        self.zones.iter()
    }
}

/// A zone path: a node of the tree of the zones.
#[derive(Clone, Debug)]
struct Node {
    name: ZoneName,
    path: ZonePath,
    /// Indexes of [`ProfilerState::nodes`].
    children: Vec<usize>,
    history: ZoneHistory,
}

/// A zone begun and not ended yet.
#[derive(Clone, Debug)]
struct ActiveZone {
    node: usize,
    begin: Duration,
    /// The names of the direct children begun during it, without duplicates: moved into the [`Zone`] (no copy).
    children: Vec<ZoneName>,
    location: Option<(&'static str, u32)>,
}

#[derive(Clone, Debug)]
struct ProfilerState {
    /// The tree of the zones: a zone is found by name among its siblings, without building its path.
    nodes: Vec<Node>,
    /// The outermost nodes.
    roots: Vec<usize>,
    /// The node of each path, for the queries.
    paths: HashMap<ZonePath, usize>,
    /// The zones begun and not ended yet of each thread, from the outermost one. Few threads: a `Vec` is faster to search
    /// than a `HashMap`. Kept when empty, to reuse its allocation.
    active: Vec<(ThreadId, Vec<ActiveZone>)>,
    max_history: usize,
    max_age: Option<Duration>,
    separators: VecDeque<Separator>,
    events: VecDeque<TimelineEvent>,
}

impl ProfilerState {
    fn trim_events(&mut self) {
        while self.events.len() > self.max_history.saturating_mul(8) {
            self.events.pop_front();
        }
    }
    /// The child of `parent` (or the outermost node) named `name`, created with `new_name` if it doesn't exist.
    fn child(&mut self, parent: Option<usize>, name: &str, new_name: impl FnOnce() -> ZoneName) -> usize {
        let siblings = match parent {
            Some(parent) => &self.nodes[parent].children,
            None => &self.roots,
        };
        if let Some(&found) = siblings.iter().find(|&&sibling| *self.nodes[sibling].name == *name) {
            return found;
        }

        let name = new_name();
        let mut path = parent.map(|parent| self.nodes[parent].path.clone()).unwrap_or_default();
        path.names.push(name.clone());
        let mut history = ZoneHistory::new(self.max_history);
        history.max_age = self.max_age;
        let index = self.nodes.len();
        self.paths.insert(path.clone(), index);
        self.nodes.push(Node { name, path, children: Vec::new(), history });
        match parent {
            Some(parent) => self.nodes[parent].children.push(index),
            None => self.roots.push(index),
        }
        index
    }

    /// The node of the path, created with its missing parents. `None` for the empty path.
    fn node(&mut self, path: &ZonePath) -> Option<usize> {
        if let Some(&node) = self.paths.get(path) {
            return Some(node);
        }
        path.iter().fold(None, |parent, name| Some(self.child(parent, name, || name.clone())))
    }

    /// The children of the node (or the outermost nodes), sorted by name.
    fn sorted_children(&self, parent: Option<usize>) -> Vec<usize> {
        let mut children = match parent {
            Some(parent) => self.nodes[parent].children.clone(),
            None => self.roots.clone(),
        };
        children.sort_by(|&left, &right| self.nodes[left].name.cmp(&self.nodes[right].name));
        children
    }
}

/// A profiler: the history of each zone path.
///
/// [`Length`] is the number of recorded paths, and [`Get`] the history of a path (anything convertible into a [`ZonePath`],
/// like `"frame/draw"`). A zone is recorded with [`ScopeWith`]: `a/b/c` begins 3 nested zones.
#[derive(Clone, Debug)]
pub struct ProfilerZones {
    state: RefCell<ProfilerState>,
}

impl ProfilerZones {
    /// The default number of samples retained for every zone.
    pub const DEFAULT_MAX_HISTORY: usize = ZoneHistory::DEFAULT_MAX_HISTORY;

    /// An empty profiler retaining at most `max_history` samples per path (`0` is `1`).
    pub fn with_max_history(max_history: usize) -> Self {
        Self {
            state: RefCell::new(ProfilerState {
                nodes: Vec::new(),
                roots: Vec::new(),
                paths: HashMap::new(),
                active: Vec::new(),
                max_history: at_least_one(max_history),
                max_age: None,
                separators: VecDeque::new(),
                events: VecDeque::new(),
            }),
        }
    }

    /// The maximum number of samples of the paths recorded from now (see [`Self::configure_history`] for one path).
    pub fn max_history(&self) -> usize {
        self.state.borrow().max_history
    }

    /// Changes the maximum number of samples of every path, existing and future.
    pub fn set_max_history(&mut self, max_history: usize) {
        let state = self.state.get_mut();
        state.max_history = at_least_one(max_history);
        for node in &mut state.nodes {
            let _ = node.history.set_max_history(max_history);
        }
    }

    /// The maximum age of the samples of the paths recorded from now. `None`: no limit (the default).
    pub fn max_age(&self) -> Option<Duration> {
        self.state.borrow().max_age
    }

    /// Changes the maximum age of the samples of every path, existing and future.
    pub fn set_max_age(&mut self, max_age: Option<Duration>) {
        let state = self.state.get_mut();
        state.max_age = max_age;
        for node in &mut state.nodes {
            let _ = node.history.set_max_age(max_age);
        }
    }

    /// The number of retained samples, of all the paths.
    pub fn sample_count(&self) -> usize {
        self.state.borrow().nodes.iter().map(|node| node.history.len()).sum()
    }

    /// Records a named boundary without nesting the next zones.
    pub fn separator(&self, name: impl Into<ZoneName>) {
        let mut state = self.state.borrow_mut();
        let separator = Separator { name: name.into(), time: Duration::since_launch() };
        state.events.push_back(TimelineEvent { kind: "separator", text: separator.name.to_string(), time: separator.time, end: None, location: None });
        state.trim_events();
        state.separators.push_back(separator);
        while state.separators.len() > state.max_history {
            state.separators.pop_front();
        }
    }

    /// A snapshot of the named boundaries.
    pub fn separators(&self) -> Vec<Separator> {
        self.state.borrow().separators.iter().cloned().collect()
    }

    /// Records a point event on the same clock as zones and separators.
    pub fn event(&self, kind: &'static str, text: impl Into<String>) {
        let mut state = self.state.borrow_mut();
        state.events.push_back(TimelineEvent { kind, text: text.into(), time: Duration::since_launch(), end: None, location: None });
        state.trim_events();
    }

    /// A snapshot of point events.
    pub fn events(&self) -> Vec<TimelineEvent> {
        self.state.borrow().events.iter().cloned().collect()
    }

    /// Creates or changes the retention of one path (its missing parents are created with the default retention).
    pub fn configure_history(&self, path: impl Into<ZonePath>, max_history: usize, max_age: Option<Duration>) {
        let mut state = self.state.borrow_mut();
        let Some(node) = state.node(&path.into()) else {
            return;
        };
        let history = &mut state.nodes[node].history;
        let _ = history.set_max_history(max_history);
        let _ = history.set_max_age(max_age);
    }

    /// Iterates over a copy of every recorded path, in no particular order (see [`ProfilerExport::traverse`] for a tree order).
    pub fn iter(&self) -> impl Iterator<Item = (ZonePath, ZoneHistory)> + use<> {
        let state = self.state.borrow();
        state.nodes.iter().map(|node| (node.path.clone(), node.history.clone())).collect::<Vec<_>>().into_iter()
    }

    /// A copy of the direct recorded children of `path`, sorted by name. The empty path gives the outermost zones.
    pub fn children(&self, path: impl Into<ZonePath>) -> Vec<(ZonePath, ZoneHistory)> {
        let path = path.into();
        let state = self.state.borrow();
        let parent = match path.is_empty() {
            true => None,
            false => match state.paths.get(&path) {
                Some(&node) => Some(node),
                None => return Vec::new(),
            },
        };
        state
            .sorted_children(parent)
            .into_iter()
            .map(|child| (state.nodes[child].path.clone(), state.nodes[child].history.clone()))
            .collect()
    }

    /// Begins one zone per name of the `/`-separated `name`, nested. Returns the thread and the number of begun zones.
    fn begin(&self, name: &ZoneName, location: Option<(&'static str, u32)>) -> (ThreadId, usize) {
        match name {
            Cow::Borrowed(text) => self.begin_names(text.split(ZonePath::SEPARATOR), |name| Cow::Borrowed(name), location),
            Cow::Owned(text) => self.begin_names(text.split(ZonePath::SEPARATOR), |name| Cow::Owned(name.to_owned()), location),
        }
    }

    /// `new_name` makes the name of a zone seen for the first time: the names are only copied then.
    fn begin_names<'n>(&self, names: impl Iterator<Item = &'n str>, new_name: impl Fn(&'n str) -> ZoneName, location: Option<(&'static str, u32)>) -> (ThreadId, usize) {
        let thread = current_thread();
        let begin = Duration::since_launch();
        let mut state = self.state.borrow_mut();
        let slot = match state.active.iter().position(|(active_thread, _)| *active_thread == thread) {
            Some(slot) => slot,
            None => {
                state.active.push((thread, Vec::new()));
                state.active.len() - 1
            }
        };
        let mut active = std::mem::take(&mut state.active[slot].1);
        let mut depth = 0;
        for name in names.filter(|name| !name.is_empty()) {
            let parent = active.last().map(|zone| zone.node);
            let node = state.child(parent, name, || new_name(name));
            if let Some(parent) = active.last_mut()
                && !parent.children.iter().any(|child| **child == *name)
            {
                parent.children.push(state.nodes[node].name.clone());
            }
            active.push(ActiveZone { node, begin, children: Vec::new(), location });
            depth += 1;
        }
        state.active[slot].1 = active;
        (thread, depth)
    }

    /// Ends the `depth` innermost zones of the thread, and records them.
    fn end(&self, thread: ThreadId, depth: usize) {
        if depth == 0 {
            return;
        }
        let end = Duration::since_launch();
        let mut state = self.state.borrow_mut();
        let state = &mut *state;
        let Some((_, active)) = state.active.iter_mut().find(|(active_thread, _)| *active_thread == thread) else {
            return;
        };
        for _ in 0..depth {
            // Nothing: the profiler was cleared since the zone began.
            let Some(zone) = active.pop() else {
                break;
            };
            let path = state.nodes[zone.node].path.to_string();
            state.events.push_back(TimelineEvent { kind: "zone", text: path, time: zone.begin, end: Some(end), location: zone.location });
            let _ = state.nodes[zone.node].history.push(Zone { begin: zone.begin, end, children: zone.children, location: zone.location });
        }
        state.trim_events();
    }
}

impl Default for ProfilerZones {
    fn default() -> Self {
        Self::with_max_history(Self::DEFAULT_MAX_HISTORY)
    }
}

/// The number of recorded paths.
impl Length for ProfilerZones {
    fn len(&self) -> usize {
        self.state.borrow().nodes.len()
    }
}

/// Removes all the recorded paths. The zones begun before and not ended yet are not recorded.
impl Clear for ProfilerZones {
    fn clear(&mut self) {
        let state = self.state.get_mut();
        state.nodes.clear();
        state.roots.clear();
        state.paths.clear();
        state.separators.clear();
        state.events.clear();
        for (_, active) in &mut state.active {
            active.clear();
        }
    }
}

impl<P: Into<ZonePath>> CollectionIndex<P> for ProfilerZones {
    type Output = ZoneHistory;
    type Ref<'a>
        = Ref<'a, ZoneHistory>
    where
        Self: 'a;
}

/// The history of a path (ex: `"frame/draw"`).
impl<P: Into<ZonePath>> Get<P> for ProfilerZones {
    fn get<'a>(&'a self, path: P) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        let path = path.into();
        Ref::filter_map(self.state.borrow(), |state| state.paths.get(&path).map(|&node| &state.nodes[node].history)).ok()
    }
}

/// Records the zones of a [`ProfilerZones`] when dropped: one per name of the path it was begun with.
pub struct ProfilerGuard<'a> {
    profiler: &'a ProfilerZones,
    thread: ThreadId,
    depth: usize,
}

impl Drop for ProfilerGuard<'_> {
    fn drop(&mut self) {
        self.profiler.end(self.thread, self.depth);
    }
}

impl<'a> std::ops::Deref for ProfilerGuard<'a> {
    type Target = &'a ProfilerZones;
    fn deref(&self) -> &Self::Target {
        &self.profiler
    }
}
impl<'a> std::ops::DerefMut for ProfilerGuard<'a> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.profiler
    }
}

/// Like [`ProfilerGuard`], but borrows the [`ProfilerZones`] mutably. It derefs to it.
pub struct ProfilerMutGuard<'a> {
    profiler: &'a mut ProfilerZones,
    thread: ThreadId,
    depth: usize,
}

impl Drop for ProfilerMutGuard<'_> {
    fn drop(&mut self) {
        self.profiler.end(self.thread, self.depth);
    }
}

impl std::ops::Deref for ProfilerMutGuard<'_> {
    type Target = ProfilerZones;
    fn deref(&self) -> &Self::Target {
        self.profiler
    }
}
impl std::ops::DerefMut for ProfilerMutGuard<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.profiler
    }
}

/// `a/b/c` begins 3 nested zones, ended together by the guard.
impl ScopeWith<ZoneName> for ProfilerZones {
    type Scope<'a>
        = ProfilerMutGuard<'a>
    where
        Self: 'a;

    #[track_caller]
    fn scope_with(&mut self, name: &ZoneName) -> Self::Scope<'_> {
        let caller = std::panic::Location::caller();
        let (thread, depth) = self.begin(name, Some((caller.file(), caller.line())));
        ProfilerMutGuard { profiler: self, thread, depth }
    }
}

/// `a/b/c` begins 3 nested zones, ended together by the guard.
impl<'profiler> ScopeWith<ZoneName> for &'profiler ProfilerZones {
    type Scope<'a>
        = ProfilerGuard<'profiler>
    where
        Self: 'a;

    #[track_caller]
    fn scope_with(&mut self, name: &ZoneName) -> Self::Scope<'_> {
        let caller = std::panic::Location::caller();
        let (thread, depth) = self.begin(name, Some((caller.file(), caller.line())));
        ProfilerGuard { profiler: *self, thread, depth }
    }
}

/// A depth-first traversal over a copy of the paths recorded by a profiler.
pub struct ZoneTraversal {
    /// Taken when the traversal begins: the profiler can record while it is traversed.
    state: ProfilerState,
    pending: Vec<usize>,
}

impl ZoneTraversal {
    fn new(profiler: &ProfilerZones) -> Self {
        let state = profiler.state.borrow().clone();
        let mut pending = state.sorted_children(None);
        pending.reverse();
        Self { state, pending }
    }
}

impl Iterator for ZoneTraversal {
    type Item = (ZonePath, ZoneHistory);

    fn next(&mut self) -> Option<Self::Item> {
        let node = self.pending.pop()?;
        self.pending.extend(self.state.sorted_children(Some(node)).into_iter().rev());
        let node = &mut self.state.nodes[node];
        Some((node.path.clone(), std::mem::take(&mut node.history)))
    }
}

singleton_zst!(
    /// The profiler of the whole program, shared by all the threads: it records in
    /// [`PROFILER`](experimental::PROFILER), locked only when a zone begins or ends.
    ///
    /// Like [`ProfilerZones`]: [`Length`], [`Get`] (a copy of the history), [`Clear`] and [`ScopeWith`].
    pub struct Profiler;
);

impl Profiler {
    /// A copy of everything recorded, to read it without locking the profiler.
    pub fn snapshot(self) -> ProfilerZones {
        PROFILER.get_mut().clone()
    }

    /// Records a named boundary without nesting the next zones.
    pub fn separator(self, name: impl Into<ZoneName>) {
        PROFILER.get_mut().separator(name);
    }

    /// Records a log or allocation event on the profiler timeline.
    pub fn event(self, kind: &'static str, text: impl Into<String>) {
        if let Ok(profiler) = hexga_guard::GuardedMutNonBlocking::try_get_mut_non_blocking(&PROFILER) { profiler.event(kind, text); }
    }

    /// Begins a zone like [`ScopeWith`], without waiting for the profiler: `None` while it is in use, by another thread or
    /// by this one (waiting would never end). For code that can't wait, like an allocator: the profiler allocates.
    pub fn try_scope(self, name: &'static str) -> Option<ProfilerGlobalGuard> {
        let profiler = hexga_guard::GuardedMutNonBlocking::try_get_mut_non_blocking(&PROFILER).ok()?;
        let (thread, depth) = profiler.begin(&ZoneName::Borrowed(name), None);
        Some(ProfilerGlobalGuard { profiler: Profiler, thread, depth })
    }

    /// Creates or changes the retention of one path (see [`ProfilerZones::configure_history`]).
    pub fn configure_history(self, path: impl Into<ZonePath>, max_history: usize, max_age: Option<Duration>) {
        PROFILER.get_mut().configure_history(path, max_history, max_age);
    }

    /// Changes the maximum number of samples of every path, existing and future.
    pub fn set_max_history(self, max_history: usize) {
        PROFILER.get_mut().set_max_history(max_history);
    }

    /// Changes the maximum age of the samples of every path, existing and future.
    pub fn set_max_age(self, max_age: Option<Duration>) {
        PROFILER.get_mut().set_max_age(max_age);
    }
}

impl Length for Profiler {
    fn len(&self) -> usize {
        PROFILER.get_mut().len()
    }
}

impl Clear for Profiler {
    fn clear(&mut self) {
        PROFILER.get_mut().clear();
    }
}

impl<P: Into<ZonePath>> CollectionIndex<P> for Profiler {
    type Output = ZoneHistory;
    type Ref<'a>
        = Box<ZoneHistory>
    where
        Self: 'a;
}

/// A copy of the history of a path (ex: `"frame/draw"`).
impl<P: Into<ZonePath>> Get<P> for Profiler {
    fn get<'a>(&'a self, path: P) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        PROFILER.get_mut().get(path).map(|history| Box::new(history.clone()))
    }
}

/// Records the zones of the [`Profiler`] singleton when dropped: one per name of the path it was begun with.
pub struct ProfilerGlobalGuard {
    profiler: Profiler,
    thread: ThreadId,
    depth: usize,
}

impl Drop for ProfilerGlobalGuard {
    fn drop(&mut self) {
        // Never panic in a drop (it can run while unwinding): a poisoned profiler records nothing more.
        if self.depth != 0
            && let Ok(profiler) = PROFILER.try_get_mut()
        {
            profiler.end(self.thread, self.depth);
        }
    }
}

impl std::ops::Deref for ProfilerGlobalGuard {
    type Target = Profiler;
    fn deref(&self) -> &Self::Target {
        &self.profiler
    }
}
impl std::ops::DerefMut for ProfilerGlobalGuard {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.profiler
    }
}

/// `a/b/c` begins 3 nested zones, ended together by the guard.
impl ScopeWith<ZoneName> for Profiler {
    type Scope<'a>
        = ProfilerGlobalGuard
    where
        Self: 'a;

    #[track_caller]
    fn scope_with(&mut self, name: &ZoneName) -> Self::Scope<'_> {
        let caller = std::panic::Location::caller();
        let (thread, depth) = match PROFILER.try_get_mut() {
            Ok(profiler) => profiler.begin(name, Some((caller.file(), caller.line()))),
            // A poisoned profiler records nothing more.
            Err(_) => (current_thread(), 0),
        };
        ProfilerGlobalGuard { profiler: Profiler, thread, depth }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(profiler: &ProfilerZones) -> Vec<String> {
        profiler.traverse().map(|(path, _)| path.to_string()).collect()
    }

    #[test]
    fn records_nested_zones_and_traverses_the_tree() {
        let profiler = ProfilerZones::with_max_history(4);
        let mut scopes = &profiler;
        {
            let _frame = scopes.scope_with(&ZoneName::from("frame"));
            scopes.scope_fn_with(ZoneName::from("update"), |_| {});
            scopes.scope_fn_with(ZoneName::from("render"), |_| {});
            scopes.scope_fn_with(ZoneName::from("update"), |_| {});
        }

        let frame = profiler.get("frame").unwrap();
        assert_eq!(frame.last().unwrap().children, ["update", "render"]);
        assert_eq!(paths(&profiler), ["frame", "frame/render", "frame/update"]);
        assert_eq!(profiler.get("frame/update").unwrap().len(), 2);
    }

    #[test]
    fn a_path_begins_one_zone_per_name() {
        let profiler = ProfilerZones::default();
        let mut scopes = &profiler;
        scopes.scope_fn_with(ZoneName::from("foo/bar/buzz"), |_| {
            let mut scopes = &profiler;
            scopes.scope_fn_with(ZoneName::from("inner"), |_| {});
        });
        // Empty names are skipped: `foo/bar` again.
        scopes.scope_fn_with(ZoneName::from(String::from("/foo//bar/")), |_| {});

        assert_eq!(paths(&profiler), ["foo", "foo/bar", "foo/bar/buzz", "foo/bar/buzz/inner"]);
        assert_eq!(profiler.get("foo").unwrap().last().unwrap().children, ["bar"]);
        assert_eq!(profiler.get("foo/bar").unwrap().len(), 1);
        assert_eq!(profiler.get("foo/bar/buzz").unwrap().last().unwrap().children, ["inner"]);
        // All ended together: nothing left active.
        assert!(profiler.state.borrow().active.iter().all(|(_, active)| active.is_empty()));
        // An empty path begins nothing.
        scopes.scope_fn_with(ZoneName::from(""), |_| {});
        assert_eq!(profiler.len(), 4);
    }

    #[test]
    fn zone_path_text() {
        let path = ZonePath::from("frame//draw/");
        assert_eq!(path.len(), 2);
        assert_eq!(path.to_string(), "frame/draw");
        assert_eq!(ZonePath::from(ZoneName::Borrowed("frame/draw")), path);
        assert!(matches!(ZonePath::from(ZoneName::Borrowed("frame/draw"))[1], Cow::Borrowed("draw")));
        assert_eq!(ZonePath::default().to_string(), "");
    }

    #[test]
    fn retains_the_newest_history() {
        let profiler = ProfilerZones::with_max_history(2);
        let mut scopes = &profiler;
        for _ in 0..3 {
            scopes.scope_fn_with(ZoneName::from("repeated"), |_| {});
        }

        let history = profiler.get("repeated").unwrap();
        assert_eq!(history.len(), 2);
        assert_eq!(profiler.sample_count(), 2);
        assert!(history.first().unwrap().end <= history.last().unwrap().end);
        assert!(history.get(1usize).is_some() && history.get(2usize).is_none());
        assert!(history.total_duration().secs() >= 0.0);
        assert!(history.average_duration().is_some());
    }

    #[test]
    fn samples_stay_sorted_by_end() {
        let mut history = ZoneHistory::new(10);
        let zone = |end: f64| Zone { begin: Duration::from_secs(0.0), end: Duration::from_secs(end as _), children: Vec::new(), location: None };
        for end in [1.0, 3.0, 2.0, 0.5, 4.0] {
            let _ = history.push(zone(end));
        }
        assert_eq!(history.iter().map(|zone| zone.end.secs()).collect::<Vec<_>>(), [0.5, 1.0, 2.0, 3.0, 4.0]);

        let _ = history.set_max_age(Some(Duration::from_secs(10.0)));
        history.max_age = Some(Duration::from_secs(1.5));
        assert_eq!(history.push(zone(4.5)), Some(zone(0.5)));
        assert_eq!(history.iter().map(|zone| zone.end.secs()).collect::<Vec<_>>(), [3.0, 4.0, 4.5]);
    }

    #[test]
    fn configured_history_keeps_its_retention() {
        let mut profiler = ProfilerZones::with_max_history(1);
        profiler.configure_history("game/update", 3, None);
        // The parent exists, so the traversal reaches it.
        assert_eq!(paths(&profiler), ["game", "game/update"]);
        let mut scopes = &profiler;
        for _ in 0..5 {
            scopes.scope_fn_with(ZoneName::from("game/update"), |_| {});
        }
        assert_eq!(profiler.get("game/update").unwrap().len(), 3);
        assert_eq!(profiler.get("game").unwrap().len(), 1);

        profiler.set_max_history(2);
        assert_eq!(profiler.get("game/update").unwrap().len(), 2);
        Clear::clear(&mut profiler);
        assert!(profiler.is_empty());
    }

    #[test]
    fn clearing_inside_a_zone_is_safe() {
        let profiler = RefCell::new(ProfilerZones::default());
        let guard = {
            let zones = profiler.borrow();
            let (thread, depth) = zones.begin(&ZoneName::from("outer/inner"), None);
            (thread, depth)
        };
        Clear::clear(&mut *profiler.borrow_mut());
        profiler.borrow().end(guard.0, guard.1);
        assert!(profiler.borrow().is_empty());
    }

    #[test]
    fn global_profiler_can_be_queried_after_a_scope() {
        Clear::clear(&mut Profiler);
        Profiler.set_max_history(2);
        Profiler.scope_fn_with(ZoneName::from("global/nested"), |_| {});

        assert!(Profiler.snapshot().get("global/nested").is_some());
        assert!(str::contains(&Profiler.to_tsv(), "\nglobal/nested\t2\t"));
        assert!(str::contains(&Profiler.to_csv(), "\nglobal/nested,2,"));
        assert!(str::contains(&Profiler.to_timeline_html(), r#"{"name":"global/nested","#));
        let history = Profiler.get("global").unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history.last().unwrap().children, ["nested"]);
        Clear::clear(&mut Profiler);
        assert!(Profiler.get("global").is_none());
    }
}

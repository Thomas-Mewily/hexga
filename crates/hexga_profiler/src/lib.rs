#![doc = include_str!("../README.md")]

use std::{
    borrow::Cow,
    cell::{Ref, RefCell},
    collections::{HashMap, HashSet, VecDeque},
    sync::{Mutex, MutexGuard, OnceLock},
    thread::ThreadId,
};

use hexga_core::{collections::{Clear, CollectionIndex, Get, PopFront, Push}, log::ScopeWith, utils::singleton_zst};
use hexga_time::{SinceLaunch, Time};

/// A name used by a profiling zone.
pub type ZoneName = Cow<'static, str>;

/// Joins a zone path with `/` separators for display and lookup.
pub fn join_zone_path(path: &[ZoneName]) -> String {
    path.iter().map(|name| name.as_ref()).collect::<Vec<_>>().join("/")
}

/// Splits a `/`-separated zone path into owned zone names.
pub fn split_zone_path(path: &str) -> Vec<ZoneName> {
    path.split('/').map(|name| Cow::Owned(name.to_owned())).collect()
}

/// One completed invocation of a profiling zone.
#[derive(Clone, Debug)]
pub struct Zone {
    /// The instant at which the zone started.
    pub begin: Time,
    /// The instant at which the zone ended.
    pub end: Time,
    /// Names of the direct child zones recorded during this invocation.
    pub child: HashSet<ZoneName>,
}

impl Zone {
    /// Returns the elapsed time of this invocation.
    pub fn duration(&self) -> Time {
        self.end - self.begin
    }

    /// Returns the direct child names recorded during this invocation.
    pub fn children(&self) -> impl Iterator<Item = &ZoneName> {
        self.child.iter()
    }

    /// Returns whether this invocation recorded a direct child with `name`.
    pub fn has_child(&self, name: &ZoneName) -> bool {
        self.child.contains(name)
    }
}

/// Chronological samples for one zone path.
#[derive(Clone, Debug)]
pub struct ZoneHistory {
    max_history: usize,
    max_age: Option<Time>,
    /// Samples are stored from oldest to newest.
    zones: VecDeque<Zone>,
}

impl ZoneHistory {
    /// The default number of samples retained for a zone.
    pub const DEFAULT_MAX_HISTORY: usize = 1;

    /// Creates an empty history retaining at most `max_history` samples.
    ///
    /// A value of `0` is treated as `1` so every recorded zone remains queryable.
    pub fn new(max_history: usize) -> Self {
        let max_history = if max_history == 0 {
            1
        } else {
            max_history
        };
        Self {
            max_history,
            max_age: None,
            zones: VecDeque::new(),
        }
    }

    /// Creates an empty history with both sample-count and age retention limits.
    pub fn with_max_age(max_history: usize, max_age: Option<Time>) -> Self {
        let mut history = Self::new(max_history);
        history.max_age = max_age;
        history
    }

    /// Returns the maximum number of samples retained.
    pub fn max_history(&self) -> usize {
        self.max_history
    }

    /// Returns the maximum age of retained samples.
    pub fn max_age(&self) -> Option<Time> {
        self.max_age
    }

    /// Changes the retention limit and immediately removes the oldest excess samples.
    ///
    /// Returns those samples from oldest to newest. The samples are removed before
    /// this method returns, even if the returned iterator is dropped without use.
    pub fn set_max_history(&mut self, max_history: usize) -> impl Iterator<Item = Zone> {
        let max_history = if max_history == 0 {
            1
        } else {
            max_history
        };
        self.max_history = max_history;
        let mut purged = VecDeque::new();
        while self.zones.len() > self.max_history {
            if let Some(zone) = PopFront::pop_front(&mut self.zones) {
                let _ = Push::push(&mut purged, zone);
            }
        }
        purged.into_iter()
    }

    /// Changes the age limit and immediately removes already expired samples.
    ///
    /// Returns those samples from oldest to newest. The samples are removed before
    /// this method returns, even if the returned iterator is dropped without use.
    pub fn set_max_age(&mut self, max_age: Option<Time>) -> impl Iterator<Item = Zone> {
        self.max_age = max_age;
        self.purge_expired_iter()
    }

    /// Removes samples older than the configured maximum age.
    ///
    /// Returns the number of removed samples. Expiration is measured from each
    /// sample's end instant to the current profiler time.
    pub fn purge_expired(&mut self) -> usize {
        self.purge_expired_iter().count()
    }

    fn purge_expired_iter(&mut self) -> std::collections::vec_deque::IntoIter<Zone> {
        let Some(max_age) = self.max_age else {
            return VecDeque::new().into_iter();
        };
        let now = Time::since_launch();
        let mut purged = VecDeque::new();
        loop {
            let expired = self
                .zones
                .front()
                .map(|zone| now - zone.end > max_age)
                .unwrap_or(false);
            if !expired {
                break;
            }
            if let Some(zone) = PopFront::pop_front(&mut self.zones) {
                let _ = Push::push(&mut purged, zone);
            }
        }
        purged.into_iter()
    }

    /// Adds a completed sample and returns one evicted sample, if any.
    pub fn push(&mut self, zone: Zone) -> Option<Zone> {
        <Self as Push<Zone>>::push(self, zone)
    }

    fn record(&mut self, zone: Zone) -> Option<Zone> {
        let index = self
            .zones
            .iter()
            .position(|existing| existing.end > zone.end)
            .unwrap_or(self.zones.len());
        if index == self.zones.len() {
            let _ = Push::push(&mut self.zones, zone);
        } else {
            self.zones.insert(index, zone);
        }

        let mut evicted = None;
        if self.zones.len() > self.max_history {
            evicted = PopFront::pop_front(&mut self.zones);
        }
        if self.max_age.is_some() {
            let mut expired = self.purge_expired_iter();
            if evicted.is_none() {
                evicted = expired.next();
            }
        }
        evicted
    }

    /// Returns the number of retained samples.
    pub fn len(&self) -> usize {
        self.zones.len()
    }

    /// Returns whether no samples are retained.
    pub fn is_empty(&self) -> bool {
        self.zones.is_empty()
    }

    /// Returns the oldest retained sample.
    pub fn oldest(&self) -> Option<&Zone> {
        self.zones.front()
    }

    /// Returns the newest retained sample.
    pub fn latest(&self) -> Option<&Zone> {
        self.zones.back()
    }

    /// Returns a sample by chronological index, where `0` is the oldest sample.
    pub fn get(&self, index: usize) -> Option<&Zone> {
        self.zones.get(index)
    }

    /// Iterates from the oldest sample to the newest sample.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &Zone> {
        self.zones.iter()
    }

    /// Returns the sum of all retained sample durations.
    pub fn total_duration(&self) -> Time {
        self.zones
            .iter()
            .fold(Time::from_secs(0.0), |total, zone| total + zone.duration())
    }

    /// Returns the average duration of retained samples.
    pub fn average_duration(&self) -> Option<Time> {
        if self.is_empty() {
            None
        } else {
            let total = self.total_duration();
            let count = Time::from_secs(self.len() as _).secs();
            Some(Time::from_secs(total.secs() / count))
        }
    }
}

impl Default for ZoneHistory {
    fn default() -> Self {
        Self::new(Self::DEFAULT_MAX_HISTORY)
    }
}

impl Push<Zone> for ZoneHistory {
    type Output = Option<Zone>;

    fn push(&mut self, value: Zone) -> Self::Output {
        self.record(value)
    }
}

impl<'a> IntoIterator for &'a ZoneHistory {
    type Item = &'a Zone;
    type IntoIter = std::collections::vec_deque::Iter<'a, Zone>;

    fn into_iter(self) -> Self::IntoIter {
        self.zones.iter()
    }
}

#[derive(Clone, Debug)]
struct ActiveZone {
    name: ZoneName,
    begin: Time,
    child: HashSet<ZoneName>,
}

#[derive(Clone, Debug)]
struct ProfilerState {
    zones: HashMap<Vec<ZoneName>, ZoneHistory>,
    active: HashMap<ThreadId, Vec<ActiveZone>>,
    max_history: usize,
}

/// A profiler containing a tree of zone paths and their histories.
#[derive(Clone, Debug)]
pub struct ProfilerZones {
    state: RefCell<ProfilerState>,
}

impl ProfilerZones {
    /// The default number of samples retained for every zone.
    pub const DEFAULT_MAX_HISTORY: usize = ZoneHistory::DEFAULT_MAX_HISTORY;

    /// Creates an empty profiler using the default history size.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates an empty profiler retaining at most `max_history` samples per path.
    pub fn with_max_history(max_history: usize) -> Self {
        let max_history = if max_history == 0 {
            1
        } else {
            max_history
        };
        Self {
            state: RefCell::new(ProfilerState {
                zones: HashMap::new(),
                active: HashMap::new(),
                max_history,
            }),
        }
    }

    /// Returns the history limit used for newly recorded paths.
    pub fn max_history(&self) -> usize {
        self.state.borrow().max_history
    }

    /// Changes the history limit for this profiler and all existing paths.
    pub fn set_max_history(&mut self, max_history: usize) {
        let max_history = if max_history == 0 {
            1
        } else {
            max_history
        };
        let mut state = self.state.borrow_mut();
        state.max_history = max_history;
        for history in state.zones.values_mut() {
            let _ = history.set_max_history(max_history);
        }
    }

    /// Removes all completed zone histories.
    ///
    /// An already active scope is still completed normally when its guard is dropped.
    pub fn clear(&mut self) {
        self.state.get_mut().zones.clear();
    }

    /// Returns the number of distinct recorded paths.
    pub fn len(&self) -> usize {
        self.state.borrow().zones.len()
    }

    /// Returns whether no completed paths have been recorded.
    pub fn is_empty(&self) -> bool {
        self.state.borrow().zones.is_empty()
    }

    /// Returns the total number of retained samples across all paths.
    pub fn sample_count(&self) -> usize {
        self.state
            .borrow()
            .zones
            .values()
            .map(ZoneHistory::len)
            .sum()
    }

    /// Creates or updates the retention settings for an exact zone path.
    pub fn configure_history(&self, path: &[ZoneName], max_history: usize, max_age: Option<Time>) {
        let mut state = self.state.borrow_mut();
        let default_max_history = state.max_history;
        let history = state
            .zones
            .entry(path.to_vec())
            .or_insert_with(|| ZoneHistory::new(default_max_history));
        let _ = history.set_max_history(max_history);
        let _ = history.set_max_age(max_age);
    }

    /// Creates or updates retention settings for a `/`-separated zone path.
    pub fn configure_history_path(&self, path: &str, max_history: usize, max_age: Option<Time>) {
        let path = split_zone_path(path);
        self.configure_history(&path, max_history, max_age);
    }

    /// Returns the history for an exact zone path.
    pub fn history(&self, path: &[ZoneName]) -> Option<Ref<'_, ZoneHistory>> {
        let state = self.state.borrow();
        if !state.zones.contains_key(path) {
            None
        } else {
            Some(Ref::map(state, |state| {
                state.zones.get(path).expect("zone path checked above")
            }))
        }
    }

    /// Returns the newest sample for an exact zone path.
    pub fn latest(&self, path: &[ZoneName]) -> Option<Ref<'_, Zone>> {
        let state = self.state.borrow();
        let has_latest = state
            .zones
            .get(path)
            .and_then(ZoneHistory::latest)
            .is_some();
        if !has_latest {
            None
        } else {
            Some(Ref::map(state, |state| {
                state
                    .zones
                    .get(path)
                    .and_then(ZoneHistory::latest)
                    .expect("latest zone checked above")
            }))
        }
    }

    /// Returns a history using values that can be converted into [`ZoneName`].
    pub fn history_of<I, N>(&self, path: I) -> Option<Ref<'_, ZoneHistory>>
    where
        I: IntoIterator<Item = N>,
        N: Into<ZoneName>,
    {
        let path = path.into_iter().map(Into::into).collect::<Vec<_>>();
        self.history(&path)
    }

    /// Returns the newest sample using values that can be converted into [`ZoneName`].
    pub fn latest_of<I, N>(&self, path: I) -> Option<Ref<'_, Zone>>
    where
        I: IntoIterator<Item = N>,
        N: Into<ZoneName>,
    {
        let path = path.into_iter().map(Into::into).collect::<Vec<_>>();
        self.latest(&path)
    }

    /// Returns the history for a `/`-separated zone path.
    pub fn history_path(&self, path: &str) -> Option<Ref<'_, ZoneHistory>> {
        Get::get(self, path)
    }

    /// Returns the newest sample for a `/`-separated zone path.
    pub fn latest_path(&self, path: &str) -> Option<Ref<'_, Zone>> {
        let path = split_zone_path(path);
        self.latest(&path)
    }

    /// Iterates over every recorded path in hash-map order.
    pub fn iter(&self) -> impl Iterator<Item = (Vec<ZoneName>, ZoneHistory)> {
        let entries = self
            .state
            .borrow()
            .zones
            .iter()
            .map(|(path, history)| (path.clone(), history.clone()))
            .collect::<Vec<_>>();
        entries.into_iter()
    }

    /// Returns the direct recorded children of `path`, sorted by path.
    pub fn children(&self, path: &[ZoneName]) -> Vec<(Vec<ZoneName>, ZoneHistory)> {
        let mut children = self
            .state
            .borrow()
            .zones
            .iter()
            .filter(|(candidate, _)| {
                candidate.len() == path.len() + 1 && candidate.starts_with(path)
            })
            .map(|(candidate, history)| (candidate.clone(), history.clone()))
            .collect::<Vec<_>>();
        children.sort_by(|(left, _), (right, _)| left.cmp(right));
        children
    }

    /// Traverses all recorded paths depth-first, with siblings sorted by path.
    pub fn traverse(&self) -> ZoneTraversal<'_> {
        ZoneTraversal::new(self)
    }

    /// Begins a scoped zone named by `name`.
    pub fn scope(&self, name: impl Into<ZoneName>) -> ProfilerGuard<'_> {
        ProfilerGuard::new(self, name.into())
    }

    fn begin_scope(&self, name: ZoneName) -> ThreadId {
        let thread = std::thread::current().id();
        let mut state = self.state.borrow_mut();
        let active = state
            .active
            .entry(thread)
            .or_default();
        if let Some(parent) = active.last_mut() {
            parent.child.insert(name.clone());
        }
        active.push(ActiveZone {
            name,
            begin: Time::since_launch(),
            child: HashSet::new(),
        });
        thread
    }

    fn end_scope(&self, thread: ThreadId) {
        let mut state = self.state.borrow_mut();
        let Some(active) = state.active.get_mut(&thread).and_then(Vec::pop) else {
            return;
        };

        let mut path = Vec::new();
        if let Some(active) = state.active.get(&thread) {
            path.reserve(active.len() + 1);
            for scope in active {
                path.push(scope.name.clone());
            }
        }
        path.push(active.name);

        let remove_thread = state
            .active
            .get(&thread)
            .map_or(false, Vec::is_empty);
        if remove_thread {
            let _ = state.active.remove(&thread);
        }

        let zone = Zone {
            begin: active.begin,
            end: Time::since_launch(),
            child: active.child,
        };
        let max_history = state.max_history;
        let history = state
            .zones
            .entry(path)
            .or_insert_with(|| ZoneHistory::new(max_history));
        let _ = history.push(zone);
    }
}

impl Default for ProfilerZones {
    fn default() -> Self {
        Self::with_max_history(Self::DEFAULT_MAX_HISTORY)
    }
}

impl Clear for ProfilerZones {
    fn clear(&mut self) {
        ProfilerZones::clear(self);
    }
}

impl<'path> CollectionIndex<&'path str> for ProfilerZones {
    type Output = ZoneHistory;
    type Ref<'a> = Ref<'a, ZoneHistory> where Self: 'a;
}

impl<'path> Get<&'path str> for ProfilerZones {
    fn get<'a>(&'a self, path: &'path str) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        self.history(&split_zone_path(path))
    }
}

/// A guard that records one zone in a [`ProfilerZones`] value.
pub struct ProfilerGuard<'a> {
    profiler: &'a ProfilerZones,
    thread: ThreadId,
}

impl<'a> ProfilerGuard<'a> {
    fn new(profiler: &'a ProfilerZones, name: ZoneName) -> Self {
        let thread = profiler.begin_scope(name);
        Self { profiler, thread }
    }
}

impl Drop for ProfilerGuard<'_> {
    fn drop(&mut self) {
        self.profiler.end_scope(self.thread);
    }
}

impl ScopeWith<ZoneName> for ProfilerZones {
    type Guard<'a>
        = ProfilerGuard<'a>
    where
        Self: 'a;

    fn scope_guard_with(&mut self, value: &ZoneName) -> Self::Guard<'_> {
        self.scope(value.clone())
    }
}

impl<'profiler> ScopeWith<ZoneName> for &'profiler ProfilerZones {
    type Guard<'a>
        = ProfilerGuard<'profiler>
    where
        Self: 'a;

    fn scope_guard_with(&mut self, value: &ZoneName) -> Self::Guard<'_> {
        ProfilerGuard::new(*self, value.clone())
    }
}

/// A depth-first traversal over the paths recorded by a profiler.
pub struct ZoneTraversal<'a> {
    profiler: &'a ProfilerZones,
    pending: Vec<Vec<ZoneName>>,
}

impl<'a> ZoneTraversal<'a> {
    fn new(profiler: &'a ProfilerZones) -> Self {
        let mut pending = profiler
            .children(&[])
            .into_iter()
            .map(|(path, _)| path)
            .collect::<Vec<_>>();
        pending.reverse();
        Self { profiler, pending }
    }
}

impl<'a> Iterator for ZoneTraversal<'a> {
    type Item = (Vec<ZoneName>, ZoneHistory);

    fn next(&mut self) -> Option<Self::Item> {
        let path = self.pending.pop()?;
        let history = self.profiler.history(&path)?;
        let history = (*history).clone();

        let mut children = self
            .profiler
            .children(&path)
            .into_iter()
            .map(|(child, _)| child)
            .collect::<Vec<_>>();
        children.reverse();
        self.pending.extend(children);

        Some((path, history))
    }
}

static GLOBAL_PROFILER: OnceLock<Mutex<ProfilerZones>> = OnceLock::new();

fn global_profiler() -> &'static Mutex<ProfilerZones> {
    GLOBAL_PROFILER.get_or_init(|| Mutex::new(ProfilerZones::default()))
}

fn lock_global_profiler() -> MutexGuard<'static, ProfilerZones> {
    match global_profiler().lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

singleton_zst!(
    /// The process-wide profiler singleton.
    pub struct Profiler;
);

impl Profiler {
    /// Runs a read-only query while holding the global profiler lock.
    pub fn with<R>(self, f: impl FnOnce(&ProfilerZones) -> R) -> R {
        let profiler = lock_global_profiler();
        f(&profiler)
    }

    /// Runs a mutable query while holding the global profiler lock.
    pub fn with_mut<R>(self, f: impl FnOnce(&mut ProfilerZones) -> R) -> R {
        let mut profiler = lock_global_profiler();
        f(&mut profiler)
    }

    /// Returns a detached copy of the global profiler data.
    pub fn snapshot(self) -> ProfilerZones {
        self.with(Clone::clone)
    }

    /// Returns a detached copy of one global zone history.
    pub fn history<I, N>(self, path: I) -> Option<ZoneHistory>
    where
        I: IntoIterator<Item = N>,
        N: Into<ZoneName>,
    {
        self.with(|profiler| profiler.history_of(path).map(|history| (*history).clone()))
    }

    /// Returns a detached copy of the newest global zone sample.
    pub fn latest<I, N>(self, path: I) -> Option<Zone>
    where
        I: IntoIterator<Item = N>,
        N: Into<ZoneName>,
    {
        self.with(|profiler| profiler.latest_of(path).map(|zone| (*zone).clone()))
    }

    /// Creates or updates retention settings for an exact global zone path.
    pub fn configure_history<I, N>(self, path: I, max_history: usize, max_age: Option<Time>)
    where
        I: IntoIterator<Item = N>,
        N: Into<ZoneName>,
    {
        let path = path.into_iter().map(Into::into).collect::<Vec<_>>();
        self.with_mut(|profiler| profiler.configure_history(&path, max_history, max_age));
    }

    /// Creates or updates retention settings for a `/`-separated global zone path.
    pub fn configure_history_path(self, path: &str, max_history: usize, max_age: Option<Time>) {
        self.with_mut(|profiler| profiler.configure_history_path(path, max_history, max_age));
    }

    /// Returns a detached copy of one global history addressed by a `/`-separated path.
    pub fn history_path(self, path: &str) -> Option<ZoneHistory> {
        self.with(|profiler| Get::get(profiler, path).map(|history| (*history).clone()))
    }

    /// Returns a detached copy of the newest global sample addressed by a `/`-separated path.
    pub fn latest_path(self, path: &str) -> Option<Zone> {
        self.with(|profiler| profiler.latest_path(path).map(|zone| (*zone).clone()))
    }

    /// Traverses a detached snapshot of all global paths depth-first.
    pub fn traverse(self) -> impl Iterator<Item = (Vec<ZoneName>, ZoneHistory)> {
        let entries = self.snapshot().traverse().collect::<Vec<_>>();
        entries.into_iter()
    }

    /// Changes the global history limit for existing and future paths.
    pub fn set_max_history(self, max_history: usize) {
        self.with_mut(|profiler| profiler.set_max_history(max_history));
    }
}

impl Clear for Profiler {
    fn clear(&mut self) {
        self.with_mut(Clear::clear);
    }
}

impl<'path> CollectionIndex<&'path str> for Profiler {
    type Output = ZoneHistory;
    type Ref<'a> = Box<ZoneHistory> where Self: 'a;
}

impl<'path> Get<&'path str> for Profiler {
    fn get<'a>(&'a self, path: &'path str) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        self.with(|profiler| Get::get(profiler, path).map(|history| Box::new((*history).clone())))
    }
}

/// A guard that records one zone in the process-wide [`Profiler`] singleton.
pub struct ProfilerGlobalGuard {
    thread: ThreadId,
}

impl Drop for ProfilerGlobalGuard {
    fn drop(&mut self) {
        let profiler = lock_global_profiler();
        profiler.end_scope(self.thread);
    }
}

impl ScopeWith<ZoneName> for Profiler {
    type Guard<'a>
        = ProfilerGlobalGuard
    where
        Self: 'a;

    fn scope_guard_with(&mut self, value: &ZoneName) -> Self::Guard<'_> {
        let thread = lock_global_profiler().begin_scope(value.clone());
        ProfilerGlobalGuard { thread }
    }
}

pub mod prelude {
    pub use super::traits::*;
    pub use super::{
        Profiler, ProfilerGlobalGuard, ProfilerGuard, ProfilerZones, Zone, ZoneHistory, ZoneName,
        ZoneTraversal,
    };
}

pub mod traits {
    pub use hexga_core::{collections::{Clear, Get}, log::ScopeWith};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_nested_zones_and_traverses_the_tree() {
        let profiler = ProfilerZones::with_max_history(4);
        {
            let _outer = profiler.scope("frame");
            {
                let _update = profiler.scope("update");
            }
            {
                let _render = profiler.scope("render");
            }
        }

        let frame = profiler.latest_of(["frame"]).unwrap();
        assert!(frame.has_child(&ZoneName::from("update")));
        assert!(frame.has_child(&ZoneName::from("render")));

        let paths = profiler
            .traverse()
            .map(|(path, _)| path.iter().map(|name| name.to_string()).collect::<Vec<_>>())
            .collect::<Vec<_>>();
        assert_eq!(
            paths,
            vec![
                vec!["frame".to_owned()],
                vec!["frame".to_owned(), "render".to_owned()],
                vec!["frame".to_owned(), "update".to_owned()],
            ]
        );
    }

    #[test]
    fn retains_the_newest_history() {
        let profiler = ProfilerZones::with_max_history(2);
        for _ in 0..3 {
            let _zone = profiler.scope("repeated");
        }

        let history = profiler.history_of(["repeated"]).unwrap();
        assert_eq!(history.len(), 2);
        assert_eq!(profiler.sample_count(), 2);
        assert!(history.total_duration().secs() >= 0.0);
        assert!(history.average_duration().is_some());
    }

    #[test]
    fn global_profiler_can_be_queried_after_a_scope() {
        Clear::clear(&mut Profiler);
        Profiler.set_max_history(2);
        Profiler.scope_with(ZoneName::from("global"), |_| {});

        let snapshot = Profiler.snapshot();
        assert!(snapshot.latest_of(["global"]).is_some());
        let history = Profiler.get("global").unwrap();
        Clear::clear(&mut Profiler);
        assert_eq!(history.len(), 1);
        assert!(Profiler.get("global").is_none());
    }
}

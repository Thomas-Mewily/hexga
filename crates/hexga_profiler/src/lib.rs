#![doc = include_str!("../README.md")]

use std::{borrow::Cow, collections::{HashMap, HashSet, VecDeque}};

use hexga_core::{self as _, collections::Push, log::ScopeWith, utils::singleton_zst};
use hexga_time::{self as _, Time};


pub mod prelude { pub use super::traits::*; }
pub mod traits {}

pub type ZoneName = Cow<'static, str>;

pub struct ProfilerZones
{
    zones: HashMap<Vec<ZoneName>, Zone>,
    // begin() push a new zone name, end() pop it.
    current: Vec<ZoneName>,
}

pub struct ProfilerGuard<'a>
{
    profiler: &'a mut ProfilerZones,
}
impl<'a> ProfilerGuard<'a>
{
    fn new(profiler: &'a mut ProfilerZones, name: ZoneName) -> Self
    {
        profiler.current.push(name);
        Self { profiler }
    }
}
impl<'a> Drop for ProfilerGuard<'a>
{
    fn drop(&mut self) {
        self.profiler.current.pop();
    }
}
impl ScopeWith<ZoneName> for ProfilerZones
{
    type Guard<'a> = ProfilerGuard<'a>
    where
        Self: 'a;

    fn scope_guard_with(&mut self, value: &ZoneName) -> Self::Guard<'_> {
        ProfilerGuard::new(self, value)
    }
}

singleton_zst!(pub struct Profiler;);

impl ScopeWith<ZoneName> for Profiler
{
    // topdo
}


pub struct Zone
{
    //pub name : ZoneName,
    pub begin: Time,
    pub end: Time,
    pub child : HashSet<ZoneName>,
}

pub struct ZoneHistory
{
    max_history: usize,
    zones : VecDeque<Zone>,
}
impl Default for ZoneHistory
{
    fn default() -> Self {
        Self { max_history: 1, zones: VecDeque::new() }
    }
}
impl Push<Zone> for ZoneHistory
{
    type Output=Option<Zone>;

    fn push(&mut self, value: Zone) -> Self::Output {
        self.zones.push_back(value);
        if self.zones.len() > self.max_history
        {
            self.zones.pop_front()
        }else { None }
    }
}


/*
pub struct ProfilerGuard

impl ScopeWith<ProfilerName> for Profiler
{
    type Guard<'a>
    where
        Self: 'a;

    fn scope_guard_with(&mut self, value: &ProfilerName) -> Self::Guard<'_> {
        todo!()
    }
}
*/

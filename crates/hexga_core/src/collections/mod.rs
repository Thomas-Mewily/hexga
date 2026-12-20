//! Collection operations that return owned values can acquire a guard for
//! the duration of the operation. For indexed access or peeking through
//! a lock or cell, acquire its guard first and use the collection traits
//! on that guard. This also keeps compound operations under one lock.

use super::*;

pub mod singly_linked;
pub use singly_linked::prelude::*;

re_export_item_from_std_or_alloc!(collections);

/*
#[cfg(feature = "std")]
mod default_associatif
{
    use super::*;

    pub type Map<K,V> = HashMap<K,V>;
    pub type Set<T> = HashSet<T>;
}
#[cfg(not(feature = "std"))]
mod default_associatif
{
    use super::*;

    pub type Map<K,V> = alloc::collections::btree::map::BTreeMap<K,V>;
    pub type Set<T> = alloc::collections::btree::map::BTreeSet<T>;
}
pub use default_associatif::*;
*/

use core::ops::Range;

mod length;
pub use length::*;

mod retain;
pub use retain::*;

mod get;
pub use get::*;

mod index_id;
pub use index_id::*;

mod capacity;
pub use capacity::*;

mod clear;
pub use clear::*;

mod merge;
pub use merge::*;

mod remove;
pub use remove::*;

mod push;
pub use push::*;

mod push_from_last;
pub use push_from_last::*;

mod insert;
pub use insert::*;

mod pop;
pub use pop::*;

mod dup;
pub use dup::*;

mod peek;
pub use peek::*;

//mod matches;
//pub use matches::*;

/*
mod insert_pop;
pub use insert_pop::*;
*/

/*
mod sequence;
pub use sequence::*;
*/

/*
// Generic view trait that also work for grid (because slice type some pointer metadata hack in deref)
mod view;
pub use view::*;

mod view_mut;
pub use view_mut::*;
*/

mod forward;
mod collection;
pub use collection::*;

pub mod prelude {
    #[allow(unused)]
    pub(crate) use super::collections::{BinaryHeap, LinkedList};

    pub use super::collections::{BTreeMap, BTreeSet, VecDeque};
    pub use crate::{string::String, vec::Vec};
    //pub use vec::Vec;

    #[cfg(feature = "std")]
    pub use super::collections::{HashMap, HashSet};
    pub use super::traits::*;
}

pub mod traits {
    pub use super::{
        capacity::*, clear::*, collection::*, dup::*, get::*, index_id::*, insert::*, length::*, merge::*, peek::*, pop::*, push::*, push_from_last::*, remove::*, retain::*,
    };
}

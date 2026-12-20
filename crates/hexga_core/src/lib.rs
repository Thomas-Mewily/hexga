#![doc = include_str!("../README.md")]
//#![feature(get_disjoint_mut_helpers)] // for https://doc.rust-lang.org/core/slice/trait.GetDisjointMutIndex.html
//#![feature(unsafe_cell_access)]
#![cfg_attr(all(feature = "std", feature = "feature_mapped_lock_guards"), feature(mapped_lock_guards))]
#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(not(feature = "std"))]
extern crate alloc;
#[cfg(not(feature = "std"))]
use alloc::collections::TryReserveError;
#[cfg(feature = "std")]
use std::collections::TryReserveError;

#[allow(unused)]
use core::hash::BuildHasher;
//use core::slice::GetDisjointMutIndex;
#[allow(unused)]
use core::{borrow::Borrow, hash::Hash, ops::{Index, IndexMut}, slice::SliceIndex};

#[cfg(feature = "std")]
use std::{
    ffi::{OsStr, OsString},
    path::{Path, PathBuf},
};

#[allow(unused_imports)]
#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Visitor, ser::SerializeStruct};

macro_rules! re_export_item_from_std_or_alloc {
    ($($segments:ident)::+) => {
        #[cfg(feature = "std")]
        pub use std::$($segments)::+;

        #[cfg(not(feature = "std"))]
        pub use ::alloc::$($segments)::+;
    };
}

macro_rules! re_export_items_from_std_or_alloc {
    ($($name:ident),+ $(,)?) => {
        $(
            #[allow(ambiguous_glob_reexports)]
            #[cfg(feature = "std")]
            pub use std::$name::*;
            #[allow(ambiguous_glob_reexports)]
            #[cfg(not(feature = "std"))]
            pub use ::alloc::$name::*;
        )+
    };
}

macro_rules! re_export_mod_from_std_or_alloc {
    /*
    // with rename
    ($name:ident as $alias:ident $(, $rest:tt)*) => {
        pub mod $alias {
            re_export_items_from_std_or_alloc!($name);
        }
        re_export_mod_from_std_or_alloc!($($rest),*);
    };
    */

    // without rename
    ($name:ident $(, $rest:tt)*) => {
        pub mod $name {
            re_export_items_from_std_or_alloc!($name);
        }
        re_export_mod_from_std_or_alloc!($($rest),*);
    };

    () => {};
}

macro_rules! re_export_item_from_std_or_core {
    ($($segments:ident)::+) => {
        #[cfg(feature = "std")]
        pub use std::$($segments)::+;

        #[cfg(not(feature = "std"))]
        pub use ::core::$($segments)::+;
    };
}

#[allow(unused)]
macro_rules! re_export_items_from_std_or_core {
    ($($name:ident),+ $(,)?) => {
        $(
            #[allow(ambiguous_glob_reexports)]
            #[cfg(feature = "std")]
            pub use std::$name::*;
            #[allow(ambiguous_glob_reexports)]
            #[cfg(not(feature = "std"))]
            pub use ::core::$name::*;
        )+
    };
}

#[allow(unused)]
macro_rules! re_export_mod_from_std_or_core {
    /*
    // with rename
    ($name:ident as $alias:ident $(, $rest:tt)*) => {
        pub mod $alias {
            re_export_items_from_std_or_core!($name);
        }
        re_export_mod_from_std_or_core!($($rest),*);
    };
    */

    // without rename
    ($name:ident $(, $rest:tt)*) => {
        pub mod $name {
            re_export_items_from_std_or_core!($name);
        }
        re_export_mod_from_std_or_core!($($rest),*);
    };

    () => {};
}

pub mod accessor;
pub mod allocation;
pub mod asynchrone;
pub mod boxed;
pub mod builder;
#[cfg(feature = "std")]
pub mod byte_str;
pub mod cell;
pub mod cfg;
pub mod collections;
pub mod default;
pub mod clone;
pub mod cmp;
pub mod hash;
pub mod format;
pub mod guard;
pub mod handle;
pub mod identity;
#[cfg(feature = "std")]
pub mod intern;
pub mod iter;
pub mod option;
pub mod range;
pub mod random;
pub mod rc;
pub mod shared;
pub mod sync;
#[macro_use]
pub mod macros;
pub mod convert;
pub mod marker;
pub mod primitive;
pub mod ptr;
pub mod result;
//pub mod run;
#[cfg(feature = "std")]
pub mod singleton;
pub mod str;
pub mod utils;
pub mod wrapper;
pub use hexga_bit as bit;
pub use hexga_log as log;
pub use hexga_map_on as map_on;

re_export_mod_from_std_or_core!(
    any, array, ascii, error, fmt, future, hint, mem, net, num, panic, pin, ops, task, // time <- Time don't work on WASM
    slice, // random
    borrow
);

#[cfg(feature = "std")]
pub mod io;
//re_export_mod_from_std_or_core!(io);

re_export_mod_from_std_or_alloc!(vec, string);

#[cfg(feature = "std")]
re_export_mod_from_std_or_alloc!(thread, fs, path);

use prelude::*;

pub mod prelude {
    pub use super::{hexga_prelude::*, std_prelude::*};
}

#[doc(hidden)]
pub mod modules {
    pub use super::{
        accessor,
        allocation,
        asynchrone,
        bit,
        boxed,
        builder,
        cell,
        cfg,
        collections,
        convert,
        default,
        format,
        guard,
        handle,
        iter,
        log,
        marker,
        ops,
        option,
        primitive,
        ptr,
        rc,
        result,
        shared,
        sync,
        //run,
        utils,
        wrapper,
    };
    pub use super::{any, array, ascii, borrow, clone, cmp, error, fmt, future, hash, hint, mem, net, num, panic, pin, slice, str, task};
    pub use crate::map_on;

    pub use super::{string, vec};

    #[cfg(feature = "std")]
    pub use super::{fs, io, path, thread};

    #[cfg(feature = "std")]
    pub use super::{byte_str, intern, singleton};
}

#[doc(hidden)]
/// Hexga specific prelude without the std.
///
/// You are probably looking for the `prelude` module.
pub mod hexga_prelude {
    #[rustfmt::skip]
    #[allow(unused_imports)]
    pub use super::{
        allocation::prelude::*,
        accessor::prelude::*,
        asynchrone::prelude::*,
        boxed::prelude::*,
        builder::prelude::*,
        collections::prelude::*,
        default::prelude::*,
        format::prelude::*,
        guard::prelude::*,
        clone::prelude::*,
        cmp::prelude::*,
        hash::prelude::*,
        handle::prelude::*,
        sync::prelude::*,
        option::prelude::*,
        iter::prelude::*,
        macros::prelude::*,
        marker::prelude::*,
        primitive::prelude::*,
        random::prelude::*,
        ptr::prelude::*,
        //run::*,
        utils::prelude::*,
        wrapper::prelude::*,
        result::prelude::*,
        shared::prelude::*,
        str::prelude::*,
        convert::prelude::*,
        bit::prelude::*,
        map_on::prelude::*,
        identity::prelude::*,
        log::prelude::*,
    };

    pub(crate) use super::{primitive::*, ptr::*};

    #[cfg(feature = "std")]
    pub use super::{byte_str::prelude::*, io::prelude::*, singleton::prelude::*};
}

#[doc(hidden)]
/// Hexga specific prelude without the std.
///
/// You are probably looking for the `prelude` module.
pub mod hexga_traits {
    #[rustfmt::skip]
    #[allow(unused_imports)]
    pub use super::{
        allocation::traits::*,
        accessor::traits::*,
        asynchrone::traits::*,
        boxed::traits::*,
        builder::traits::*,
        collections::traits::*,
        collections::traits::*,
        default::traits::*,
        format::traits::*,
        guard::traits::*,
        clone::traits::*,
        cmp::traits::*,
        hash::traits::*,
        handle::traits::*,
        sync::traits::*,
        /*
        option::traits::*,
        iter::traits::*,
        macros::traits::*,
        marker::traits::*,
        primitive::traits::*,
        */
        random::traits::*,
        ptr::traits::*,
        //run::*,
        utils::traits::*,
        wrapper::traits::*,
        result::traits::*,
        shared::traits::*,
        str::traits::*,
        convert::traits::*,
        bit::traits::*,
        //map_on::traits::*,
        collections::traits::*,
        identity::traits::*,
        log::traits::*,
    };

    #[cfg(feature = "std")]
    #[allow(unused_imports)] // The byte_str traits module is currently empty.
    pub use super::{byte_str::traits::*, io::traits::*};
}

#[doc(hidden)]
/// Std specific prelude.
///
/// You are probably looking for the `prelude` module.
pub mod std_prelude {
    // todo: use derive_more for Deref, DerefMut ? https://crates.io/crates/derive_more
    pub use core::{
        cmp::Ordering,
        convert::{AsMut, AsRef},
        hash::{Hash, Hasher},
        ops::{Deref, DerefMut},
    };
    re_export_items_from_std_or_core!(prelude);
}

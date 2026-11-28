#![allow(unused_imports)]
use hexga_core::prelude::*;
use hexga_encoding::prelude::*;
use hexga_io::prelude::*;
use hexga_io::{FileSystemReadRootUnsandboxed, FileSystemWriteRootUnsandboxed};
use hexga_utils::dirty::{DirtyTime, prelude::*};
use hexga_time::prelude::*;
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};

#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Visitor, ser::SerializeStruct};

/// Do the assets and files resolve their path by default (see [`GetAutoResolve`])?
///
/// `true` with the feature `io_resolve` (on by default). Can be changed at runtime with [`Assets`].
pub const RESOLVE: bool = cfg!(feature = "io_resolve");

mod utils;
use utils::*;

mod hot_reload;
pub use hot_reload::*;

mod auto_save;
pub use auto_save::*;

mod auto_resolve;
pub use auto_resolve::*;

mod get_set_file_system;
pub use get_set_file_system::*;

mod get_sandbox;
pub use get_sandbox::*;

mod file;
pub use file::*;

mod load_save;
pub use load_save::*;

mod manager;
pub use manager::*;

mod asset;
pub use asset::*;

mod asset_value;
pub use asset_value::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{File, 
        AssetLifetime,
        Asset, AssetsOfType, Assets 
    };
}

pub mod traits {
    pub use hexga_core::ptr::PtrEq;
    pub use super::{AutoSave, FileSystemLoadSave, FileSystemSave, GetAutoResolve, GetFileSystem, GetSandbox, HotReload, SetAutoResolve, SetFileSystem, Persistant, SaveIfUnchanged, Saveable};
}

#![doc = include_str!("../README.md")]
#![allow(unused_imports)]
use hexga_core::prelude::*;
use hexga_encoding::prelude::*;
use hexga_io::prelude::*;
use hexga_utils::dirty::{DirtyTime, prelude::*};
use hexga_time::prelude::*;
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};

#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Visitor, ser::SerializeStruct};

/// Do the assets and files resolve their path by default (see [`GetAutoResolve`])?
///
/// `true`, unless the feature `io_no_resolve` is enabled. Can be changed at runtime with [`Assets`].
pub const RESOLVE: bool = !cfg!(feature = "io_no_resolve");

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

/// Used by the macros that embed files (see [`embbed_dir!`]).
pub use hexga_io as io;
pub use hexga_io::{embbed_dir, embbed_file, map_on_dir, map_on_file, on_wasm, wasm_embbed_dir, wasm_embbed_file};


mod file;
pub use file::*;

mod load_save;
pub use load_save::*;

mod manager;
pub use manager::*;

mod asset;
pub use asset::*;

mod portion;
pub use portion::*;

// AssetCow is disabled because it is currently unused.
// mod asset_cow;
// pub use asset_cow::*;

mod asset_value;
pub use asset_value::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{File, 
        AssetInfo, AssetLifetime,
        Asset, Portion, ByReference, ByValue, /* AssetCow, */ AssetsOfType, Assets,
        embbed_dir, embbed_file, map_on_dir, map_on_file, on_wasm, wasm_embbed_dir, wasm_embbed_file,
    };
}

pub mod traits {
    pub use hexga_core::ptr::PtrEq;
    pub use super::{AutoSave, FileSystemLoadSave, FileSystemSave, GetAutoResolve, HotReload, Persistent, SaveIfUnchanged, Saveable, SetAutoResolve, SetFileSystem, SetFsCwd, ToAsset, /* ToAssetCow, */ ToFile};
    pub use hexga_io::{GetFileSystem, GetFsCwd};
}

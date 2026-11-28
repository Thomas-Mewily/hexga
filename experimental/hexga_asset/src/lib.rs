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

mod utils;
use utils::*;

mod reload;
pub use reload::*;

mod auto_save;
pub use auto_save::*;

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
    pub use super::{AssetData, AssetGlobal, AssetIn, AssetLifetime, AssetsOfTypeData, AssetsOfType, AssetsOfTypeIn, Assets, FileData, FileGlobal, FileIn};
}

pub mod traits {
    pub use super::{AutoSave, FileSystemLoadSave, FileSystemSave, HotReload, Persistant, SaveIfUnchanged, Saveable};
}

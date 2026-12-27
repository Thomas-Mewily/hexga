#![doc = include_str!("../README.md")]
use hexga_array_vec::ArrayVec;
use hexga_asset::prelude::*;
use hexga_calendar::{Date, DateTime, TimeOfDay};
use hexga_core::{collections::*, handle::CloneHandle, singleton::SingletonLazyMutex, utils::singleton_zst};
use hexga_encoding::prelude::*;
use hexga_io::{FileTypeExt, prelude::*};
use hexga_log::warn;
use hexga_native::Native;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::{
    collections::BTreeMap,
    fmt::{Debug, Display, Formatter, Result as FmtResult, Write},
    ops::Deref,
    str::FromStr,
    sync::{Arc, LazyLock},
};

mod locale_id;
pub use locale_id::*;

mod translations;
pub use translations::*;

mod format;
pub use format::*;

mod builtin;
use builtin::*;

mod locale;
pub use locale::*;

pub mod prelude {
    pub use super::{KeyboardLayout, Locale, LocaleFormat, LocaleID, LocaleLabel, Locales, TextDirection, Translation, Translations};
    pub use hexga_io::traits::Sources;
}

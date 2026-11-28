//! Read and write files, in a sandbox (see [`IoSandbox`]).
//!
//! # The three levels of path
//!
//! The functions and traits are named after what their path is relative to:
//!
//! | Name | Relative to | Read / Write | Path of a value |
//! |---|---|---|---|
//! | nothing (ex: `read_bytes`) | the home of the sandbox. Starting with `/`: its root | [`FileSystemRead`] / [`FileSystemWrite`] | [`GetPath`] |
//! | `_root` (ex: `read_bytes_root`) | the root of the sandbox | [`FileSystemReadRoot`] / [`FileSystemWriteRoot`] | [`GetPathRoot`] |
//! | `_root_unsandboxed` (ex: `read_bytes_root_unsandboxed`) | the root of the file system. Nothing is checked | [`FileSystemReadRootUnsandboxed`] / [`FileSystemWriteRootUnsandboxed`] | [`GetPathRootUnsandboxed`] |
//!
//! Only [`FileSystemRead`] and [`FileSystemWrite`] are in the [prelude]. The others must be imported explicitly.
//!
//! # Resolved paths
//!
//! The functions ending with `_at` use the path as it is.
//! The other ones resolve it first: they add the missing extension (ex: `notes` is `notes.txt` if it is the only file named `notes`).
//!
//! ```ignore
//! use hexga_io::prelude::*;
//!
//! Io.write_bytes_at("notes.txt", b"buy milk")?;
//! assert_eq!(Io.read_bytes("notes")?, Io.read_bytes_at("notes.txt")?);
//! ```
#![allow(unused_imports)]
use std::borrow::Cow;
pub use std::path::{Path, PathBuf};
pub use std::{fs, io};

use hexga_core::prelude::*;
#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer};

mod file_kind;
pub use file_kind::*;

mod file_system;
pub use file_system::*;

mod common_io;
pub use common_io::*;

/*
mod path_wrapper;
pub use path_wrapper::*;
*/

mod path_extension;
pub use path_extension::*;

mod result;
pub use result::*;

mod sandbox;
pub use sandbox::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{
        Io, IoError, IoErrorKind, IoResult, IoSandbox, IoSandboxDropGuard, IoSandboxInternedPath, IoSandboxOf, IoSandboxPathBuf, Path, PathBuf,
    };
}

/// Only the file system traits relative to the home of the sandbox: [`FileSystemRead`] and [`FileSystemWrite`]
/// (see [the three levels of path](crate#the-three-levels-of-path)).
pub mod traits {
    pub use super::{
        FileSystem,

        FileSystemRead,
        FileSystemWrite,

        GetPath,
        GetPathRoot,
        GetPathRootUnsandboxed,
        //FsProvider,
        IoErrorExt,
        SetPath,
        SetPathRoot,
        SetPathRootUnsandboxed,
        ToPortablePath,
    };
    pub use hexga_core::utils::Scoped;
}

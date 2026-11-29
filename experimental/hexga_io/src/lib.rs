//! Read and write files, in a sandbox.
//!
//! # File systems
//!
//! - [`Io`]: a zero sized type giving access to the global file system of the platform (the disk), **without sandbox**.
//! - [`Fs`]: the swappable file system of the current thread, **used by default** (ex: to load an asset).
//!   It is a [`FsCursor`]: a file system ([`Io`] by default) and a current directory in it.
//! - [`SandboxedFileSystem`]: a file system inside a sandbox (see [`IoSandboxOf`]): its paths can't go outside of the root
//!   of the sandbox, even with a symbolic link.
//!
//! A new file system implements [`FileSystemDynRead`] and [`FileSystemDynWrite`] (dyn compatible),
//! and is used with [`FileSystemRead`] and [`FileSystemWrite`].
//!
//! # Sandbox the current file system for a scope
//!
//! ```ignore
//! use hexga_io::prelude::*;
//!
//! Fs.sandbox_root("mods/foo", || {
//!     Fs.read_bytes("level1.ron")?;                         // mods/foo/level1.ron
//!     assert!(Fs.read_bytes("../bar/level1.ron").is_err()); // outside of the root
//!     IoResult::Ok(())
//! })?;
//! ```
//!
//! # Resolved paths
//!
//! The functions ending with `_at` use the path as it is.
//! The other ones resolve it first: they add the missing extension (ex: `notes` is `notes.txt` if it is the only file named `notes`).
//!
//! ```ignore
//! use hexga_io::prelude::*;
//!
//! Fs.write_bytes_at("notes.txt", b"buy milk")?;
//! assert_eq!(Fs.read_bytes("notes")?, Fs.read_bytes_at("notes.txt")?);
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

mod path_extension;
pub use path_extension::*;

mod result;
pub use result::*;

mod sandbox;
pub use sandbox::*;

mod sandboxed;
pub use sandboxed::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{
        FS, Fs, FsCursor, IoError, IoErrorKind, IoResult, IoSandbox, IoSandboxInternedPath, IoSandboxOf, IoSandboxPathBuf, Path, PathBuf, SandboxedFileSystem,
    };
}

pub mod traits {
    pub use super::{FileSystem, FileSystemDyn, FileSystemDynRead, FileSystemDynWrite, FileSystemRead, FileSystemWrite, GetPath, IoErrorExt, NormalizeLexically, SetPath, ToPortablePath};
    pub use hexga_core::utils::Scoped;
}

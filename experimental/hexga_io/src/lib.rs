//! Read and write files, in a sandbox.
//!
//! # File systems
//!
//! - [`FsGlobal`]: a zero sized type giving access to the global file system of the platform (the disk), **without sandbox**.
//! - [`Fs`]: the swappable file system of the current thread, **used by default** (ex: to load an asset).
//!   It is a [`FsCwd`]: a file system ([`FsGlobal`] by default) and a current directory in it.
//! - [`FsSandboxed`]: a file system inside a sandbox (see [`IoSandboxOf`]): its paths can't go outside of the root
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

use hexga_time::prelude::*;
pub use std::io;
/// An opened file, as a `dyn` value (see [`FileSystemDynRead::dyn_read_file_at`] and [`FileSystemDynWrite::dyn_create_file_at`]).
pub use hexga_core::io::{SeekAndRead, SeekAndWrite};

use hexga_core::prelude::*;
#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer};

mod file_kind;
pub use file_kind::*;

mod metadata;
pub use metadata::*;

mod file_system;
pub use file_system::*;

mod fs;
pub use fs::*;

mod free_path;
pub use free_path::*;

mod path_extension;
pub use path_extension::*;

pub use hexga_core::io::{IoError, IoErrorExt, IoErrorKind, IoResult};

mod sandbox;
pub use sandbox::*;

mod get_file_system;
pub use get_file_system::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{
        FileSystem, Fs, CurrentWorkingDirectory, FsSandboxed, IoError, IoErrorKind, IoResult, IoSandbox, IoSandboxInternedPath, IoSandboxOf, IoSandboxPathBuf, Path, PathBuf,
    };
}

pub mod traits {
    pub use super::{GetFileSystem, GetFsCwd, FileSystemDyn, FileSystemFreePath, FileSystemDynRead, FileSystemDynWrite, FileSystemRead, FileSystemWrite, GetPath, IoErrorExt, FileSystemSandboxable, NormalizeLexically, PathCommon, PathDiagnostics, SetPath, ToPortablePath};
    pub use hexga_core::utils::{Scope, ScopeGuard};
}

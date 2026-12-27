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
//! Fs.sandbox_root_fn("mods/foo", || {
//!     Fs.read_bytes("level1.ron")?;                         // mods/foo/level1.ron
//!     assert!(Fs.read_bytes("../bar/level1.ron").is_err()); // outside of the root
//!     IoResult::Ok(())
//! })?;
//! ```
//!
//! # Embed files for the web
//!
//! On the web (`wasm32-unknown-unknown`) there is no disk: [`Fs`] is in memory. The files can be embedded in the binary
//! and written to it, only on the web (elsewhere, nothing is embedded: they are read from the disk):
//!
//! ```ignore
//! wasm_embbed_dir!("asset"); // asset/guard.png, asset/rock.png...
//! let bytes = Fs.read_bytes("asset/guard")?; // from the binary on the web, from the disk elsewhere
//! ```
//!
//! - [`embbed_file!`] and [`embbed_dir!`] embed files and write them to [`Fs`] (an [`FsMemory`] doesn't copy them).
//! - [`wasm_embbed_dir!`] and [`wasm_embbed_file!`] do it only on the web and on Android ([`on_wasm!`] compiles any code only on the web).
//! - [`map_on_file!`] and [`map_on_dir!`] give the embedded bytes and their [`IoMetadata`] to a macro.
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
// The macros (see `hexga_io_macro`) use `::hexga_io`, also in this crate.
extern crate self as hexga_io;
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

mod crossplatform;
pub use crossplatform::*;

mod reserved_dir;
pub use reserved_dir::*;

mod path_extension;
pub use path_extension::*;

mod profile;
pub use profile::*;

mod debug_tree;
pub use debug_tree::*;

pub use hexga_core::io::{IoError, IoErrorExt, IoErrorKind, IoResult};
/// The times of the files: [`std::time::SystemTime`], except on the web where its clock panics (see [`hexga_time::SystemTime`]).
pub use hexga_time::SystemTime;

mod sandbox;
pub use sandbox::*;

mod get_file_system;
pub use get_file_system::*;

mod sources;
pub use sources::*;

pub use hexga_io_macro::{embbed_dir, embbed_file, map_on_dir, map_on_file};
pub use hexga_core::utils::on_wasm;

/// Only on the web and on Android (their files are not beside the app): embed the file in the binary and write it to [`Fs`] (see
/// [`embbed_file!`]). Panics if it fails. Elsewhere it does nothing, and the file is read from the disk.
///
/// ```ignore
/// wasm_embbed_file!("asset/logo.png");
/// wasm_embbed_file!("asset/logo.png", "textures/logo.png"); // at another path in `Fs`
/// ```
#[macro_export]
macro_rules! wasm_embbed_file {
    ($($args:tt)*) => {
        #[cfg(any(all(target_arch = "wasm32", target_os = "unknown"), target_os = "android"))]
        {
            $crate::embbed_file!($($args)*).expect("failed to write the embedded file");
        }
    };
}

/// Only on the web and on Android (their files are not beside the app): embed the files of the directory in the binary and write
/// them to [`Fs`] (see [`embbed_dir!`]). Panics if it fails. Elsewhere it does nothing, and the files are read from the disk.
///
/// The way to ship the assets of a game on the web and on Android:
///
/// ```ignore
/// wasm_embbed_dir!("asset");
/// wasm_embbed_dir!("asset", "data"); // at another path in `Fs`
/// ```
#[macro_export]
macro_rules! wasm_embbed_dir {
    ($($args:tt)*) => {
        #[cfg(any(all(target_arch = "wasm32", target_os = "unknown"), target_os = "android"))]
        {
            $crate::embbed_dir!($($args)*).expect("failed to write the embedded directory");
        }
    };
}

pub mod prelude {
    pub use super::traits::*;
    pub use super::{
        FileSystem, Fs, CurrentWorkingDirectory, FsSandboxed, FsSource, TMP_DIR_NAME, CORRUPTED_DIR_NAME, RESERVED_DIR_MARKER_NAME, IoError, IoErrorKind, IoResult, IoSandbox, IoSandboxInternedPath, IoSandboxOf, IoSandboxPathBuf, Path, PathBuf,
        embbed_dir, embbed_file, map_on_dir, map_on_file, on_wasm, wasm_embbed_dir, wasm_embbed_file,
    };
}

pub mod traits {
    pub use super::{GetFileSystem, GetFsCwd, FileSystemDyn, FileSystemFreePath, FileSystemReservedDir, FileSystemProfile, FsDebugTree, CrossplatformPath, FileSystemDynRead, FileSystemDynWrite, FileSystemRead, FileSystemWrite, GetPath, IoErrorExt, FileSystemSandboxable, NormalizeLexically, PathCommon, PathConfig, PathDiagnostics, PathMimeType, SetPath, Sources, ToPortablePath};
    pub use hexga_core::utils::{Scope, ScopeWith};
}

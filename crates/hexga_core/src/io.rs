//! [`std::io`], re-exported manually: it contains unstable / experimental items.
//!
//! Also [`SeekAndRead`] and [`SeekAndWrite`]: an opened file, as a `dyn` value.
//!
//! The std io prelude is not re-exported here (the [`prelude`] module of this crate is a different one): use [`std::io::prelude`].

use core::fmt::Debug;
use std::path::Path;

pub use std::io::{
    BufReader, BufWriter, Bytes, Chain, Cursor, Empty, Error, IntoInnerError, IoSlice, IoSliceMut, LineWriter, Lines, PipeReader, PipeWriter, Repeat, Sink, Split,
    Stderr, StderrLock, Stdin, StdinLock, Stdout, StdoutLock, Take, WriterPanicked,
};
pub use std::io::{ErrorKind, SeekFrom};
pub use std::io::{BufRead, IsTerminal, Read, Seek, Write};
pub use std::io::{copy, empty, pipe, read_to_string, repeat, sink, stderr, stdin, stdout};

pub mod prelude {
    pub use super::traits::*;
    pub use super::{IoError, IoErrorKind, IoResult};
}

pub mod traits {
    pub use super::{IoErrorExt, SeekAndRead, SeekAndWrite};
}

pub type IoErrorKind = ErrorKind;
pub type IoError = Error;
pub type IoResult<T = ()> = Result<T, IoError>;

pub trait IoErrorExt {
    fn new_with_path<E>(kind: IoErrorKind, error: E, path: impl AsRef<Path>) -> IoError
    where
        E: Debug + 'static;
}

impl IoErrorExt for IoError {
    fn new_with_path<E>(kind: IoErrorKind, error: E, path: impl AsRef<Path>) -> IoError
    where
        E: Debug + 'static,
    {
        IoError::new(kind, format!("{:?} at path: {}", error, path.as_ref().display()))
    }
}

/// Trait combining Seek and Read, return value for opening files
pub trait SeekAndRead: Seek + Read {}

/// Trait combining Seek and Write, return value for writing files
pub trait SeekAndWrite: Seek + Write {}

impl<T> SeekAndRead for T where T: Seek + Read {}

impl<T> SeekAndWrite for T where T: Seek + Write {}

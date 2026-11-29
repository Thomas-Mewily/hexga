use super::*;
use std::time::SystemTime;

/// What a file system knows about a file (see [`FileSystemDynRead::dyn_metadata_at`]).
///
/// The times are `None` if the file system doesn't know them.
/// Built with [`Self::new`] and the `with_` functions (ex: `IoMetadata::new(file_type, len).with_modified(time)`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct IoMetadata {
    file_type: FileType,
    len: u64,
    created: Option<SystemTime>,
    modified: Option<SystemTime>,
    accessed: Option<SystemTime>,
}

impl IoMetadata {
    /// Without any time.
    pub const fn new(file_type: FileType, len: u64) -> Self {
        Self {
            file_type,
            len,
            created: None,
            modified: None,
            accessed: None,
        }
    }

    /// The kind of file (file, directory, symbolic link).
    pub const fn file_type(&self) -> FileType {
        self.file_type
    }
    /// The size in bytes.
    pub const fn len(&self) -> u64 {
        self.len
    }
    /// When the file was created.
    pub const fn created(&self) -> Option<SystemTime> {
        self.created
    }
    /// When the file was modified for the last time.
    pub const fn modified(&self) -> Option<SystemTime> {
        self.modified
    }
    /// When the file was accessed for the last time.
    pub const fn accessed(&self) -> Option<SystemTime> {
        self.accessed
    }

    pub const fn with_created(self, created: Option<SystemTime>) -> Self {
        Self { created, ..self }
    }
    pub const fn with_modified(self, modified: Option<SystemTime>) -> Self {
        Self { modified, ..self }
    }
    pub const fn with_accessed(self, accessed: Option<SystemTime>) -> Self {
        Self { accessed, ..self }
    }
}

/// The paths of the content of a directory (see [`FileSystemDynRead::dyn_read_dir_at`]).
pub type IoReadDir = Box<dyn Iterator<Item = IoResult<PathBuf>> + Send>;
pub type IoReadFile = Box<dyn SeekAndRead + Send>;
pub type IoWriteFile = Box<dyn SeekAndWrite + Send>;
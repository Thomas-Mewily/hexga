use super::*;

/// Something stored in a file system (like an allocator, see [`FileSystemLoadSave`]).
pub trait GetFileSystem {
    type FileSystem: FileSystem;

    /// The file system it is stored in.
    /// Owned, so it can be implemented behind a lock (ex: [`Asset`]): the file systems are handles (see [`Handle`]).
    fn fs(&self) -> Self::FileSystem;
}

/// Move something to another file system.
pub trait SetFileSystem {
    type FileSystem: FileSystem;

    /// Use the file at the same path in `fs`: the value is loaded from it.
    ///
    /// The unsaved changes are saved in the old file system first.
    /// If the file can't be found / loaded in `fs` (or the changes can't be saved), nothing is changed and `fs` is returned.
    fn set_fs(&mut self, fs: Self::FileSystem) -> Result<(), Self::FileSystem>;
}

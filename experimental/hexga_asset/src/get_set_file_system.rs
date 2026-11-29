use super::*;

/// Something stored in a file system, at a position in it (see [`FsCursor`]).
///
/// Its path is relative to the current directory of its cursor (see [`GetPath`]).
pub trait GetFsCursor {
    /// Cheap to clone (see [`Handle`]).
    fn cursor(&self) -> FsCursor;
}

/// Move something to another cursor (file system and current directory).
pub trait SetFsCursor {
    /// Use the file at the same relative path from `cursor`: the value is loaded from it.
    ///
    /// The unsaved changes are saved with the old cursor first.
    /// If the file can't be found / loaded (or the changes can't be saved), nothing is changed: `cursor` is returned with the error.
    fn set_cursor(&mut self, cursor: FsCursor) -> Result<(), (FsCursor, FileError)>;
}

/// The file system something is stored in (see [`GetFsCursor`]).
pub trait GetFileSystem {
    /// Cheap to clone (see [`Handle`]).
    fn fs(&self) -> FS;
}
impl<T> GetFileSystem for T
where
    T: GetFsCursor + ?Sized,
{
    fn fs(&self) -> FS {
        self.cursor().fs().clone_handle()
    }
}

/// Move something to another file system, keeping its current directory (see [`SetFsCursor`]).
pub trait SetFileSystem {
    fn set_fs(&mut self, fs: FS) -> Result<(), (FS, FileError)>;
}
impl<T> SetFileSystem for T
where
    T: GetFsCursor + SetFsCursor + ?Sized,
{
    fn set_fs(&mut self, fs: FS) -> Result<(), (FS, FileError)> {
        let cursor = FsCursor::with_current_dir(fs, self.cursor().current_dir().clone_handle());
        self.set_cursor(cursor).map_err(|(cursor, e)| (cursor.fs().clone_handle(), e))
    }
}

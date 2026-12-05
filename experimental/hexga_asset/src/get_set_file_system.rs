use super::*;

/// Move something to another cursor (file system and current directory).
pub trait SetFsCwd {
    /// Use the file at the same relative path from `cursor`: the value is loaded from it.
    ///
    /// The unsaved changes are saved with the old cursor first.
    /// If the file can't be found / loaded (or the changes can't be saved), nothing is changed: `cursor` is returned with the error.
    fn set_current_fs_cwd(&mut self, cursor: CurrentWorkingDirectory) -> Result<(), (CurrentWorkingDirectory, FileError)>;
}

/// Move something to another file system, keeping its current directory (see [`SetFsCwd`]).
pub trait SetFileSystem {
    fn set_current_fs(&mut self, fs: FileSystem) -> Result<(), (FileSystem, FileError)>;
}
impl<T> SetFileSystem for T
where
    T: GetFsCwd + SetFsCwd + ?Sized,
{
    fn set_current_fs(&mut self, fs: FileSystem) -> Result<(), (FileSystem, FileError)> {
        let cursor = CurrentWorkingDirectory::with_current_dir(fs, self.current_fs_cwd().current_dir().clone_handle());
        self.set_current_fs_cwd(cursor).map_err(|(cursor, e)| (cursor.current_fs(), e))
    }
}

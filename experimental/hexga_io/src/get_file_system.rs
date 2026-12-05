use super::*;

/// Something stored in a file system, at a position in it (see [`FsCwd`]).
///
/// Its path is relative to the current directory of its cursor (see [`GetPath`]).
pub trait GetFsCwd {
    /// Cheap to clone (see [`Handle`]).
    fn current_fs_cwd(&self) -> CurrentWorkingDirectory;
}

/// The file system something is stored in (see [`GetFsCwd`]).
pub trait GetFileSystem {
    /// Cheap to clone (see [`Handle`]).
    fn current_fs(&self) -> FileSystem;
}
impl<T> GetFileSystem for T
where
    T: GetFsCwd + ?Sized,
{
    fn current_fs(&self) -> FileSystem {
        self.current_fs_cwd().fs
    }
}

/// Itself.
impl GetFsCwd for CurrentWorkingDirectory {
    fn current_fs_cwd(&self) -> CurrentWorkingDirectory {
        self.clone_handle()
    }
}

/// The [current](Fs::current) cursor of this thread.
impl GetFsCwd for Fs {
    fn current_fs_cwd(&self) -> CurrentWorkingDirectory {
        self.current()
    }
}

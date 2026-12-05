use super::*;
use std::time::SystemTime;

/// A file system without any file: every operation fail with [`IoErrorKind::Unsupported`].
///
/// Useful to forbid any access (ex: `Fs.scope_fs(FileSystem::new(FsNone), ...)`), or as a placeholder.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FsNone;

impl CloneHandle for FsNone {}

impl FsNone {
    fn error() -> IoError {
        IoError::new(IoErrorKind::Unsupported, "No file system")
    }
}

impl FileSystemDynRead for FsNone {
    fn dyn_read_file_at(&self, _path: &Path) -> IoResult<IoReadFile> {
        Err(Self::error())
    }
    fn dyn_read_bytes_at(&self, _path: &Path) -> IoResult<Cow<'static, [u8]>> {
        Err(Self::error())
    }
    fn dyn_read_dir_at(&self, _path: &Path) -> IoResult<IoReadDir> {
        Err(Self::error())
    }
    fn dyn_read_link_at(&self, _path: &Path) -> IoResult<PathBuf> {
        Err(Self::error())
    }
    fn dyn_metadata_at(&self, _path: &Path) -> IoResult<IoMetadata> {
        Err(Self::error())
    }
    fn dyn_file_type_at(&self, _path: &Path) -> IoResult<FileType> {
        Err(Self::error())
    }
    fn dyn_try_exist_at(&self, _path: &Path) -> IoResult<bool> {
        Err(Self::error())
    }
    fn dyn_canonicalize(&self, _path: &Path) -> IoResult<PathBuf> {
        Err(Self::error())
    }
}

impl FileSystemDynWrite for FsNone {
    fn dyn_create_file_at(&self, _path: &Path) -> IoResult<IoWriteFile> {
        Err(Self::error())
    }
    fn dyn_append_file_at(&self, _path: &Path) -> IoResult<IoWriteFile> {
        Err(Self::error())
    }
    fn dyn_write_bytes_at(&self, _path: &Path, _value: &[u8]) -> IoResult {
        Err(Self::error())
    }
    fn dyn_create_dir(&self, _path: &Path) -> IoResult {
        Err(Self::error())
    }
    fn dyn_remove_at(&self, _path: &Path) -> IoResult {
        Err(Self::error())
    }
    fn dyn_move_to_at(&self, _from: &Path, _to: &Path) -> IoResult {
        Err(Self::error())
    }
    fn dyn_copy_at(&self, _src: &Path, _dest: &Path) -> IoResult {
        Err(Self::error())
    }
    fn dyn_set_creation_time_at(&self, _path: &Path, _time: SystemTime) -> IoResult {
        Err(Self::error())
    }
    fn dyn_set_modification_time_at(&self, _path: &Path, _time: SystemTime) -> IoResult {
        Err(Self::error())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_operation_fail() {
        let unsupported = |result: IoResult<()>| assert_eq!(result.unwrap_err().kind(), IoErrorKind::Unsupported);
        unsupported(FsNone.read_bytes("a.txt").map(|_| ()));
        unsupported(FsNone.read_dir_at("/").map(|_| ()));
        unsupported(FsNone.metadata_at("a.txt").map(|_| ()));
        unsupported(FsNone.canonicalize_at("a.txt").map(|_| ()));
        unsupported(FsNone.try_exist_at("a.txt").map(|_| ()));
        unsupported(FsNone.write_bytes_at("a.txt", b"a"));
        unsupported(FsNone.create_dir("dir"));
        unsupported(FsNone.remove_at("a.txt"));
        unsupported(FsNone.move_to_at("a.txt", "b.txt"));
        // Even the same path (nothing to copy for the default implementation)
        unsupported(FsNone.copy_at("a.txt", "a.txt"));
        unsupported(FsNone.set_modification_time_at("a.txt", SystemTime::now()));
        assert!(!FsNone.exist("a.txt"));

        // Through a cursor and the current file system of the thread
        let cursor = CurrentWorkingDirectory::from_fs(FsNone);
        unsupported(cursor.read_bytes("a.txt").map(|_| ()));
        Fs.scope_fs(FileSystem::new(FsNone), || unsupported(Fs.write_bytes_at("a.txt", b"a")));
    }
}

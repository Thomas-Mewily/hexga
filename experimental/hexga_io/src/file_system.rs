use super::*;
use std::{any::Any, sync::Arc, time::SystemTime};

/// Read a file system. Dyn compatible: `&self` (a file system with a state use interior mutability) and `&Path`.
///
/// Only the `_at` operations: the path is used as it is (not resolved).
/// Implement it for a new file system, and use [`FileSystemRead`] to read it.
pub trait FileSystemDynRead {
    #[doc(hidden)]
    fn dyn_read_bytes_at(&self, path: &Path) -> IoResult<Cow<'static, [u8]>>;
    /// The paths of the content of the directory.
    #[doc(hidden)]
    fn dyn_read_dir_at(&self, path: &Path) -> IoResult<Vec<IoResult<PathBuf>>>;
    #[doc(hidden)]
    fn dyn_read_link_at(&self, path: &Path) -> IoResult<PathBuf>;
    #[doc(hidden)]
    fn dyn_file_type_at(&self, path: &Path) -> IoResult<FileType>;
    #[doc(hidden)]
    fn dyn_modified_at(&self, path: &Path) -> IoResult<SystemTime>;
    /// The existing files with the same name as the path, whatever their extension. If the path has an extension: the path itself.
    #[doc(hidden)]
    fn dyn_resolve_paths(&self, path: &Path) -> IoResult<Vec<PathBuf>>;
    #[doc(hidden)]
    fn dyn_try_exist_at(&self, path: &Path) -> IoResult<bool> {
        self.dyn_file_type_at(path)?;
        Ok(true)
    }
    
    /// Make the path absolute in this file system (ex: relative to its current directory).
    /// It doesn't need to be normalized (see [`NormalizeLexically`]), and can fail if the path is invalid (ex: outside of a sandbox).
    #[doc(hidden)]
    fn dyn_absolute(&self, path: &Path) -> IoResult<PathBuf>;
    /// Canonicalize the path, and follow its symbolic links (as far as it exist).
    #[doc(hidden)]
    fn dyn_canonicalize(&self, path: &Path) -> IoResult<PathBuf> {
        Ok(NormalizeLexically::normalize_lexically(self.dyn_absolute(path)?.as_path())?)
    }

}

/// Write a file system. Dyn compatible (see [`FileSystemDynRead`]).
///
/// Implement it for a new file system, and use [`FileSystemWrite`] to write it.
pub trait FileSystemDynWrite: FileSystemDynRead {
    /// Write the file, and create its missing parent directories.
    #[doc(hidden)]
    fn dyn_write_bytes_at(&self, path: &Path, value: &[u8]) -> IoResult;
    /// Create the directory and its missing parents. A file in the way is removed.
    #[doc(hidden)]
    fn dyn_create_dir(&self, path: &Path) -> IoResult;
    /// Remove the file, or the directory and its content. Ok if it doesn't exist.
    #[doc(hidden)]
    fn dyn_remove_at(&self, path: &Path) -> IoResult;
    /// Move the file or directory, replacing the destination.
    #[doc(hidden)]
    fn dyn_rename_at(&self, from: &Path, to: &Path) -> IoResult;
    #[doc(hidden)]
    fn dyn_set_modified_at(&self, path: &Path, time: SystemTime) -> IoResult;
}

/// Read a file system (see [`FileSystemDynRead`]).
///
/// The `_at` functions use the path as it is. The other ones resolve it first: they add the missing extension
/// (see [`Self::resolve_path`]).
pub trait FileSystemRead: FileSystemDynRead {
    /// Check if the file exist.
    #[must_use]
    fn exist<P: AsRef<Path>>(&self, path: P) -> bool {
        self.try_exist(path).is_ok_and(|exist| exist)
    }
    /// Check if the file exist.
    /// The path is not resolved.
    #[must_use]
    fn exist_at<P: AsRef<Path>>(&self, path: P) -> bool {
        self.try_exist_at(path).is_ok_and(|exist| exist)
    }
    /// Check if the file exist.
    fn try_exist<P: AsRef<Path>>(&self, path: P) -> IoResult<bool> {
        self.dyn_try_exist_at(&self.resolve_path(path)?)
    }
    /// Check if the file exist.
    /// The path is not resolved.
    fn try_exist_at<P: AsRef<Path>>(&self, path: P) -> IoResult<bool> {
        self.dyn_try_exist_at(path.as_ref())
    }

    /// Read the file.
    fn read_bytes<P: AsRef<Path>>(&self, path: P) -> IoResult<Cow<'static, [u8]>> {
        self.dyn_read_bytes_at(&self.resolve_path(path)?)
    }
    /// Read the file.
    /// The path is not resolved.
    fn read_bytes_at<P: AsRef<Path>>(&self, path: P) -> IoResult<Cow<'static, [u8]>> {
        self.dyn_read_bytes_at(path.as_ref())
    }

    /// The paths of the content of the directory.
    fn read_dir<P: AsRef<Path>>(&self, path: P) -> IoResult<Vec<IoResult<PathBuf>>> {
        self.dyn_read_dir_at(&self.resolve_path(path)?)
    }
    /// The paths of the content of the directory.
    /// The path is not resolved.
    fn read_dir_at<P: AsRef<Path>>(&self, path: P) -> IoResult<Vec<IoResult<PathBuf>>> {
        self.dyn_read_dir_at(path.as_ref())
    }

    /// Where the symbolic link point.
    fn read_link<P: AsRef<Path>>(&self, path: P) -> IoResult<PathBuf> {
        self.dyn_read_link_at(&self.resolve_path(path)?)
    }
    /// Where the symbolic link point.
    /// The path is not resolved.
    fn read_link_at<P: AsRef<Path>>(&self, path: P) -> IoResult<PathBuf> {
        self.dyn_read_link_at(path.as_ref())
    }

    /// The kind of file (file, directory, symbolic link).
    fn file_type<P: AsRef<Path>>(&self, path: P) -> IoResult<FileType> {
        self.dyn_file_type_at(&self.resolve_path(path)?)
    }
    /// The kind of file (file, directory, symbolic link).
    /// The path is not resolved.
    fn file_type_at<P: AsRef<Path>>(&self, path: P) -> IoResult<FileType> {
        self.dyn_file_type_at(path.as_ref())
    }

    /// When the file was modified for the last time.
    fn modified<P: AsRef<Path>>(&self, path: P) -> IoResult<SystemTime> {
        self.dyn_modified_at(&self.resolve_path(path)?)
    }
    /// When the file was modified for the last time.
    /// The path is not resolved.
    fn modified_at<P: AsRef<Path>>(&self, path: P) -> IoResult<SystemTime> {
        self.dyn_modified_at(path.as_ref())
    }

    /// The existing files with the same name as the path, whatever their extension.
    /// If the path has an extension: the path itself.
    fn resolve_paths<P: AsRef<Path>>(&self, path: P) -> IoResult<Vec<PathBuf>> {
        self.dyn_resolve_paths(path.as_ref())
    }
    /// Add the missing extension: the only existing file with the same name, or the path itself if there is none.
    /// Fail if multiple files have the same name. The path is canonicalized.
    fn resolve_path<P: AsRef<Path>>(&self, path: P) -> IoResult<PathBuf> {
        let path = self.normalize_lexically(path)?;
        let mut paths = self.dyn_resolve_paths(&path)?;
        match paths.pop() {
            Some(_) if !paths.is_empty() => Err(IoError::new_with_path(IoErrorKind::InvalidInput, "Can't be resolved to multiple path", path)),
            Some(resolved) => Ok(resolved),
            None => Ok(path),
        }
    }
    /// Make the path absolute in this file system (ex: relative to its current directory). Not necessarily normalized (see [`Self::canonicalize`]).
    fn absolute<P: AsRef<Path>>(&self, path: P) -> IoResult<PathBuf> {
        self.dyn_absolute(path.as_ref())
    }
    /// Canonicalize the path lexically: absolute (see [`Self::absolute`]) and normalized (see [`NormalizeLexically`]).
    /// It works even if the file doesn't exist, and doesn't follow the symbolic links.
    fn normalize_lexically<P: AsRef<Path>>(&self, path: P) -> IoResult<PathBuf> {
        Ok(NormalizeLexically::normalize_lexically(self.dyn_absolute(path.as_ref())?.as_path())?)
    }
    /// Canonicalize the path, and follow its symbolic links (as far as it exist).
    fn real_path<P: AsRef<Path>>(&self, path: P) -> IoResult<PathBuf> {
        self.dyn_canonicalize(path.as_ref())
    }
}
impl<T> FileSystemRead for T where T: FileSystemDynRead + ?Sized {}

/// Write a file system (see [`FileSystemDynWrite`]).
///
/// The `_at` functions use the path as it is. The other ones resolve it first (see [`FileSystemRead::resolve_path`]).
pub trait FileSystemWrite: FileSystemDynWrite + FileSystemRead {
    /// Write the file, and create its missing parent directories. Return the resolved path.
    fn write_bytes<P: AsRef<Path>>(&self, path: P, value: &[u8]) -> IoResult<PathBuf> {
        let path = self.resolve_path(path)?;
        self.dyn_write_bytes_at(&path, value)?;
        Ok(path)
    }
    /// Write the file, and create its missing parent directories.
    /// The path is not resolved.
    fn write_bytes_at<P: AsRef<Path>>(&self, path: P, value: &[u8]) -> IoResult {
        self.dyn_write_bytes_at(path.as_ref(), value)
    }

    /// Create the directory and its missing parents. A file in the way is removed.
    fn create_dir<P: AsRef<Path>>(&self, path: P) -> IoResult {
        self.dyn_create_dir(path.as_ref())
    }

    /// Remove the file, or the directory and its content. Ok if it doesn't exist. Return the resolved path.
    fn remove<P: AsRef<Path>>(&self, path: P) -> IoResult<PathBuf> {
        let path = self.resolve_path(path)?;
        self.dyn_remove_at(&path)?;
        Ok(path)
    }
    /// Remove the file, or the directory and its content. Ok if it doesn't exist.
    /// The path is not resolved.
    fn remove_at<P: AsRef<Path>>(&self, path: P) -> IoResult {
        self.dyn_remove_at(path.as_ref())
    }

    /// Move the file or directory, replacing the destination. Return the resolved destination.
    fn rename<P: AsRef<Path>, Q: AsRef<Path>>(&self, from: P, to: Q) -> IoResult<PathBuf> {
        let from = self.resolve_path(from)?;
        let to = self.resolve_path(to)?;
        self.dyn_rename_at(&from, &to)?;
        Ok(to)
    }
    /// Move the file or directory, replacing the destination.
    /// The paths are not resolved.
    fn rename_at<P: AsRef<Path>, Q: AsRef<Path>>(&self, from: P, to: Q) -> IoResult {
        self.dyn_rename_at(from.as_ref(), to.as_ref())
    }

    /// Change when the file was modified for the last time.
    fn set_modified<P: AsRef<Path>>(&self, path: P, time: SystemTime) -> IoResult {
        self.dyn_set_modified_at(&self.resolve_path(path)?, time)
    }
    /// Change when the file was modified for the last time.
    /// The path is not resolved.
    fn set_modified_at<P: AsRef<Path>>(&self, path: P, time: SystemTime) -> IoResult {
        self.dyn_set_modified_at(path.as_ref(), time)
    }
}
impl<T> FileSystemWrite for T where T: FileSystemDynWrite + ?Sized {}

/// A file system value: shared (like an allocator) and part of the identity of what it stores.
///
/// Implemented for all the file systems that can be read and written (see [`FileSystemDynRead`] and [`FileSystemDynWrite`]).
/// See [`FileSystemDyn`] to use it as a `dyn`, and [`SandboxedFileSystem`] to sandbox it.
pub trait FileSystem: FileSystemRead + FileSystemWrite + Handle + Eq + Hash + Async + Debug {}
impl<T> FileSystem for T where T: FileSystemRead + FileSystemWrite + Handle + Eq + Hash + Async + Debug {}

/// A shared file system (see [`FileSystemDyn`]): cheap to clone (see [`Handle`]).
pub type FS = Arc<dyn FileSystemDyn>;

/// A [`FileSystem`], dyn compatible: compared and hashed by value (see [`DynEq`] and [`DynHash`]).
pub trait FileSystemDyn: FileSystemDynWrite + Async + Debug + DynEq + DynHash {
    #[doc(hidden)]
    fn dyn_clone_in_box(&self) -> Box<dyn FileSystemDyn>;
    #[doc(hidden)]
    fn dyn_clone_in_arc(&self) -> Arc<dyn FileSystemDyn>;
}
impl<T> FileSystemDyn for T
where
    T: FileSystem,
{
    fn dyn_clone_in_box(&self) -> Box<dyn FileSystemDyn> {
        Box::new(self.clone_handle())
    }
    fn dyn_clone_in_arc(&self) -> Arc<dyn FileSystemDyn> {
        Arc::new(self.clone_handle())
    }
}

impl CloneIn<dyn FileSystemDyn> for dyn FileSystemDyn {
    fn clone_in_box(&self) -> Box<dyn FileSystemDyn> {
        self.dyn_clone_in_box()
    }
    fn clone_in_arc(&self) -> Arc<dyn FileSystemDyn> {
        self.dyn_clone_in_arc()
    }
}

impl PartialEq for dyn FileSystemDyn {
    fn eq(&self, other: &Self) -> bool {
        self.dyn_eq(other as &dyn Any)
    }
}
impl Eq for dyn FileSystemDyn {}
impl Hash for dyn FileSystemDyn {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (self as &dyn Any).type_id().hash(state);
        self.dyn_hash(state);
    }
}

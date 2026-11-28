use super::*;
use std::time::SystemTime;

/*
pub trait FileSystemGetCursor
{
    fn current_dir(&self) -> Result<PathBuf>;
}
pub trait FileSystemSetCursor
{
    fn set_current_dir(&self, path: PathBuf) -> Result<()>;
}
*/

/*
pub trait FileSystemNode
{

}
*/

// Replaced by `IoSandbox`: a sandbox is a runtime value, not a file system.
/*
pub trait FileSystemIsolated: FileSystemProvider {
    type HostFileSystem: FileSystem;

    /// The root of this isolated file system.
    /// Cant only read and write file/dir inside this root.
    fn isolated_root(&mut self) -> PathBuf;

    fn non_isolated_file_system() -> Self::HostFileSystem;

    /// Validates that a path is within the isolated root.
    /// Returns an error if the path escapes the root.
    fn validate_path<P: AsRef<Path>>(&mut self, path: P) -> IoResult<PathBuf> {
        let path = path.as_ref();

        let mut fs = Self::non_isolated_file_system();

        let mut full_path = fs.canonicalize(self.isolated_root())?;

        full_path.reserve(path.as_os_str().len() + 1);

        let mut depth = 0;
        //println!("{}", path.display());

        for (idx, c) in path.components().enumerate() {
            match c {
                std::path::Component::Prefix(prefix) => {
                    return Err(IoError::new_with_path(
                        IoErrorKind::InvalidFilename,
                        format!("found prefix {:?} in the middle of the path", prefix),
                        path,
                    ));
                }
                std::path::Component::RootDir => {
                    if idx != 0 {
                        return Err(IoError::new_with_path(
                            IoErrorKind::InvalidFilename,
                            "found root dir in the middle of the path".to_string(),
                            path,
                        ));
                    }
                }
                std::path::Component::CurDir => {
                    continue;
                } // Skip .,
                std::path::Component::ParentDir => {
                    if depth == 0 {
                        return Err(IoError::new_with_path(
                            IoErrorKind::InvalidFilename,
                            "Path attempts to escape root with '..'".to_string(),
                            path,
                        ));
                    }
                    depth -= 1;
                    full_path.pop();
                }
                std::path::Component::Normal(os_str) => {
                    depth += 1;
                    full_path.push(os_str);
                }
            }
        }

        Ok(full_path)
    }
}
impl<T> FileSystemDynRead for T
where
    T: FileSystemIsolated,
{
    fn dyn_read_bytes_at(&mut self, path: &Path) -> IoResult<Cow<'static, [u8]>> {
        Self::non_isolated_file_system().dyn_read_bytes_at(&self.validate_path(path)?)
    }

    fn dyn_read_dir_at(&mut self, path: &Path) -> IoResult<Vec<IoResult<PathBuf>>> {
        Self::non_isolated_file_system().dyn_read_dir_at(&self.validate_path(path)?)
    }

    fn dyn_read_link_at(&mut self, path: &Path) -> IoResult<PathBuf> {
        Self::non_isolated_file_system().dyn_read_link_at(&self.validate_path(path)?)
    }

    fn dyn_file_type_at(&mut self, path: &Path) -> IoResult<FileType> {
        Self::non_isolated_file_system().dyn_file_type_at(&self.validate_path(path)?)
    }

    fn dyn_resolve_paths(&mut self, path: &Path) -> IoResult<Vec<PathBuf>> {
        let root = self.isolated_root();
        let mut resolved = Self::non_isolated_file_system().dyn_resolve_paths(&self.validate_path(path)?)?;
        resolved.retain_mut(|p| match strip_prefix(p, &root) {
            Ok(stripped) => {
                *p = stripped;
                true
            }
            Err(_) => false,
        });
        Ok(resolved)
    }

    fn dyn_canonicalize(&mut self, path: &Path) -> IoResult<PathBuf> {
        let path = self.validate_path(path)?;
        let root = self.isolated_root();
        strip_prefix(&path, &root)
    }

    fn dyn_platform_path(&mut self, path: &Path) -> IoResult<PathBuf> {
        let path = self.validate_path(path)?;
        Self::non_isolated_file_system().dyn_platform_path(&path)
    }

    fn dyn_path_from_platform(&mut self, platform_path: &Path) -> IoResult<PathBuf> {
        let mut host = Self::non_isolated_file_system();
        let path = host.dyn_path_from_platform(platform_path)?;
        let root = host.canonicalize(self.isolated_root())?;
        strip_prefix(&path, &root)
    }
}

fn strip_prefix(path: &Path, root: &Path) -> IoResult<PathBuf> {
    match path.strip_prefix(root) {
        Ok(p) => Ok(p.to_path_buf()),
        Err(_err) => Err(IoError::new(
            IoErrorKind::InvalidInput,
            format!("Path '{:?}' is not within the isolated root '{:?}'", path, root),
        )),
    }
}

impl<T> FileSystemDynWrite for T
where
    T: FileSystemIsolated,
{
    fn dyn_write_bytes_at(&mut self, path: &Path, value: &[u8]) -> IoResult {
        Self::non_isolated_file_system().dyn_write_bytes_at(&self.validate_path(path)?, value)
    }

    fn dyn_create_dir(&mut self, path: &Path) -> IoResult {
        Self::non_isolated_file_system().dyn_create_dir(&self.validate_path(path)?)
    }

    fn dyn_remove_at(&mut self, path: &Path) -> IoResult {
        Self::non_isolated_file_system().dyn_remove_at(&self.validate_path(path)?)
    }

    fn dyn_rename_at(&mut self, from: &Path, to: &Path) -> IoResult {
        Self::non_isolated_file_system().dyn_rename_at(&self.validate_path(from)?, &self.validate_path(to)?)
    }
}
*/

// Replaced by a file system value: like an allocator, it is stored and cloned (ex: `hexga_asset::Asset`).
/*
pub trait FileSystemProvider {
    type FileSystem: FileSystem;
    fn file_system() -> Self::FileSystem;
}
*/

/// Read a file system with **unsandboxed** paths: relative to the root of the file system (see [`GetPathRootUnsandboxed`]).
/// Nothing is checked: it doesn't know about [`IoSandbox`].
///
/// Implemented by the file systems (ex: [`Io`]). Use [`FileSystemRead`] or [`FileSystemReadRoot`] to read in the [current sandbox](IoSandbox::current).
///
/// The `_at` functions use the path as it is. The other ones resolve it first: they add the missing extension
/// (see [`Self::resolve_path_root_unsandboxed`]).
pub trait FileSystemReadRootUnsandboxed {
    /// Read the file.
    /// The path is not resolved.
    #[must_use]
    fn read_bytes_root_unsandboxed_at(&mut self, path: &Path) -> IoResult<Cow<'static, [u8]>>;

    /// Read the content of the directory, as unsandboxed paths.
    /// The path is not resolved.
    #[must_use]
    fn read_dir_root_unsandboxed_at(&mut self, path: &Path) -> IoResult<Vec<IoResult<PathBuf>>>;

    /// Read where the symbolic link point.
    /// The path is not resolved.
    #[must_use]
    fn read_link_root_unsandboxed_at(&mut self, path: &Path) -> IoResult<PathBuf>;

    /// The kind of file (file, directory, symbolic link).
    /// The path is not resolved.
    #[must_use]
    fn file_type_root_unsandboxed_at(&mut self, path: &Path) -> IoResult<FileType>;

    /// When the file was modified for the last time.
    /// The path is not resolved.
    #[must_use]
    fn modified_root_unsandboxed_at(&mut self, path: &Path) -> IoResult<SystemTime>;

    /// The existing files with the same name as the path, whatever their extension.
    /// If the path has an extension: the path itself.
    #[must_use]
    fn resolve_paths_root_unsandboxed(&mut self, path: &Path) -> IoResult<Vec<PathBuf>>;

    /// Canonicalize the path lexically: it works even if the file doesn't exist, and doesn't follow the symbolic links.
    /// Fail when going above the root (ex: `/..`).
    #[must_use]
    fn canonicalize_root_unsandboxed(&mut self, path: &Path) -> IoResult<PathBuf>;

    /// Canonicalize the path, and follow its symbolic links (as far as it exist). Fail if a link can't be followed.
    /// By default: there is no symbolic link.
    #[must_use]
    fn real_path_root_unsandboxed(&mut self, path: &Path) -> IoResult<PathBuf> { self.canonicalize_root_unsandboxed(path) }

    /// Check if the file exist.
    /// The path is not resolved.
    #[must_use]
    fn try_exist_root_unsandboxed_at(&mut self, path: &Path) -> IoResult<bool> {
        self.file_type_root_unsandboxed_at(path)?;
        Ok(true)
    }

    /// Check if the file exist.
    /// The path is not resolved.
    #[must_use]
    fn exist_root_unsandboxed_at(&mut self, path: &Path) -> bool { self.try_exist_root_unsandboxed_at(path).is_ok_and(|exist| exist) }

    /// Add the missing extension: the only existing file with the same name, or the path itself if there is none.
    /// Fail if multiple files have the same name. The path is canonicalized.
    #[must_use]
    fn resolve_path_root_unsandboxed(&mut self, path: &Path) -> IoResult<PathBuf> {
        let path = self.canonicalize_root_unsandboxed(path)?;
        let mut paths = self.resolve_paths_root_unsandboxed(&path)?;
        if let Some(p) = paths.pop() {
            if !paths.is_empty() {
                return Err(IoError::new_with_path(IoErrorKind::InvalidInput, "Can't be resolved to multiple path", path));
            }
            return Ok(p);
        }
        Ok(path)
    }

    /// Check if the file exist.
    #[must_use]
    fn try_exist_root_unsandboxed(&mut self, path: &Path) -> IoResult<bool> {
        let path = self.resolve_path_root_unsandboxed(path)?;
        self.try_exist_root_unsandboxed_at(&path)
    }

    /// Check if the file exist.
    #[must_use]
    fn exist_root_unsandboxed(&mut self, path: &Path) -> bool { self.try_exist_root_unsandboxed(path).is_ok_and(|exist| exist) }

    /// Read the file.
    #[must_use]
    fn read_bytes_root_unsandboxed(&mut self, path: &Path) -> IoResult<Cow<'static, [u8]>> {
        let path = self.resolve_path_root_unsandboxed(path)?;
        self.read_bytes_root_unsandboxed_at(&path)
    }

    /// Read the content of the directory, as unsandboxed paths.
    #[must_use]
    fn read_dir_root_unsandboxed(&mut self, path: &Path) -> IoResult<Vec<IoResult<PathBuf>>> {
        let path = self.resolve_path_root_unsandboxed(path)?;
        self.read_dir_root_unsandboxed_at(&path)
    }

    /// Read where the symbolic link point.
    #[must_use]
    fn read_link_root_unsandboxed(&mut self, path: &Path) -> IoResult<PathBuf> {
        let path = self.resolve_path_root_unsandboxed(path)?;
        self.read_link_root_unsandboxed_at(&path)
    }

    /// The kind of file (file, directory, symbolic link).
    #[must_use]
    fn file_type_root_unsandboxed(&mut self, path: &Path) -> IoResult<FileType> {
        let path = self.resolve_path_root_unsandboxed(path)?;
        self.file_type_root_unsandboxed_at(&path)
    }

    /// When the file was modified for the last time.
    #[must_use]
    fn modified_root_unsandboxed(&mut self, path: &Path) -> IoResult<SystemTime> {
        let path = self.resolve_path_root_unsandboxed(path)?;
        self.modified_root_unsandboxed_at(&path)
    }
}

/// Write a file system with **unsandboxed** paths (see [`FileSystemReadRootUnsandboxed`]).
///
/// Use [`FileSystemWrite`] or [`FileSystemWriteRoot`] to write in the [current sandbox](IoSandbox::current).
pub trait FileSystemWriteRootUnsandboxed: FileSystemReadRootUnsandboxed {
    /// Write the file, and create its missing parent directories.
    /// The path is not resolved.
    #[must_use]
    fn write_bytes_root_unsandboxed_at(&mut self, path: &Path, value: &[u8]) -> IoResult;

    /// Create the directory and its missing parents. A file in the way is removed.
    #[must_use]
    fn create_dir_root_unsandboxed(&mut self, path: &Path) -> IoResult;

    /// Remove the file, or the directory and its content. Ok if it doesn't exist.
    /// The path is not resolved.
    #[must_use]
    fn remove_root_unsandboxed_at(&mut self, path: &Path) -> IoResult;

    /// Move the file or directory, replacing the destination. Can't move to another mount point.
    /// The paths are not resolved.
    #[must_use]
    fn rename_root_unsandboxed_at(&mut self, from: &Path, to: &Path) -> IoResult;

    /// Change when the file was modified for the last time.
    /// The path is not resolved.
    #[must_use]
    fn set_modified_root_unsandboxed_at(&mut self, path: &Path, time: SystemTime) -> IoResult;

    /// Write the file, and create its missing parent directories. Return the resolved path.
    #[must_use]
    fn write_bytes_root_unsandboxed(&mut self, path: &Path, value: &[u8]) -> IoResult<PathBuf> {
        let path = self.resolve_path_root_unsandboxed(path)?;
        self.write_bytes_root_unsandboxed_at(&path, value)?;
        Ok(path)
    }

    /// Remove the file, or the directory and its content. Ok if it doesn't exist. Return the resolved path.
    #[must_use]
    fn remove_root_unsandboxed(&mut self, path: &Path) -> IoResult<PathBuf> {
        let path = self.resolve_path_root_unsandboxed(path)?;
        self.remove_root_unsandboxed_at(&path)?;
        Ok(path)
    }

    /// Move the file or directory, replacing the destination. Can't move to another mount point.
    /// Return the resolved destination.
    #[must_use]
    fn rename_root_unsandboxed(&mut self, from: &Path, to: &Path) -> IoResult<PathBuf> {
        let from = self.resolve_path_root_unsandboxed(from)?;
        let to = self.resolve_path_root_unsandboxed(to)?;
        self.rename_root_unsandboxed_at(&from, &to)?;
        Ok(to)
    }

    /// Change when the file was modified for the last time.
    #[must_use]
    fn set_modified_root_unsandboxed(&mut self, path: &Path, time: SystemTime) -> IoResult {
        let path = self.resolve_path_root_unsandboxed(path)?;
        self.set_modified_root_unsandboxed_at(&path, time)
    }
}

/// A file system value. Like an allocator, it is stored and cloned (ex: `hexga_asset::Asset`),
/// and it is part of the identity of what it stores (`Eq + Hash`).
pub trait FileSystem: FileSystemWriteRootUnsandboxed + FileSystemReadRootUnsandboxed + Clone + Handle + Eq + Hash + Async {}
impl<F> FileSystem for F where F: FileSystemWriteRootUnsandboxed + FileSystemReadRootUnsandboxed + Clone + Handle + Eq + Hash + Async {}

/// A sandboxed operation, resolved or not (`_at`), done by the unsandboxed `_at` operation.
///
/// `$join` gives the unsandboxed path (see [`IoSandboxOf::join`] and [`IoSandboxOf::join_root`]).
/// The resolved variant resolves the path itself, before checking it (the resolved file can be a symbolic link).
macro_rules! sandboxed_fn {
    (
        $(#[$doc:meta])*
        $join:ident => fn $name:ident, $name_at:ident ($($arg:ident: $arg_ty:ty),*) -> $ret:ty => $op_at:ident
    ) => {
        $(#[$doc])*
        #[must_use]
        fn $name<P: AsRef<Path>>(&mut self, path: P $(, $arg: $arg_ty)*) -> $ret {
            let sandbox = IoSandbox::current();
            let path = sandbox.resolve_and_check(self, &sandbox.$join(path.as_ref()))?;
            self.$op_at(&path $(, $arg)*)
        }

        $(#[$doc])*
        /// The path is not resolved.
        #[must_use]
        fn $name_at<P: AsRef<Path>>(&mut self, path: P $(, $arg: $arg_ty)*) -> $ret {
            let sandbox = IoSandbox::current();
            let path = sandbox.canonicalize_and_check(self, &sandbox.$join(path.as_ref()))?;
            self.$op_at(&path $(, $arg)*)
        }
    };
}

/// Read a file system in the [current sandbox](IoSandbox::current), with paths **relative to its home** (see [`GetPath`]).
/// A path starting with `/` is relative to the root of the sandbox.
///
/// The `_at` functions use the path as it is. The other ones resolve it first: they add the missing extension
/// (see [`Self::resolve_path`]).
///
/// Fail with [`IoErrorKind::PermissionDenied`] if the path is outside of the root of the sandbox.
///
/// See also [`FileSystemReadRoot`] (relative to the root of the sandbox)
/// and [`FileSystemReadRootUnsandboxed`] (relative to the root of the file system, nothing is checked).
pub trait FileSystemRead: FileSystemReadRootUnsandboxed {
    /// Check if the file exist.
    #[must_use]
    fn exist<P: AsRef<Path>>(&mut self, path: P) -> bool { self.try_exist(path).is_ok_and(|exist| exist) }
    /// Check if the file exist.
    /// The path is not resolved.
    #[must_use]
    fn exist_at<P: AsRef<Path>>(&mut self, path: P) -> bool { self.try_exist_at(path).is_ok_and(|exist| exist) }

    sandboxed_fn! {
        /// Check if the file exist.
        join => fn try_exist, try_exist_at() -> IoResult<bool> => try_exist_root_unsandboxed_at
    }

    sandboxed_fn! {
        /// Read the file.
        join => fn read_bytes, read_bytes_at() -> IoResult<Cow<'static, [u8]>> => read_bytes_root_unsandboxed_at
    }

    sandboxed_fn! {
        /// Read where the symbolic link point.
        join => fn read_link, read_link_at() -> IoResult<PathBuf> => read_link_root_unsandboxed_at
    }

    sandboxed_fn! {
        /// The kind of file (file, directory, symbolic link).
        join => fn file_type, file_type_at() -> IoResult<FileType> => file_type_root_unsandboxed_at
    }

    sandboxed_fn! {
        /// When the file was modified for the last time.
        join => fn modified, modified_at() -> IoResult<SystemTime> => modified_root_unsandboxed_at
    }

    /// Read the content of the directory, relative to the home.
    #[must_use]
    fn read_dir<P: AsRef<Path>>(&mut self, path: P) -> IoResult<Vec<IoResult<PathBuf>>> {
        let sandbox = IoSandbox::current();
        let path = sandbox.resolve_and_check(self, &sandbox.join(path.as_ref()))?;
        let content = self.read_dir_root_unsandboxed_at(&path)?;
        Ok(content.into_iter().map(|p| p.map(|p| sandbox.path_from_root_unsandboxed(self, &p))).collect())
    }
    /// Read the content of the directory, relative to the home.
    /// The path is not resolved.
    #[must_use]
    fn read_dir_at<P: AsRef<Path>>(&mut self, path: P) -> IoResult<Vec<IoResult<PathBuf>>> {
        let sandbox = IoSandbox::current();
        let path = sandbox.canonicalize_and_check(self, &sandbox.join(path.as_ref()))?;
        let content = self.read_dir_root_unsandboxed_at(&path)?;
        Ok(content.into_iter().map(|p| p.map(|p| sandbox.path_from_root_unsandboxed(self, &p))).collect())
    }

    /// The existing files with the same name as the path, whatever their extension, relative to the home.
    /// If the path has an extension: the path itself.
    #[must_use]
    fn resolve_paths<P: AsRef<Path>>(&mut self, path: P) -> IoResult<Vec<PathBuf>> {
        let sandbox = IoSandbox::current();
        let path = sandbox.canonicalize_and_check(self, &sandbox.join(path.as_ref()))?;
        let paths = self.resolve_paths_root_unsandboxed(&path)?;
        Ok(paths.into_iter().map(|p| sandbox.path_from_root_unsandboxed(self, &p)).collect())
    }

    /// Add the missing extension: the only existing file with the same name, or the path itself if there is none.
    /// Fail if multiple files have the same name. The path is canonicalized.
    #[must_use]
    fn resolve_path<P: AsRef<Path>>(&mut self, path: P) -> IoResult<PathBuf> {
        let sandbox = IoSandbox::current();
        let path = sandbox.resolve_and_check(self, &sandbox.join(path.as_ref()))?;
        Ok(sandbox.path_from_root_unsandboxed(self, &path))
    }

    /// Canonicalize the path lexically: it works even if the file doesn't exist.
    #[must_use]
    fn canonicalize<P: AsRef<Path>>(&mut self, path: P) -> IoResult<PathBuf> {
        let sandbox = IoSandbox::current();
        let path = sandbox.canonicalize_and_check(self, &sandbox.join(path.as_ref()))?;
        Ok(sandbox.path_from_root_unsandboxed(self, &path))
    }
}
impl<T> FileSystemRead for T where T: FileSystemReadRootUnsandboxed + ?Sized {}

/// Read a file system in the [current sandbox](IoSandbox::current), with paths **relative to its root** (see [`GetPathRoot`]).
/// A leading `/` is ignored.
///
/// The `_at` functions use the path as it is. The other ones resolve it first: they add the missing extension
/// (see [`Self::resolve_path_root`]).
///
/// Fail with [`IoErrorKind::PermissionDenied`] if the path is outside of the root of the sandbox.
///
/// See also [`FileSystemRead`] (relative to the home of the sandbox).
pub trait FileSystemReadRoot: FileSystemReadRootUnsandboxed {
    /// Check if the file exist.
    #[must_use]
    fn exist_root<P: AsRef<Path>>(&mut self, path: P) -> bool { self.try_exist_root(path).is_ok_and(|exist| exist) }
    /// Check if the file exist.
    /// The path is not resolved.
    #[must_use]
    fn exist_root_at<P: AsRef<Path>>(&mut self, path: P) -> bool { self.try_exist_root_at(path).is_ok_and(|exist| exist) }

    sandboxed_fn! {
        /// Check if the file exist.
        join_root => fn try_exist_root, try_exist_root_at() -> IoResult<bool> => try_exist_root_unsandboxed_at
    }

    sandboxed_fn! {
        /// Read the file.
        join_root => fn read_bytes_root, read_bytes_root_at() -> IoResult<Cow<'static, [u8]>> => read_bytes_root_unsandboxed_at
    }

    sandboxed_fn! {
        /// Read where the symbolic link point.
        join_root => fn read_link_root, read_link_root_at() -> IoResult<PathBuf> => read_link_root_unsandboxed_at
    }

    sandboxed_fn! {
        /// The kind of file (file, directory, symbolic link).
        join_root => fn file_type_root, file_type_root_at() -> IoResult<FileType> => file_type_root_unsandboxed_at
    }

    sandboxed_fn! {
        /// When the file was modified for the last time.
        join_root => fn modified_root, modified_root_at() -> IoResult<SystemTime> => modified_root_unsandboxed_at
    }

    /// Read the content of the directory, relative to the root.
    #[must_use]
    fn read_dir_root<P: AsRef<Path>>(&mut self, path: P) -> IoResult<Vec<IoResult<PathBuf>>> {
        let sandbox = IoSandbox::current();
        let path = sandbox.resolve_and_check(self, &sandbox.join_root(path.as_ref()))?;
        let content = self.read_dir_root_unsandboxed_at(&path)?;
        Ok(content.into_iter().map(|p| p.map(|p| sandbox.path_root_from_root_unsandboxed(self, &p))).collect())
    }
    /// Read the content of the directory, relative to the root.
    /// The path is not resolved.
    #[must_use]
    fn read_dir_root_at<P: AsRef<Path>>(&mut self, path: P) -> IoResult<Vec<IoResult<PathBuf>>> {
        let sandbox = IoSandbox::current();
        let path = sandbox.canonicalize_and_check(self, &sandbox.join_root(path.as_ref()))?;
        let content = self.read_dir_root_unsandboxed_at(&path)?;
        Ok(content.into_iter().map(|p| p.map(|p| sandbox.path_root_from_root_unsandboxed(self, &p))).collect())
    }

    /// The existing files with the same name as the path, whatever their extension, relative to the root.
    /// If the path has an extension: the path itself.
    #[must_use]
    fn resolve_paths_root<P: AsRef<Path>>(&mut self, path: P) -> IoResult<Vec<PathBuf>> {
        let sandbox = IoSandbox::current();
        let path = sandbox.canonicalize_and_check(self, &sandbox.join_root(path.as_ref()))?;
        let paths = self.resolve_paths_root_unsandboxed(&path)?;
        Ok(paths.into_iter().map(|p| sandbox.path_root_from_root_unsandboxed(self, &p)).collect())
    }

    /// Add the missing extension: the only existing file with the same name, or the path itself if there is none.
    /// Fail if multiple files have the same name. The path is canonicalized.
    #[must_use]
    fn resolve_path_root<P: AsRef<Path>>(&mut self, path: P) -> IoResult<PathBuf> {
        let sandbox = IoSandbox::current();
        let path = sandbox.resolve_and_check(self, &sandbox.join_root(path.as_ref()))?;
        Ok(sandbox.path_root_from_root_unsandboxed(self, &path))
    }

    /// Canonicalize the path lexically: it works even if the file doesn't exist.
    #[must_use]
    fn canonicalize_root<P: AsRef<Path>>(&mut self, path: P) -> IoResult<PathBuf> {
        let sandbox = IoSandbox::current();
        let path = sandbox.canonicalize_and_check(self, &sandbox.join_root(path.as_ref()))?;
        Ok(sandbox.path_root_from_root_unsandboxed(self, &path))
    }
}
impl<T> FileSystemReadRoot for T where T: FileSystemReadRootUnsandboxed + ?Sized {}

/// Write a file system in the [current sandbox](IoSandbox::current), with paths **relative to its home**
/// (see [`FileSystemRead`]).
///
/// See also [`FileSystemWriteRoot`] (relative to the root of the sandbox)
/// and [`FileSystemWriteRootUnsandboxed`] (relative to the root of the file system, nothing is checked).
pub trait FileSystemWrite: FileSystemRead + FileSystemWriteRootUnsandboxed {
    /// Write the file, and create its missing parent directories. Return the resolved path.
    #[must_use]
    fn write_bytes<P: AsRef<Path>>(&mut self, path: P, value: &[u8]) -> IoResult<PathBuf> {
        let sandbox = IoSandbox::current();
        let path = sandbox.resolve_and_check(self, &sandbox.join(path.as_ref()))?;
        self.write_bytes_root_unsandboxed_at(&path, value)?;
        Ok(sandbox.path_from_root_unsandboxed(self, &path))
    }
    /// Write the file, and create its missing parent directories.
    /// The path is not resolved.
    #[must_use]
    fn write_bytes_at<P: AsRef<Path>>(&mut self, path: P, value: &[u8]) -> IoResult {
        let sandbox = IoSandbox::current();
        let path = sandbox.canonicalize_and_check(self, &sandbox.join(path.as_ref()))?;
        self.write_bytes_root_unsandboxed_at(&path, value)
    }

    /// Create the directory and its missing parents. A file in the way is removed.
    #[must_use]
    fn create_dir<P: AsRef<Path>>(&mut self, path: P) -> IoResult {
        let sandbox = IoSandbox::current();
        let path = sandbox.canonicalize_and_check(self, &sandbox.join(path.as_ref()))?;
        self.create_dir_root_unsandboxed(&path)
    }

    /// Remove the file, or the directory and its content. Ok if it doesn't exist. Return the resolved path.
    #[must_use]
    fn remove<P: AsRef<Path>>(&mut self, path: P) -> IoResult<PathBuf> {
        let sandbox = IoSandbox::current();
        let path = sandbox.resolve_and_check(self, &sandbox.join(path.as_ref()))?;
        self.remove_root_unsandboxed_at(&path)?;
        Ok(sandbox.path_from_root_unsandboxed(self, &path))
    }
    /// Remove the file, or the directory and its content. Ok if it doesn't exist.
    /// The path is not resolved.
    #[must_use]
    fn remove_at<P: AsRef<Path>>(&mut self, path: P) -> IoResult {
        let sandbox = IoSandbox::current();
        let path = sandbox.canonicalize_and_check(self, &sandbox.join(path.as_ref()))?;
        self.remove_root_unsandboxed_at(&path)
    }

    /// Move the file or directory, replacing the destination. Can't move to another mount point.
    /// Return the resolved destination.
    #[must_use]
    fn rename<P: AsRef<Path>, Q: AsRef<Path>>(&mut self, from: P, to: Q) -> IoResult<PathBuf> {
        let sandbox = IoSandbox::current();
        let from = sandbox.resolve_and_check(self, &sandbox.join(from.as_ref()))?;
        let to = sandbox.resolve_and_check(self, &sandbox.join(to.as_ref()))?;
        self.rename_root_unsandboxed_at(&from, &to)?;
        Ok(sandbox.path_from_root_unsandboxed(self, &to))
    }
    /// Move the file or directory, replacing the destination. Can't move to another mount point.
    /// The paths are not resolved.
    #[must_use]
    fn rename_at<P: AsRef<Path>, Q: AsRef<Path>>(&mut self, from: P, to: Q) -> IoResult {
        let sandbox = IoSandbox::current();
        let from = sandbox.canonicalize_and_check(self, &sandbox.join(from.as_ref()))?;
        let to = sandbox.canonicalize_and_check(self, &sandbox.join(to.as_ref()))?;
        self.rename_root_unsandboxed_at(&from, &to)
    }

    sandboxed_fn! {
        /// Change when the file was modified for the last time.
        join => fn set_modified, set_modified_at(time: SystemTime) -> IoResult => set_modified_root_unsandboxed_at
    }
}
impl<T> FileSystemWrite for T where T: FileSystemWriteRootUnsandboxed + ?Sized {}

/// Write a file system in the [current sandbox](IoSandbox::current), with paths **relative to its root**
/// (see [`FileSystemReadRoot`]).
///
/// See also [`FileSystemWrite`] (relative to the home of the sandbox).
pub trait FileSystemWriteRoot: FileSystemReadRoot + FileSystemWriteRootUnsandboxed {
    /// Write the file, and create its missing parent directories. Return the resolved path.
    #[must_use]
    fn write_bytes_root<P: AsRef<Path>>(&mut self, path: P, value: &[u8]) -> IoResult<PathBuf> {
        let sandbox = IoSandbox::current();
        let path = sandbox.resolve_and_check(self, &sandbox.join_root(path.as_ref()))?;
        self.write_bytes_root_unsandboxed_at(&path, value)?;
        Ok(sandbox.path_root_from_root_unsandboxed(self, &path))
    }
    /// Write the file, and create its missing parent directories.
    /// The path is not resolved.
    #[must_use]
    fn write_bytes_root_at<P: AsRef<Path>>(&mut self, path: P, value: &[u8]) -> IoResult {
        let sandbox = IoSandbox::current();
        let path = sandbox.canonicalize_and_check(self, &sandbox.join_root(path.as_ref()))?;
        self.write_bytes_root_unsandboxed_at(&path, value)
    }

    /// Create the directory and its missing parents. A file in the way is removed.
    #[must_use]
    fn create_dir_root<P: AsRef<Path>>(&mut self, path: P) -> IoResult {
        let sandbox = IoSandbox::current();
        let path = sandbox.canonicalize_and_check(self, &sandbox.join_root(path.as_ref()))?;
        self.create_dir_root_unsandboxed(&path)
    }

    /// Remove the file, or the directory and its content. Ok if it doesn't exist. Return the resolved path.
    #[must_use]
    fn remove_root<P: AsRef<Path>>(&mut self, path: P) -> IoResult<PathBuf> {
        let sandbox = IoSandbox::current();
        let path = sandbox.resolve_and_check(self, &sandbox.join_root(path.as_ref()))?;
        self.remove_root_unsandboxed_at(&path)?;
        Ok(sandbox.path_root_from_root_unsandboxed(self, &path))
    }
    /// Remove the file, or the directory and its content. Ok if it doesn't exist.
    /// The path is not resolved.
    #[must_use]
    fn remove_root_at<P: AsRef<Path>>(&mut self, path: P) -> IoResult {
        let sandbox = IoSandbox::current();
        let path = sandbox.canonicalize_and_check(self, &sandbox.join_root(path.as_ref()))?;
        self.remove_root_unsandboxed_at(&path)
    }

    /// Move the file or directory, replacing the destination. Can't move to another mount point.
    /// Return the resolved destination.
    #[must_use]
    fn rename_root<P: AsRef<Path>, Q: AsRef<Path>>(&mut self, from: P, to: Q) -> IoResult<PathBuf> {
        let sandbox = IoSandbox::current();
        let from = sandbox.resolve_and_check(self, &sandbox.join_root(from.as_ref()))?;
        let to = sandbox.resolve_and_check(self, &sandbox.join_root(to.as_ref()))?;
        self.rename_root_unsandboxed_at(&from, &to)?;
        Ok(sandbox.path_root_from_root_unsandboxed(self, &to))
    }
    /// Move the file or directory, replacing the destination. Can't move to another mount point.
    /// The paths are not resolved.
    #[must_use]
    fn rename_root_at<P: AsRef<Path>, Q: AsRef<Path>>(&mut self, from: P, to: Q) -> IoResult {
        let sandbox = IoSandbox::current();
        let from = sandbox.canonicalize_and_check(self, &sandbox.join_root(from.as_ref()))?;
        let to = sandbox.canonicalize_and_check(self, &sandbox.join_root(to.as_ref()))?;
        self.rename_root_unsandboxed_at(&from, &to)
    }

    sandboxed_fn! {
        /// Change when the file was modified for the last time.
        join_root => fn set_modified_root, set_modified_root_at(time: SystemTime) -> IoResult => set_modified_root_unsandboxed_at
    }
}
impl<T> FileSystemWriteRoot for T where T: FileSystemWriteRootUnsandboxed + ?Sized {}

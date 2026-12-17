use super::*;
use std::{any::Any, ffi::OsStr, sync::Arc};

/// Read a file system. Dyn compatible: `&self` (a file system with a state use interior mutability) and `&Path`.
///
/// Only the `_at` operations: the path is used as it is (not resolved).
/// A relative path is relative to the default directory of the file system (for [`FsGlobal`]: the current directory of the process).
/// Implement it for a new file system, and use [`FileSystemRead`] to read it.
pub trait FileSystemDynRead {
    /// Open the file to read it.
    #[doc(hidden)]
    fn dyn_read_file_at(&self, path: &Path) -> IoResult<IoReadFile>;

    /// Read the whole file. By default: read the opened file (see [`Self::dyn_read_file_at`]).
    ///
    /// Override it if the content is already in memory (ex: an embedded file can be [`Cow::Borrowed`]).
    #[doc(hidden)]
    fn dyn_read_bytes_at(&self, path: &Path) -> IoResult<Cow<'static, [u8]>> {
        let mut bytes = Vec::new();
        self.dyn_read_file_at(path)?.read_to_end(&mut bytes)?;
        Ok(Cow::Owned(bytes))
    }

    /// The paths of the content of the directory.
    #[doc(hidden)]
    fn dyn_read_dir_at(&self, path: &Path) -> IoResult<IoReadDir>;

    /// Open the file, or list the content of the directory. A symbolic link is followed (see [`Self::dyn_canonicalize`]).
    ///
    /// By default: [`Self::dyn_read_dir_at`] if it is a directory (see [`Self::dyn_file_type_at`]), [`Self::dyn_read_file_at`] otherwise.
    #[doc(hidden)]
    fn dyn_read_at(&self, path: &Path) -> IoResult<FileOrDir<IoReadFile, IoReadDir>> {
        let file_type = match self.dyn_file_type_at(path)? {
            Some(FileKind::Symlink) => self.dyn_file_type_at(&self.dyn_canonicalize(path)?)?,
            file_type => file_type,
        };
        match file_type {
            Some(FileKind::Dir) => Ok(FileOrDir::Dir(self.dyn_read_dir_at(path)?)),
            _ => Ok(FileOrDir::File(self.dyn_read_file_at(path)?)),
        }
    }

    #[doc(hidden)]
    fn dyn_read_link_at(&self, path: &Path) -> IoResult<PathBuf>;
    /// What the file system knows about the file. Doesn't follow the symbolic links for its type.
    #[doc(hidden)]
    fn dyn_metadata_at(&self, path: &Path) -> IoResult<IoMetadata>;
    /// By default: the type of the metadata (see [`Self::dyn_metadata_at`]).
    #[doc(hidden)]
    fn dyn_file_type_at(&self, path: &Path) -> IoResult<FileType> {
        Ok(self.dyn_metadata_at(path)?.file_type())
    }
    #[doc(hidden)]
    fn dyn_try_exist_at(&self, path: &Path) -> IoResult<bool> {
        self.dyn_file_type_at(path)?;
        Ok(true)
    }
    #[doc(hidden)]
    fn dyn_default_dir(&self) -> &Path {
        Path::new("")
    }
    /// The directory of the temporary files of the platform (see [`std::env::temp_dir`]), if it is in this file system.
    /// By default: `None`.
    #[doc(hidden)]
    fn dyn_temp_dir(&self) -> Option<PathBuf> {
        None
    }
    /// Canonicalize the path, and follow its symbolic links (as far as it exist).
    #[doc(hidden)]
    fn dyn_canonicalize(&self, path: &Path) -> IoResult<PathBuf> {
        Ok(NormalizeLexically::normalize_lexically(path)?)
    }

}

/// Write a file system. Dyn compatible (see [`FileSystemDynRead`]).
///
/// Implement it for a new file system, and use [`FileSystemWrite`] to write it.
pub trait FileSystemDynWrite: FileSystemDynRead {
    /// Create the file to write it. If the file already exist, replace it. The parent directory must exist.
    #[doc(hidden)]
    fn dyn_create_file_at(&self, path: &Path) -> IoResult<IoWriteFile>;
    /// Open the file to write at its end. Created if it doesn't exist. The parent directory must exist.
    #[doc(hidden)]
    fn dyn_append_file_at(&self, path: &Path) -> IoResult<IoWriteFile>;

    /// Write the whole file, and create its missing parent directories.
    ///
    /// The bytes are a [`Cow`]: a file system that keeps them (ex: [`FsMemory`]) doesn't copy borrowed ones (ex: `include_bytes!`).
    /// By default: create its parents (see [`Self::dyn_create_dir`]), and write the created file (see [`Self::dyn_create_file_at`]).
    #[doc(hidden)]
    fn dyn_write_bytes_at(&self, path: &Path, value: Cow<'static, [u8]>) -> IoResult {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
            // Only if missing: `dyn_create_dir` remove a file in the way
            && !self.dyn_try_exist_at(parent).unwrap_or(false)
        {
            self.dyn_create_dir(parent)?;
        }
        let mut file = self.dyn_create_file_at(path)?;
        file.write_all(&value)?;
        file.flush()
    }

    /// Create the directory and its missing parents. A file in the way is removed.
    #[doc(hidden)]
    fn dyn_create_dir(&self, path: &Path) -> IoResult;
    /// Remove the file, or the directory and its content. Ok if it doesn't exist.
    #[doc(hidden)]
    fn dyn_remove_at(&self, path: &Path) -> IoResult;
    /// Move the file or directory, replacing the destination.
    #[doc(hidden)]
    fn dyn_move_to_at(&self, from: &Path, to: &Path) -> IoResult;
    /// Copy the file, or the directory and its content, replacing the destination, and create the missing parent directories of `dest`.
    ///
    /// They can be inside of each other: if `dest` is inside of `src`, `src` is copied once (as it was before the copy).
    /// If `src` is inside of `dest`, `dest` is replaced by it. The same path: nothing to do.
    ///
    /// By default: the files are read and written, the directories are copied entry by entry.
    #[doc(hidden)]
    fn dyn_copy_at(&self, src: &Path, dest: &Path) -> IoResult {
        copy_with(self, src, dest, &|src, dest| self.dyn_write_bytes_at(dest, self.dyn_read_bytes_at(src)?))
    }
    /// Fail with [`IoErrorKind::Unsupported`] if the file system can't.
    #[doc(hidden)]
    fn dyn_set_creation_time_at(&self, path: &Path, time: SystemTime) -> IoResult;
    /// Fail with [`IoErrorKind::Unsupported`] if the file system can't.
    #[doc(hidden)]
    fn dyn_set_modification_time_at(&self, path: &Path, time: SystemTime) -> IoResult;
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
    #[must_use]
    fn try_exist<P: AsRef<Path>>(&self, path: P) -> IoResult<bool> {
        self.dyn_try_exist_at(&self.resolve_path(path)?)
    }
    /// Check if the file exist.
    /// The path is not resolved.
    #[must_use]
    fn try_exist_at<P: AsRef<Path>>(&self, path: P) -> IoResult<bool> {
        self.dyn_try_exist_at(path.as_ref())
    }

    /// Read the file.
    #[must_use]
    fn read_bytes<P: AsRef<Path>>(&self, path: P) -> IoResult<Cow<'static, [u8]>> {
        self.dyn_read_bytes_at(&self.resolve_path(path)?)
    }
    /// Read the file.
    /// The path is not resolved.
    #[must_use]
    fn read_bytes_at<P: AsRef<Path>>(&self, path: P) -> IoResult<Cow<'static, [u8]>> {
        self.dyn_read_bytes_at(path.as_ref())
    }

    /// Open the file to read it (ex: only a part of it, with [`Seek`](std::io::Seek)).
    #[must_use]
    fn read_file<P: AsRef<Path>>(&self, path: P) -> IoResult<IoReadFile> {
        self.dyn_read_file_at(&self.resolve_path(path)?)
    }
    /// Open the file to read it (ex: only a part of it, with [`Seek`](std::io::Seek)).
    /// The path is not resolved.
    #[must_use]
    fn read_file_at<P: AsRef<Path>>(&self, path: P) -> IoResult<IoReadFile> {
        self.dyn_read_file_at(path.as_ref())
    }

    /// The paths of the content of the directory.
    #[must_use]
    fn read_dir<P: AsRef<Path>>(&self, path: P) -> IoResult<IoReadDir> {
        self.dyn_read_dir_at(&self.resolve_path(path)?)
    }
    /// The paths of the content of the directory.
    /// The path is not resolved.
    #[must_use]
    fn read_dir_at<P: AsRef<Path>>(&self, path: P) -> IoResult<IoReadDir> {
        self.dyn_read_dir_at(path.as_ref())
    }

    /// Where the symbolic link point.
    #[must_use]
    fn read_link<P: AsRef<Path>>(&self, path: P) -> IoResult<PathBuf> {
        self.dyn_read_link_at(&self.resolve_path(path)?)
    }
    /// Where the symbolic link point.
    /// The path is not resolved.
    #[must_use]
    fn read_link_at<P: AsRef<Path>>(&self, path: P) -> IoResult<PathBuf> {
        self.dyn_read_link_at(path.as_ref())
    }

    /// The kind of file (file, directory, symbolic link).
    #[must_use]
    fn file_type<P: AsRef<Path>>(&self, path: P) -> IoResult<FileType> {
        self.dyn_file_type_at(&self.resolve_path(path)?)
    }
    /// The kind of file (file, directory, symbolic link).
    /// The path is not resolved.
    #[must_use]
    fn file_type_at<P: AsRef<Path>>(&self, path: P) -> IoResult<FileType> {
        self.dyn_file_type_at(path.as_ref())
    }

    /// What the file system knows about the file (see [`IoMetadata`]).
    #[must_use]
    fn metadata<P: AsRef<Path>>(&self, path: P) -> IoResult<IoMetadata> {
        self.dyn_metadata_at(&self.resolve_path(path)?)
    }
    /// What the file system knows about the file (see [`IoMetadata`]).
    /// The path is not resolved.
    #[must_use]
    fn metadata_at<P: AsRef<Path>>(&self, path: P) -> IoResult<IoMetadata> {
        self.dyn_metadata_at(path.as_ref())
    }

    /// When the file was modified for the last time. Fail with [`IoErrorKind::Unsupported`] if the file system doesn't know.
    #[must_use]
    fn modified<P: AsRef<Path>>(&self, path: P) -> IoResult<SystemTime> {
        self.metadata(path)?.modified().ok_or_else(|| IoError::new(IoErrorKind::Unsupported, "The modification time is unknown"))
    }
    /// When the file was modified for the last time. Fail with [`IoErrorKind::Unsupported`] if the file system doesn't know.
    /// The path is not resolved.
    #[must_use]
    fn modified_at<P: AsRef<Path>>(&self, path: P) -> IoResult<SystemTime> {
        self.metadata_at(path)?.modified().ok_or_else(|| IoError::new(IoErrorKind::Unsupported, "The modification time is unknown"))
    }

    /// The existing files with the same name as the path, whatever their extension:
    /// the content of the parent directory (see [`FileSystemDynRead::dyn_read_dir_at`]) with the same file stem.
    /// If the path has an extension, or if there is none: the path itself.
    ///
    /// The paths are not normalized: they are seen from the path (`../notes` can be `../notes.txt`),
    /// so they stay relative to the same place (ex: the current directory of a [`FsCwd`]).
    #[must_use]
    fn resolve_paths<P: AsRef<Path>>(&self, path: P) -> IoResult<Vec<PathBuf>> {
        let path = path.as_ref();
        if path.extension().is_some() {
            return Ok(vec![path.to_path_buf()]);
        }
        let Some(stem) = path.file_stem() else {
            return Ok(vec![path.to_path_buf()]);
        };
        let parent = match path.parent() {
            // A file name: in the default directory of the file system
            Some(parent) if parent.as_os_str().is_empty() => Path::new("."),
            Some(parent) => parent,
            None => return Ok(vec![path.to_path_buf()]),
        };
        let Ok(content) = self.dyn_read_dir_at(parent) else {
            return Ok(vec![path.to_path_buf()]);
        };
        let resolved: Vec<PathBuf> = content
            .filter_map(Result::ok)
            .filter(|candidate| candidate.file_stem() == Some(stem))
            // Seen from the path, whatever the form of the paths of the directory
            .filter_map(|candidate| Some(path.with_file_name(candidate.file_name()?)))
            .collect();
        match resolved.is_empty() {
            true => Ok(vec![path.to_path_buf()]),
            false => Ok(resolved),
        }
    }
    /// Add the missing extension: the only existing file with the same name, or the path itself if there is none.
    /// Fail if multiple files have the same name (with different extension). Not normalized (see [`Self::resolve_paths`]).
    #[must_use]
    fn resolve_path<P: AsRef<Path>>(&self, path: P) -> IoResult<PathBuf> {
        let path = path.as_ref();
        let mut paths = self.resolve_paths(path)?;
        match paths.pop() {
            Some(_) if !paths.is_empty() => Err(IoError::new_with_path(IoErrorKind::InvalidInput, "Can't be resolved to multiple path", path)),
            Some(resolved) => Ok(resolved),
            None => Ok(path.to_path_buf()),
        }
    }
    /// Returns the canonical, absolute form of the path with all intermediate
    /// components normalized and symbolic links resolved.
    #[must_use]
    fn canonicalize<P: AsRef<Path>>(&self, path: P) -> IoResult<PathBuf> {
        self.dyn_canonicalize(&self.resolve_path(path)?)
    }

    /// Returns the canonical, absolute form of the path with all intermediate
    /// components normalized and symbolic links resolved.
    /// The path is not resolved.
    #[must_use]
    fn canonicalize_at<P: AsRef<Path>>(&self, path: P) -> IoResult<PathBuf> {
        self.dyn_canonicalize(path.as_ref())
    }


}
impl<T> FileSystemRead for T where T: FileSystemDynRead + ?Sized {}

/// Write a file system (see [`FileSystemDynWrite`]).
///
/// The `_at` functions use the path as it is. The other ones resolve it first (see [`FileSystemRead::resolve_path`]).
///
/// The path written (the destination of a move or a copy) is checked first with the `fs_crossplatform` features
/// (see [`CrossplatformPath::check_crossplatform`]): fail with [`IoErrorKind::InvalidFilename`] if it is not valid on every platform.
pub trait FileSystemWrite: FileSystemDynWrite + FileSystemRead {
    /// Write the file, and create its missing parent directories. Return the resolved path.
    ///
    /// Borrowed bytes (ex: `include_bytes!`) are not copied by a file system that keeps them (ex: [`FsMemory`]).
    fn write_bytes<P: AsRef<Path>, B: Into<Cow<'static, [u8]>>>(&self, path: P, value: B) -> IoResult<PathBuf> {
        path.as_ref().check_crossplatform()?;
        let path = self.resolve_path(path)?;
        path.check_crossplatform()?;
        self.dyn_write_bytes_at(&path, value.into())?;
        Ok(path)
    }
    /// Write the file, and create its missing parent directories.
    /// The path is not resolved.
    ///
    /// Borrowed bytes (ex: `include_bytes!`) are not copied by a file system that keeps them (ex: [`FsMemory`]).
    fn write_bytes_at<P: AsRef<Path>, B: Into<Cow<'static, [u8]>>>(&self, path: P, value: B) -> IoResult {
        path.as_ref().check_crossplatform()?;
        self.dyn_write_bytes_at(path.as_ref(), value.into())
    }

    /// Create the file to write it. If the file already exist, replace it. The parent directory must exist.
    fn create_file<P: AsRef<Path>>(&self, path: P) -> IoResult<IoWriteFile> {
        path.as_ref().check_crossplatform()?;
        let path = self.resolve_path(path)?;
        path.check_crossplatform()?;
        self.dyn_create_file_at(&path)
    }
    /// Create the file to write it. If the file already exist, replace it. The parent directory must exist.
    /// The path is not resolved.
    fn create_file_at<P: AsRef<Path>>(&self, path: P) -> IoResult<IoWriteFile> {
        path.as_ref().check_crossplatform()?;
        self.dyn_create_file_at(path.as_ref())
    }

    /// Open the file to write at its end. Created if it doesn't exist. The parent directory must exist.
    fn append_file<P: AsRef<Path>>(&self, path: P) -> IoResult<IoWriteFile> {
        path.as_ref().check_crossplatform()?;
        let path = self.resolve_path(path)?;
        path.check_crossplatform()?;
        self.dyn_append_file_at(&path)
    }
    /// Open the file to write at its end. Created if it doesn't exist. The parent directory must exist.
    /// The path is not resolved.
    fn append_file_at<P: AsRef<Path>>(&self, path: P) -> IoResult<IoWriteFile> {
        path.as_ref().check_crossplatform()?;
        self.dyn_append_file_at(path.as_ref())
    }

    /// Create the directory and its missing parents. A file in the way is removed.
    fn create_dir<P: AsRef<Path>>(&self, path: P) -> IoResult {
        path.as_ref().check_crossplatform()?;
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
    fn move_to<P: AsRef<Path>, Q: AsRef<Path>>(&self, from: P, to: Q) -> IoResult<PathBuf> {
        let from = self.resolve_path(from)?;
        to.as_ref().check_crossplatform()?;
        let to = self.resolve_path(to)?;
        to.check_crossplatform()?;
        self.dyn_move_to_at(&from, &to)?;
        Ok(to)
    }
    /// Move the file or directory, replacing the destination.
    /// The paths are not resolved.
    fn move_to_at<P: AsRef<Path>, Q: AsRef<Path>>(&self, from: P, to: Q) -> IoResult {
        to.as_ref().check_crossplatform()?;
        self.dyn_move_to_at(from.as_ref(), to.as_ref())
    }

    /// Copy the file, or the directory and its content (see [`FileSystemDynWrite::dyn_copy_at`]). Return the resolved destination.
    fn copy<P: AsRef<Path>, Q: AsRef<Path>>(&self, src: P, dest: Q) -> IoResult<PathBuf> {
        let src = self.resolve_path(src)?;
        dest.as_ref().check_crossplatform()?;
        let dest = self.resolve_path(dest)?;
        dest.check_crossplatform()?;
        self.dyn_copy_at(&src, &dest)?;
        Ok(dest)
    }
    /// Copy the file, or the directory and its content (see [`FileSystemDynWrite::dyn_copy_at`]).
    /// The paths are not resolved.
    fn copy_at<P: AsRef<Path>, Q: AsRef<Path>>(&self, src: P, dest: Q) -> IoResult {
        dest.as_ref().check_crossplatform()?;
        self.dyn_copy_at(src.as_ref(), dest.as_ref())
    }

    /// Change the name of the file or directory, in the same directory, replacing the destination. Keep its extension:
    /// `rename("dir/notes", "todo")` move `dir/notes.txt` to `dir/todo.txt`. Return the new path.
    ///
    /// `name` is only a file name: fail with [`IoErrorKind::InvalidInput`] if it is a path (ex: `a/b`, `..`).
    fn rename<P: AsRef<Path>, N: AsRef<OsStr>>(&self, path: P, name: N) -> IoResult<PathBuf> {
        let path = self.resolve_path(path)?;
        let mut name = file_name(name.as_ref())?.to_os_string();
        if let Some(extension) = path.extension() {
            name.push(".");
            name.push(extension);
        }
        let to = path.with_file_name(name);
        to.check_crossplatform()?;
        self.dyn_move_to_at(&path, &to)?;
        Ok(to)
    }
    /// Change the name of the file or directory, in the same directory, replacing the destination. The extension is part of the name:
    /// `rename_at("dir/notes.txt", "todo.md")` move it to `dir/todo.md`. Return the new path.
    /// The path is not resolved.
    ///
    /// `name` is only a file name: fail with [`IoErrorKind::InvalidInput`] if it is a path (ex: `a/b`, `..`).
    fn rename_at<P: AsRef<Path>, N: AsRef<OsStr>>(&self, path: P, name: N) -> IoResult<PathBuf> {
        let path = path.as_ref();
        let to = path.with_file_name(file_name(name.as_ref())?);
        to.check_crossplatform()?;
        self.dyn_move_to_at(path, &to)?;
        Ok(to)
    }

    /// Change when the file was created. Fail with [`IoErrorKind::Unsupported`] if the file system can't.
    fn set_creation_time<P: AsRef<Path>>(&self, path: P, time: SystemTime) -> IoResult {
        self.dyn_set_creation_time_at(&self.resolve_path(path)?, time)
    }
    /// Change when the file was created. Fail with [`IoErrorKind::Unsupported`] if the file system can't.
    /// The path is not resolved.
    fn set_creation_time_at<P: AsRef<Path>>(&self, path: P, time: SystemTime) -> IoResult {
        self.dyn_set_creation_time_at(path.as_ref(), time)
    }

    /// Change when the file was modified for the last time.
    fn set_modification_time<P: AsRef<Path>>(&self, path: P, time: SystemTime) -> IoResult {
        self.dyn_set_modification_time_at(&self.resolve_path(path)?, time)
    }
    /// Change when the file was modified for the last time.
    /// The path is not resolved.
    fn set_modification_time_at<P: AsRef<Path>>(&self, path: P, time: SystemTime) -> IoResult {
        self.dyn_set_modification_time_at(path.as_ref(), time)
    }
}
impl<T> FileSystemWrite for T where T: FileSystemDynWrite + ?Sized {}

/// Copy `src` to `dest` (see [`FileSystemDynWrite::dyn_copy_at`]): `copy_file` copy one file, and create its missing parent directories.
pub(crate) fn copy_with<F>(fs: &F, src: &Path, dest: &Path, copy_file: &dyn Fn(&Path, &Path) -> IoResult) -> IoResult
where
    F: FileSystemDynWrite + ?Sized,
{
    // Compared lexically
    let normalized = |path: &Path| NormalizeLexically::normalize_lexically(path).unwrap_or_else(|_| path.to_path_buf());
    let (normalized_src, normalized_dest) = (normalized(src), normalized(dest));
    if normalized_src == normalized_dest {
        return Ok(());
    }
    if normalized_src.starts_with(&normalized_dest) {
        // Removing `dest` would remove `src`: it is moved out first (it would be removed anyway)
        let moved = free_sibling(fs, dest)?;
        fs.dyn_move_to_at(src, &moved)?;
        fs.dyn_remove_at(dest)?;
        return fs.dyn_move_to_at(&moved, dest);
    }

    fs.dyn_remove_at(dest)?;
    if fs.dyn_file_type_at(src)? != Some(FileKind::Dir) {
        return copy_file(src, dest);
    }
    // All the source is listed before anything is written: if `dest` is inside of it, it is not copied inside of itself
    let mut entries = Vec::new();
    list_tree(fs, src, Path::new(""), &mut entries)?;
    fs.dyn_create_dir(dest)?;
    for (relative, is_dir) in entries {
        match is_dir {
            true => fs.dyn_create_dir(&dest.join(&relative))?,
            false => copy_file(&src.join(&relative), &dest.join(&relative))?,
        }
    }
    Ok(())
}

/// The content of the directory `root/relative`, recursively: `(path relative to root, is a directory)`, the parents first.
fn list_tree<F>(fs: &F, root: &Path, relative: &Path, entries: &mut Vec<(PathBuf, bool)>) -> IoResult
where
    F: FileSystemDynRead + ?Sized,
{
    for entry in fs.dyn_read_dir_at(&root.join(relative))? {
        let Some(name) = entry?.file_name().map(ToOwned::to_owned) else { continue };
        let child = relative.join(name);
        let is_dir = fs.dyn_file_type_at(&root.join(&child))? == Some(FileKind::Dir);
        entries.push((child.clone(), is_dir));
        if is_dir {
            list_tree(fs, root, &child, entries)?;
        }
    }
    Ok(())
}

/// A path next to `path` where nothing exist.
fn free_sibling<F>(fs: &F, path: &Path) -> IoResult<PathBuf>
where
    F: FileSystemDynRead + ?Sized,
{
    let name = path.file_name().ok_or_else(|| IoError::new_with_path(IoErrorKind::InvalidInput, "No file name", path))?;
    (0u32..)
        .map(|i| {
            let mut free = name.to_os_string();
            free.push(format!(".copy{i}"));
            path.with_file_name(free)
        })
        .find(|free| !fs.dyn_try_exist_at(free).unwrap_or(false))
        .ok_or_else(|| IoError::new_with_path(IoErrorKind::AlreadyExists, "No free path", path))
}

/// The name, if it is only a file name (not a path: no separator, not `.` or `..`).
pub(crate) fn file_name(name: &OsStr) -> IoResult<&OsStr> {
    let mut components = Path::new(name).components();
    match (components.next(), components.next()) {
        // Equal: no trailing separator
        (Some(std::path::Component::Normal(file_name)), None) if file_name == name => Ok(file_name),
        _ => Err(IoError::new_with_path(IoErrorKind::InvalidInput, "Not a file name", name)),
    }
}

/// A file system value: shared (like an allocator) and part of the identity of what it stores.
///
/// Implemented for all the file systems that can be read and written (see [`FileSystemDynRead`] and [`FileSystemDynWrite`]).
/// See [`FileSystemDyn`] to use it as a `dyn`, and [`FsSandboxed`] to sandbox it.
pub trait FileSystemDyn: FileSystemDynRead + FileSystemDynWrite + Async + Debug + Any {}
impl<T> FileSystemDyn for T where T: FileSystemDynRead + FileSystemDynWrite + Async + Debug + Any {}

/// A shared file system (see [`FileSystemDyn`]): cheap to clone (see [`Handle`]), it only clone an [`Arc`].
///
/// Compared and hashed by pointer: two file systems are equal if they are the same one (a clone of it),
/// even if they have the same value (ex: two sandboxes at the same root are two file systems).
#[derive(Clone)]
pub struct FileSystem(pub Arc<dyn FileSystemDyn>);

impl FileSystem {
    pub fn new<F: FileSystemDyn>(fs: F) -> Self {
        Self(Arc::new(fs))
    }
}

impl CloneHandle for FileSystem {}

impl From<Arc<dyn FileSystemDyn>> for FileSystem {
    fn from(fs: Arc<dyn FileSystemDyn>) -> Self {
        Self(fs)
    }
}
impl Deref for FileSystem {
    type Target = dyn FileSystemDyn;
    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

impl Debug for FileSystem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Debug::fmt(&*self.0, f)
    }
}

/// The shared file system: every operation is the one of the inner file system.
impl FileSystemDynRead for FileSystem {
    fn dyn_read_file_at(&self, path: &Path) -> IoResult<IoReadFile> {
        self.0.dyn_read_file_at(path)
    }
    fn dyn_read_bytes_at(&self, path: &Path) -> IoResult<Cow<'static, [u8]>> {
        self.0.dyn_read_bytes_at(path)
    }
    fn dyn_read_dir_at(&self, path: &Path) -> IoResult<IoReadDir> {
        self.0.dyn_read_dir_at(path)
    }
    fn dyn_read_at(&self, path: &Path) -> IoResult<FileOrDir<IoReadFile, IoReadDir>> {
        self.0.dyn_read_at(path)
    }
    fn dyn_read_link_at(&self, path: &Path) -> IoResult<PathBuf> {
        self.0.dyn_read_link_at(path)
    }
    fn dyn_metadata_at(&self, path: &Path) -> IoResult<IoMetadata> {
        self.0.dyn_metadata_at(path)
    }
    fn dyn_file_type_at(&self, path: &Path) -> IoResult<FileType> {
        self.0.dyn_file_type_at(path)
    }
    fn dyn_try_exist_at(&self, path: &Path) -> IoResult<bool> {
        self.0.dyn_try_exist_at(path)
    }
    fn dyn_default_dir(&self) -> &Path {
        self.0.dyn_default_dir()
    }
    fn dyn_temp_dir(&self) -> Option<PathBuf> {
        self.0.dyn_temp_dir()
    }
    fn dyn_canonicalize(&self, path: &Path) -> IoResult<PathBuf> {
        self.0.dyn_canonicalize(path)
    }
}
impl FileSystemDynWrite for FileSystem {
    fn dyn_create_file_at(&self, path: &Path) -> IoResult<IoWriteFile> {
        self.0.dyn_create_file_at(path)
    }
    fn dyn_append_file_at(&self, path: &Path) -> IoResult<IoWriteFile> {
        self.0.dyn_append_file_at(path)
    }
    fn dyn_write_bytes_at(&self, path: &Path, value: Cow<'static, [u8]>) -> IoResult {
        self.0.dyn_write_bytes_at(path, value)
    }
    fn dyn_create_dir(&self, path: &Path) -> IoResult {
        self.0.dyn_create_dir(path)
    }
    fn dyn_remove_at(&self, path: &Path) -> IoResult {
        self.0.dyn_remove_at(path)
    }
    fn dyn_move_to_at(&self, from: &Path, to: &Path) -> IoResult {
        self.0.dyn_move_to_at(from, to)
    }
    fn dyn_copy_at(&self, src: &Path, dest: &Path) -> IoResult {
        self.0.dyn_copy_at(src, dest)
    }
    fn dyn_set_creation_time_at(&self, path: &Path, time: SystemTime) -> IoResult {
        self.0.dyn_set_creation_time_at(path, time)
    }
    fn dyn_set_modification_time_at(&self, path: &Path, time: SystemTime) -> IoResult {
        self.0.dyn_set_modification_time_at(path, time)
    }
}

/// The same file system: see [`Arc::ptr_eq`].
impl PartialEq for FileSystem {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl Eq for FileSystem {}
/// Hashed by address, like it is compared.
impl Hash for FileSystem {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (Arc::as_ptr(&self.0) as *const ()).hash(state);
    }
}

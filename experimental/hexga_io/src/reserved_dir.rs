//! The directories the file systems create next to the files: [`TMP_DIR_NAME`] and [`CORRUPTED_DIR_NAME`] (see [`FileSystemReservedDir`]).
use super::*;
use std::ffi::OsStr;

/// `.tmp`: the temporary files. Ex: the ones of an atomic write (see the `fs_atomic_create` feature),
/// or of [`FileSystemReservedDir::create_tmp_file`].
pub const TMP_DIR_NAME: &str = ".tmp";

/// `.corrupted`: the files that couldn't be decoded, moved there instead of being overwritten
/// (see [`FileSystemReservedDir::move_to_corrupted`]).
pub const CORRUPTED_DIR_NAME: &str = ".corrupted";

/// `.hexga`: an empty file (a directory with this name is not a marker) in a `.tmp` or `.corrupted` directory created by hexga, to mark it as managed by hexga.
///
/// Only the marked directories are removed (ex: by [`FileSystemReservedDir::delete_tmp_file`]):
/// a directory with the same name made by someone else is never removed.
pub const RESERVED_DIR_MARKER_NAME: &str = ".hexga";

/// The temporary files ([`TMP_DIR_NAME`]) and the corrupted ones ([`CORRUPTED_DIR_NAME`]).
///
/// Implemented for every file system that can be written.
pub trait FileSystemReservedDir: FileSystemWrite {
    /// Move the file into the `.corrupted` directory next to it, instead of losing it:
    /// `dir/save.ron` is moved to `dir/.corrupted/save.ron/<now>/save.ron` (in UTC, see [`FileSystemFreePath::free_path_now_at`]).
    ///
    /// The corrupted files are kept: each one in its own directory (with an increment if it's the same second). Return the new path.
    fn move_to_corrupted<P: AsRef<Path>>(&self, path: P) -> IoResult<PathBuf> {
        self.move_to_corrupted_at(self.resolve_path(path)?)
    }
    /// Move the file into the `.corrupted` directory next to it (see [`Self::move_to_corrupted`]).
    /// The path is not resolved.
    fn move_to_corrupted_at<P: AsRef<Path>>(&self, path: P) -> IoResult<PathBuf> {
        let path = path.as_ref();
        let name = path.file_name().ok_or_else(|| IoError::new_with_path(IoErrorKind::InvalidInput, "No file name", path))?;
        if !self.dyn_try_exist_at(path)? {
            return Err(IoError::new_with_path(IoErrorKind::NotFound, "No file to move to the corrupted files", path));
        }
        let corrupted_dir = path.with_file_name(CORRUPTED_DIR_NAME);
        create_reserved_dir(self, &corrupted_dir)?;
        let dir = self.free_path_now_at(corrupted_dir.join(name), "")?;
        let corrupted = dir.join(name);
        self.dyn_create_dir(&dir)?;
        if let Err(e) = self.dyn_move_to_at(path, &corrupted) {
            let _ = self.dyn_remove_at(&dir);
            return Err(e);
        }
        Ok(corrupted)
    }

    /// Remove every `.corrupted` directory inside of the directory, and in its subdirectories (see [`Self::move_to_corrupted`]).
    /// Only the ones managed by hexga (see [`RESERVED_DIR_MARKER_NAME`]). Return the removed directories.
    fn delete_corrupted_file<P: AsRef<Path>>(&self, path: P) -> IoResult<Vec<PathBuf>> {
        let mut removed = Vec::new();
        remove_dirs_named(self, path.as_ref(), OsStr::new(CORRUPTED_DIR_NAME), &mut removed)?;
        Ok(removed)
    }

    /// Remove every `.tmp` directory inside of the directory, and in its subdirectories (see [`Self::create_tmp_file`]).
    /// Only the ones managed by hexga (see [`RESERVED_DIR_MARKER_NAME`]). Return the removed directories.
    ///
    /// A file being written atomically (see the `fs_atomic_create` feature) fails to be written if it is removed.
    fn delete_tmp_file<P: AsRef<Path>>(&self, path: P) -> IoResult<Vec<PathBuf>> {
        let mut removed = Vec::new();
        remove_dirs_named(self, path.as_ref(), OsStr::new(TMP_DIR_NAME), &mut removed)?;
        Ok(removed)
    }

    /// Create a temporary file inside of `dir`, with a random name (see [`FileSystemFreePath::free_path_random_at`]).
    /// An empty `extension` gives no extension.
    ///
    /// In the temporary directory of the platform (see [`std::env::temp_dir`]) if it is inside of `dir`, so the platform cleans it.
    /// Otherwise in `dir/.tmp` (marked if it is created, see [`RESERVED_DIR_MARKER_NAME`]): it is not removed automatically
    /// (see [`Self::delete_tmp_file`]).
    ///
    /// Return its path, and the file to write it.
    fn create_tmp_file<P: AsRef<Path>, E: AsRef<OsStr>>(&self, dir: P, extension: E) -> IoResult<(PathBuf, IoWriteFile)> {
        let dir = dir.as_ref();
        let tmp_dir = match self.dyn_temp_dir().filter(|temp| is_inside(self, temp, dir)) {
            Some(temp) => {
                if !self.exist_at(&temp) {
                    self.dyn_create_dir(&temp)?;
                }
                temp
            }
            _ => {
                let tmp_dir = dir.join(TMP_DIR_NAME);
                create_reserved_dir(self, &tmp_dir)?;
                tmp_dir
            }
        };
        let path = self.free_path_random_at(&tmp_dir, extension)?;
        let file = self.dyn_create_file_at(&path)?;
        Ok((path, file))
    }
}
impl<T> FileSystemReservedDir for T where T: FileSystemWrite + ?Sized {}

/// `path` is `dir`, or inside of it (the real paths are compared, see [`FileSystemDynRead::dyn_canonicalize`]).
fn is_inside<F>(fs: &F, path: &Path, dir: &Path) -> bool
where
    F: FileSystemDynRead + ?Sized,
{
    match (fs.dyn_canonicalize(path), fs.dyn_canonicalize(dir)) {
        (Ok(path), Ok(dir)) => path.starts_with(dir),
        _ => false,
    }
}

/// Create the reserved directory (`.tmp` or `.corrupted`) if it is missing, and mark it as managed by hexga (see [`RESERVED_DIR_MARKER_NAME`]).
/// An existing one is used as it is: without marker, it is not hexga's.
fn create_reserved_dir<F>(fs: &F, dir: &Path) -> IoResult
where
    F: FileSystemDynWrite + ?Sized,
{
    if fs.dyn_try_exist_at(dir).unwrap_or(false) {
        return Ok(());
    }
    fs.dyn_create_dir(dir)?;
    fs.dyn_write_bytes_at(&dir.join(RESERVED_DIR_MARKER_NAME), Cow::Borrowed(&[]))
}

/// Remove the directories named `name` inside of `dir` that are managed by hexga (see [`RESERVED_DIR_MARKER_NAME`]),
/// and look for them in the other subdirectories (also in the unmarked ones). The symbolic links are not followed.
fn remove_dirs_named<F>(fs: &F, dir: &Path, name: &OsStr, removed: &mut Vec<PathBuf>) -> IoResult
where
    F: FileSystemDynWrite + ?Sized,
{
    for entry in fs.dyn_read_dir_at(dir)? {
        let Some(file_name) = entry?.file_name().map(ToOwned::to_owned) else { continue };
        // Seen from `dir`, whatever the form of the paths of the directory
        let child = dir.join(&file_name);
        if fs.dyn_file_type_at(&child)? != Some(FileKind::Dir) {
            continue;
        }
        let managed = || matches!(fs.dyn_file_type_at(&child.join(RESERVED_DIR_MARKER_NAME)), Ok(Some(FileKind::File)));
        match file_name == name && managed() {
            true => {
                fs.dyn_remove_at(&child)?;
                removed.push(child);
            }
            false => remove_dirs_named(fs, &child, name, removed)?,
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inside_compares_the_real_paths() {
        let fs = FsMemory::default();
        fs.create_dir("a/b").unwrap();
        assert!(is_inside(&fs, Path::new("a/b"), Path::new("a")));
        assert!(is_inside(&fs, Path::new("a/./b/../b"), Path::new("a")));
        assert!(is_inside(&fs, Path::new("a"), Path::new("a")));
        assert!(!is_inside(&fs, Path::new("a"), Path::new("a/b")));
        assert!(!is_inside(&fs, Path::new("ab"), Path::new("a")));
    }
}

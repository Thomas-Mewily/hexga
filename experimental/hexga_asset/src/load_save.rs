use std::{borrow::Cow, collections::hash_map::Values};

use hexga_encoding::FileErrorKind;

use super::*;

/*
pub trait PersistentValue<T> : Persistent + Into<T>
{
    //fn into_value(&mut self) -> T;
}
*/

trait_marker!(
    /// A value stored in a file: it can be saved, and its path read and changed ([`File`], [`Asset`]).
    pub trait Persistent: Saveable + GetPath + SetPath + HotReload
);

pub trait Saveable {
    /// Attempts to save the value, but may skip the operation if no changes have been made.
    fn save(&mut self) -> FileResult {
        self.save_forced()
    }

    /// Forcefully saves the value, regardless of whether it has been modified.
    fn save_forced(&mut self) -> FileResult;
}

/*
pub trait PersistentValue<T>: Persistent + Guarded<T> {}
impl<S, T> PersistentValue<T> for S where S: Persistent + Guarded<T> {}
*/

pub trait FileSystemSave<T>: FileSystemDyn + Default
where
    T: Save + ?Sized,
{
    /// Encode the value using the provided extension and write it to a file, in a new file system (see [`Default`]).
    fn save<P: AsRef<Path>>(value: &T, path: P) -> FileResult {
        Fs.scope_fn_with(FileSystem::new(Self::default()), |_| value.save_to_fs(path))
    }
}
impl<S, T> FileSystemSave<T> for S
where
    S: FileSystemDyn + Default,
    T: Save + ?Sized,
{
}

/// What the `init` of [`FileSystemLoadSave::from_path_and_fn`] is given to create the value.
pub struct IoInit<'a> {
    /// The current file system (see [`Fs`]).
    pub fs: &'a CurrentWorkingDirectory,
    /// The resolved path. `None` for a value without path.
    pub path: Option<&'a mut PathBuf>,
}

/// Load / create a value with a path, in the current file system (see [`Fs`]).
///
/// The `_in` functions use the given one: it is the current file system during the call (see [`ScopeWith`]),
/// so what is loaded during the load (ex: the assets it contains, when deserialized) use it too.
///
/// The paths are resolved depending on the inherited value of [`GetAutoResolve`].
///
/// Like an allocator, the file system (with its sandbox) is stored inside the value.
/// However unlike an allocator, it's not generic.
pub trait FileSystemLoadSave<T>
where
    T: Load + Save,
{
    type Output: Persistent; //PersistentValue<T>;

    /// Fail if the path is outside of the sandbox, or not inside the file system.
    fn try_from_path_and_value(path: Option<PathBuf>, value: T) -> FileResult<Self::Output>;
    /// See [`Self::try_from_path_and_value`], in this file system.
    fn try_from_path_and_value_in(path: Option<PathBuf>, value: T, fs: CurrentWorkingDirectory) -> FileResult<Self::Output> {
        Fs.scope_fn_with(fs, |_| Self::try_from_path_and_value(path, value))
    }

    /// Resolve the path, then create the value with `init` (it is given the current file system).
    ///
    /// Fail if the path is outside of the sandbox, or if `init` fail.
    #[doc(hidden)]
    fn from_path_and_fn<F>(path: Option<PathBuf>, init: F) -> FileResult<Self::Output>
    where
        F: FnOnce(IoInit<'_>) -> FileResult<T>;
    /// See [`Self::from_path_and_fn`], in this file system.
    #[doc(hidden)]
    fn from_path_and_fn_in<F>(path: Option<PathBuf>, init: F, fs: CurrentWorkingDirectory) -> FileResult<Self::Output>
    where
        F: FnOnce(IoInit<'_>) -> FileResult<T>,
    {
        Fs.scope_fn_with(fs, |_| Self::from_path_and_fn(path, init))
    }

    /// Panic if the path is outside of the sandbox, or not inside the file system.
    fn from_path_and_value(path: Option<PathBuf>, value: T) -> Self::Output {
        Self::try_from_path_and_value(path, value).expect("invalid path")
    }
    /// See [`Self::from_path_and_value`], in this file system.
    fn from_path_and_value_in(path: Option<PathBuf>, value: T, fs: CurrentWorkingDirectory) -> Self::Output {
        Fs.scope_fn_with(fs, |_| Self::from_path_and_value(path, value))
    }

    /// A value without path.
    fn from_value(value: T) -> Self::Output {
        Self::from_path_and_value(None, value)
    }
    /// See [`Self::from_value`], in this file system.
    fn from_value_in(value: T, fs: CurrentWorkingDirectory) -> Self::Output {
        Fs.scope_fn_with(fs, |_| Self::from_value(value))
    }

    /// Read and decode the value using the provided extension.
    fn load<P: AsRef<Path>>(path: P) -> FileResult<Self::Output> {
        Self::from_path_and_fn(Some(path.as_ref().to_path_buf()), |load| match load.path {
            Some(path) => load_value(load.fs, path),
            None => Err(FileError::new(FileErrorKind::Io(IoError::new(IoErrorKind::InvalidData, "Missing path")))),
        })
    }
    /// See [`Self::load`], in this file system.
    fn load_in<P: AsRef<Path>>(path: P, fs: CurrentWorkingDirectory) -> FileResult<Self::Output> {
        Fs.scope_fn_with(fs, |_| Self::load(path))
    }

    /// Read and decode the value using the provided extension.
    /// If the file don't exist, the value is created, saved, and returned.
    /// It's ok if saving fail.
    ///
    /// If the file exists but is malformed/corrupted/badly encoded, return an error and don't override the file.
    fn try_load_or_create<P: AsRef<Path>, F>(path: P, init: F) -> FileResult<Self::Output>
    where
        F: FnOnce() -> T,
    {
        let path = path.as_ref();
        match Self::load(path) {
            Ok(v) => Ok(v),
            Err(e) => {
                if e.is_encode() {
                    // Badly encoded
                    return Err(e);
                }

                let mut need_save = false;
                let mut fs_value = Self::from_path_and_fn(Some(path.to_path_buf()), |_| {
                    need_save = true;
                    Ok(init())
                })?;
                if need_save {
                    let _ = fs_value.save_forced();
                }
                Ok(fs_value)
            }
        }
    }
    /// See [`Self::try_load_or_create`], in this file system.
    fn try_load_or_create_in<P: AsRef<Path>, F>(path: P, init: F, fs: CurrentWorkingDirectory) -> FileResult<Self::Output>
    where
        F: FnOnce() -> T,
    {
        Fs.scope_fn_with(fs, |_| Self::try_load_or_create(path, init))
    }

    /// Read and decode the value using the provided extension.
    /// If the file don't exist, the value is created, saved, and returned.
    /// It's ok if saving fail.
    ///
    /// **Important:** If the file exists but is malformed/corrupted/badly encoded, it is replaced with the init value.
    /// With the `fs_backup_corrupted` feature (enabled by default), the bad file is moved to the `.corrupted` directory next to it first
    /// (see [`FileSystemReservedDir::move_to_corrupted`]): if it can't be moved, the new value is not saved.
    /// Without it, the file is **silently overwritten**.
    /// Use [`Self::try_load_or_create`] to get an error instead.
    ///
    /// Panic if the path is outside of the sandbox, or not inside the file system.
    fn load_or_create<P: AsRef<Path>, F>(path: P, init: F) -> Self::Output
    where
        F: FnOnce() -> T,
    {
        let path = path.as_ref();
        match Self::load(path) {
            Ok(v) => v,
            Err(e) => {
                let mut need_save = false;
                let mut fs_value = Self::from_path_and_fn(Some(path.to_path_buf()), |io| {
                    need_save = true;
                    #[cfg(feature = "fs_backup_corrupted")]
                    if e.is_encode()
                        && let Some(path) = io.path
                    {
                        // Not overwritten if it can't be kept
                        need_save = io.fs.move_to_corrupted_at(&*path).is_ok();
                    }
                    #[cfg(not(feature = "fs_backup_corrupted"))]
                    let _ = (io, &e);
                    Ok(init())
                })
                .expect("invalid path");
                if need_save {
                    let _ = fs_value.save_forced();
                }
                fs_value
            }
        }
    }
    /// See [`Self::load_or_create`], in this file system.
    fn load_or_create_in<P: AsRef<Path>, F>(path: P, init: F, fs: CurrentWorkingDirectory) -> Self::Output
    where
        F: FnOnce() -> T,
    {
        Fs.scope_fn_with(fs, |_| Self::load_or_create(path, init))
    }

    /// Like [`Self::load_or_create`], with the value created using [`Default`].
    ///
    /// **Important:** If the file exists but is malformed/corrupted/badly encoded, it is replaced with the default value
    /// (moved to the `.corrupted` directory first with the `fs_backup_corrupted` feature, see [`Self::load_or_create`]).
    /// Use [`Self::try_load_or_default`] to get an error instead.
    fn load_or_default<P: AsRef<Path>>(path: P) -> Self::Output
    where
        T: Default,
    {
        Self::load_or_create(path, || ___())
    }
    /// See [`Self::load_or_default`], in this file system.
    fn load_or_default_in<P: AsRef<Path>>(path: P, fs: CurrentWorkingDirectory) -> Self::Output
    where
        T: Default,
    {
        Fs.scope_fn_with(fs, |_| Self::load_or_default(path))
    }

    /// Like [`Self::try_load_or_create`], with the value created using [`Default`].
    ///
    /// If the file exists but is malformed/corrupted/badly encoded, return an error and don't override the file.
    fn try_load_or_default<P: AsRef<Path>>(path: P) -> FileResult<Self::Output>
    where
        T: Default,
    {
        Self::try_load_or_create(path, || ___())
    }
    /// See [`Self::try_load_or_default`], in this file system.
    fn try_load_or_default_in<P: AsRef<Path>>(path: P, fs: CurrentWorkingDirectory) -> FileResult<Self::Output>
    where
        T: Default,
    {
        Fs.scope_fn_with(fs, |_| Self::try_load_or_default(path))
    }
}

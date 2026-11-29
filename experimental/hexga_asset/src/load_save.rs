use std::{borrow::Cow, collections::hash_map::Values};

use hexga_encoding::FileErrorKind;

use super::*;

/*
pub trait PersistentValue<T> : Persistent + Into<T>
{
    //fn into_value(&mut self) -> T;
}
*/

trait_marker!(Persistent: Saveable + GetPath + SetPath + HotReload);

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

pub trait FileSystemSave<T>: FileSystem + Default
where
    T: Save + ?Sized,
{
    /// Encode the value using the provided extension and write it to a file, in a new file system (see [`Default`]).
    fn save<P: AsRef<Path>>(value: &T, path: P) -> FileResult {
        Fs.scope_fs(std::sync::Arc::new(Self::default()), || value.save_to_fs(path))
    }
}
impl<S, T> FileSystemSave<T> for S
where
    S: FileSystem + Default,
    T: Save + ?Sized,
{
}

/// Load / create a value with a path, in a file system (see [`Fs`]).
///
/// Like an allocator, the file system (with its sandbox) is stored inside the value:
/// - the functions without suffix use the current one (see [`Fs`]),
/// - the `_in` functions use the given one.
///
/// What is loaded during the load (ex: the assets it contains) use the same file system.
///
/// The paths are resolved depending on the inherited value of [`GetAutoResolve`].
pub trait FileSystemLoadSave<T>
where
    T: Load + Save,
{
    type Output: Persistent; //PersistentValue<T>;

    /// Fail if the path is outside of the sandbox, or not inside the file system.
    fn try_from_path_and_value_in(path: Option<PathBuf>, value: T, fs: FsCursor) -> FileResult<Self::Output>;

    /// Resolve the path, then create the value with `init`.
    ///
    /// Fail if the path is outside of the sandbox, or if `init` fail.
    #[doc(hidden)]
    fn from_path_and_fn_in<F>(path: Option<PathBuf>, init: F, fs: FsCursor) -> FileResult<Self::Output>
    where
        F: FnOnce(&FsCursor, Option<&mut PathBuf>) -> FileResult<T>;

    /// Fail if the path is outside of the sandbox, or not inside the file system.
    fn try_from_path_and_value(path: Option<PathBuf>, value: T) -> FileResult<Self::Output>
    {
        Self::try_from_path_and_value_in(path, value, Fs.current())
    }

    /// Panic if the path is outside of the sandbox, or not inside the file system.
    fn from_path_and_value_in(path: Option<PathBuf>, value: T, fs: FsCursor) -> Self::Output {
        Self::try_from_path_and_value_in(path, value, fs).expect("invalid path")
    }
    /// Panic if the path is outside of the sandbox, or not inside the file system.
    fn from_path_and_value(path: Option<PathBuf>, value: T) -> Self::Output
    {
        Self::from_path_and_value_in(path, value, Fs.current())
    }

    /// A value without path.
    fn from_value_in(value: T, fs: FsCursor) -> Self::Output {
        Self::from_path_and_value_in(None, value, fs)
    }
    /// A value without path.
    fn from_value(value: T) -> Self::Output
    {
        Self::from_value_in(value, Fs.current())
    }

    /// Read and decode the value using the provided extension.
    fn load_in<P: AsRef<Path>>(path: P, fs: FsCursor) -> FileResult<Self::Output> {
        Self::from_path_and_fn_in(Some(path.as_ref().to_path_buf()), |fs, p| match p {
            Some(path) => load_value(fs, path),
            None => Err(FileError::new(FileErrorKind::Io(IoError::new(IoErrorKind::InvalidData, "Missing path")))),
        }, fs)
    }
    /// Read and decode the value using the provided extension.
    fn load<P: AsRef<Path>>(path: P) -> FileResult<Self::Output>
    {
        Self::load_in(path, Fs.current())
    }

    /// Read and decode the value using the provided extension.
    /// If the file don't exist, the value is created, saved, and returned.
    /// It's ok if saving fail.
    ///
    /// If the file exists but is malformed/corrupted/badly encoded, return an error and don't override the file.
    fn try_load_or_create_in<P: AsRef<Path>, F>(path: P, init: F, fs: FsCursor) -> FileResult<Self::Output>
    where
        F: FnOnce() -> T,
    {
        let path = path.as_ref();
        match Self::load_in(path, fs.clone_handle()) {
            Ok(v) => Ok(v),
            Err(e) => {
                if e.is_encode() {
                    // Badly encoded
                    return Err(e);
                }

                let mut need_save = false;
                let mut fs_value = Self::from_path_and_fn_in(Some(path.to_path_buf()), |_, _| {
                    need_save = true;
                    Ok(init())
                }, fs)?;
                if need_save {
                    let _ = fs_value.save_forced();
                }
                Ok(fs_value)
            }
        }
    }
    /// See [`Self::try_load_or_create_in`].
    fn try_load_or_create<P: AsRef<Path>, F>(path: P, init: F) -> FileResult<Self::Output>
    where
        F: FnOnce() -> T,
    {
        Self::try_load_or_create_in(path, init, Fs.current())
    }

    /// Read and decode the value using the provided extension.
    /// If the file don't exist, the value is created, saved, and returned.
    /// It's ok if saving fail.
    ///
    /// **Important:** If the file exists but is malformed/corrupted/badly encoded, it will be **silently overwritten** with the init value.
    /// Use [`Self::try_load_or_create_in`] to avoid silently override a badly encoded file.
    ///
    /// Panic if the path is outside of the sandbox, or not inside the file system.
    fn load_or_create_in<P: AsRef<Path>, F>(path: P, init: F, fs: FsCursor) -> Self::Output
    where
        F: FnOnce() -> T,
    {
        let path = path.as_ref();
        match Self::load_in(path, fs.clone_handle()) {
            Ok(v) => v,
            Err(_) => {
                let mut need_save = false;
                let mut fs_value = Self::from_path_and_fn_in(Some(path.to_path_buf()), |_, _| {
                    need_save = true;
                    Ok(init())
                }, fs)
                .expect("invalid path");
                if need_save {
                    let _ = fs_value.save_forced();
                }
                fs_value
            }
        }
    }
    /// See [`Self::load_or_create_in`].
    fn load_or_create<P: AsRef<Path>, F>(path: P, init: F) -> Self::Output
    where
        F: FnOnce() -> T,
    {
        Self::load_or_create_in(path, init, Fs.current())
    }

    /// Like [`Self::load_or_create_in`], with the value created using [`Default`].
    ///
    /// **Important:** If the file exists but is malformed/corrupted/badly encoded, it will be **silently overwritten** with the default value.
    /// Use [`Self::try_load_or_default_in`] to avoid silently override a badly encoded file.
    fn load_or_default_in<P: AsRef<Path>>(path: P, fs: FsCursor) -> Self::Output
    where
        T: Default,
    {
        Self::load_or_create_in(path, || ___(), fs)
    }
    /// See [`Self::load_or_default_in`].
    fn load_or_default<P: AsRef<Path>>(path: P) -> Self::Output
    where
        T: Default,
    {
        Self::load_or_default_in(path, Fs.current())
    }

    /// Like [`Self::try_load_or_create_in`], with the value created using [`Default`].
    ///
    /// If the file exists but is malformed/corrupted/badly encoded, return an error and don't override the file.
    fn try_load_or_default_in<P: AsRef<Path>>(path: P, fs: FsCursor) -> FileResult<Self::Output>
    where
        T: Default,
    {
        Self::try_load_or_create_in(path, || ___(), fs)
    }
    /// See [`Self::try_load_or_default_in`].
    fn try_load_or_default<P: AsRef<Path>>(path: P) -> FileResult<Self::Output>
    where
        T: Default,
    {
        Self::try_load_or_default_in(path, Fs.current())
    }
}


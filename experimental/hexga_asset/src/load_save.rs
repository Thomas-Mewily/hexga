use std::{borrow::Cow, collections::hash_map::Values};

use hexga_encoding::FileErrorKind;

use super::*;

/*
pub trait PersistantValue<T> : Persistant + Into<T>
{
    //fn into_value(&mut self) -> T;
}
*/

trait_marker!(Persistant: Saveable + GetPath + SetPath + HotReload);

pub trait Saveable {
    /// Attempts to save the value, but may skip the operation if no changes have been made.
    fn save(&mut self) -> FileResult {
        self.save_forced()
    }

    /// Forcefully saves the value, regardless of whether it has been modified.
    fn save_forced(&mut self) -> FileResult;
}

/*
pub trait PersistantValue<T>: Persistant + Guarded<T> {}
impl<S, T> PersistantValue<T> for S where S: Persistant + Guarded<T> {}
*/

pub trait FileSystemSave<T>: FileSystem + Default
where
    T: Save + ?Sized,
{
    /// Encode the value using the provided extension and write it to a file, in a new file system (see [`Default`]).
    fn save<P: AsRef<Path>>(value: &T, path: P) -> FileResult {
        value.save_to_fs(&mut Self::default(), path)
    }
}
impl<S, T> FileSystemSave<T> for S
where
    S: FileSystem + Default,
    T: Save + ?Sized,
{
}

/// Load / create a value with a path, in a file system `FS`.
///
/// Like an allocator, the file system is stored inside the value:
/// - the functions without suffix use a new one (see [`Default`]),
/// - the `_in_fs` functions use the given one.
///
/// The paths are relative to the home of the current sandbox (see [`IoSandbox::current`]).
/// The `_in_sandbox` functions use the given sandbox instead (as the current one during the load:
/// what is loaded during the load, ex: the assets it contains, also use it).
///
/// The paths are resolved depending on the inherited value of [`GetAutoResolve`].
pub trait FileSystemLoadSave<T, FS>
where
    T: Load + Save,
    FS: FileSystem,
{
    type Output: Persistant; //PersistantValue<T>;

    /// Fail if the path is outside of the sandbox, or not inside the file system.
    fn try_from_path_and_value_in_fs(path: Option<PathBuf>, value: T, fs: FS) -> FileResult<Self::Output>;

    /// Resolve the path, then create the value with `init`.
    ///
    /// Fail if the path is outside of the sandbox, or if `init` fail.
    #[doc(hidden)]
    fn from_path_and_fn_in_fs<F>(path: Option<PathBuf>, init: F, fs: FS) -> FileResult<Self::Output>
    where
        F: FnOnce(&mut FS, Option<&mut PathBuf>) -> FileResult<T>;

    /// Fail if the path is outside of the sandbox, or not inside the file system.
    fn try_from_path_and_value(path: Option<PathBuf>, value: T) -> FileResult<Self::Output>
    where
        FS: Default,
    {
        Self::try_from_path_and_value_in_fs(path, value, FS::default())
    }

    /// Panic if the path is outside of the sandbox, or not inside the file system.
    fn from_path_and_value_in_fs(path: Option<PathBuf>, value: T, fs: FS) -> Self::Output {
        Self::try_from_path_and_value_in_fs(path, value, fs).expect("invalid path")
    }
    /// Panic if the path is outside of the sandbox, or not inside the file system.
    fn from_path_and_value(path: Option<PathBuf>, value: T) -> Self::Output
    where
        FS: Default,
    {
        Self::from_path_and_value_in_fs(path, value, FS::default())
    }

    /// A value without path.
    fn from_value_in_fs(value: T, fs: FS) -> Self::Output {
        Self::from_path_and_value_in_fs(None, value, fs)
    }
    /// A value without path.
    fn from_value(value: T) -> Self::Output
    where
        FS: Default,
    {
        Self::from_value_in_fs(value, FS::default())
    }

    /// Read and decode the value using the provided extension.
    fn load_in_fs<P: AsRef<Path>>(path: P, fs: FS) -> FileResult<Self::Output> {
        // `from_path_and_fn_in_fs` gives the asset path, in the current sandbox (the one of the asset)
        Self::from_path_and_fn_in_fs(Some(path.as_ref().to_path_buf()), |fs, p| match p {
            Some(path) => sandboxed_load(fs, &IoSandbox::current(), path),
            None => Err(FileError::new(FileErrorKind::Io(IoError::new(IoErrorKind::InvalidData, "Missing path")))),
        }, fs)
    }
    /// Read and decode the value using the provided extension.
    fn load<P: AsRef<Path>>(path: P) -> FileResult<Self::Output>
    where
        FS: Default,
    {
        Self::load_in_fs(path, FS::default())
    }
    /// Read and decode the value using the provided extension.
    fn load_in_sandbox<S: Deref<Target = Path>, P: AsRef<Path>>(path: P, sandbox: &IoSandboxOf<S>) -> FileResult<Self::Output>
    where
        FS: Default,
    {
        Scoped::scope(&mut sandbox.to_interned(), || Self::load(path))
    }
    /// Read and decode the value using the provided extension.
    fn load_in_fs_and_sandbox<S: Deref<Target = Path>, P: AsRef<Path>>(path: P, fs: FS, sandbox: &IoSandboxOf<S>) -> FileResult<Self::Output> {
        Scoped::scope(&mut sandbox.to_interned(), || Self::load_in_fs(path, fs))
    }

    /// Read and decode the value using the provided extension.
    /// If the file don't exist, the value is created, saved, and returned.
    /// It's ok if saving fail.
    ///
    /// If the file exists but is malformed/corrupted/badly encoded, return an error and don't override the file.
    fn try_load_or_create_in_fs<P: AsRef<Path>, F>(path: P, init: F, fs: FS) -> FileResult<Self::Output>
    where
        F: FnOnce() -> T,
    {
        let path = path.as_ref();
        match Self::load_in_fs(path, fs.clone_handle()) {
            Ok(v) => Ok(v),
            Err(e) => {
                if e.is_encode() {
                    // Badly encoded
                    return Err(e);
                }

                let mut need_save = false;
                let mut fs_value = Self::from_path_and_fn_in_fs(Some(path.to_path_buf()), |_, _| {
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
    /// See [`Self::try_load_or_create_in_fs`].
    fn try_load_or_create<P: AsRef<Path>, F>(path: P, init: F) -> FileResult<Self::Output>
    where
        F: FnOnce() -> T,
        FS: Default,
    {
        Self::try_load_or_create_in_fs(path, init, FS::default())
    }
    /// See [`Self::try_load_or_create_in_fs`].
    fn try_load_or_create_in_sandbox<S: Deref<Target = Path>, P: AsRef<Path>, F>(path: P, init: F, sandbox: &IoSandboxOf<S>) -> FileResult<Self::Output>
    where
        F: FnOnce() -> T,
        FS: Default,
    {
        Scoped::scope(&mut sandbox.to_interned(), || Self::try_load_or_create(path, init))
    }
    /// See [`Self::try_load_or_create_in_fs`].
    fn try_load_or_create_in_fs_and_sandbox<S: Deref<Target = Path>, P: AsRef<Path>, F>(path: P, init: F, fs: FS, sandbox: &IoSandboxOf<S>) -> FileResult<Self::Output>
    where
        F: FnOnce() -> T,
    {
        Scoped::scope(&mut sandbox.to_interned(), || Self::try_load_or_create_in_fs(path, init, fs))
    }

    /// Read and decode the value using the provided extension.
    /// If the file don't exist, the value is created, saved, and returned.
    /// It's ok if saving fail.
    ///
    /// **Important:** If the file exists but is malformed/corrupted/badly encoded, it will be **silently overwritten** with the init value.
    /// Use [`Self::try_load_or_create_in_fs`] to avoid silently override a badly encoded file.
    ///
    /// Panic if the path is outside of the sandbox, or not inside the file system.
    fn load_or_create_in_fs<P: AsRef<Path>, F>(path: P, init: F, fs: FS) -> Self::Output
    where
        F: FnOnce() -> T,
    {
        let path = path.as_ref();
        match Self::load_in_fs(path, fs.clone_handle()) {
            Ok(v) => v,
            Err(_) => {
                let mut need_save = false;
                let mut fs_value = Self::from_path_and_fn_in_fs(Some(path.to_path_buf()), |_, _| {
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
    /// See [`Self::load_or_create_in_fs`].
    fn load_or_create<P: AsRef<Path>, F>(path: P, init: F) -> Self::Output
    where
        F: FnOnce() -> T,
        FS: Default,
    {
        Self::load_or_create_in_fs(path, init, FS::default())
    }
    /// See [`Self::load_or_create_in_fs`].
    fn load_or_create_in_sandbox<S: Deref<Target = Path>, P: AsRef<Path>, F>(path: P, init: F, sandbox: &IoSandboxOf<S>) -> Self::Output
    where
        F: FnOnce() -> T,
        FS: Default,
    {
        Scoped::scope(&mut sandbox.to_interned(), || Self::load_or_create(path, init))
    }
    /// See [`Self::load_or_create_in_fs`].
    fn load_or_create_in_fs_and_sandbox<S: Deref<Target = Path>, P: AsRef<Path>, F>(path: P, init: F, fs: FS, sandbox: &IoSandboxOf<S>) -> Self::Output
    where
        F: FnOnce() -> T,
    {
        Scoped::scope(&mut sandbox.to_interned(), || Self::load_or_create_in_fs(path, init, fs))
    }

    /// Like [`Self::load_or_create_in_fs`], with the value created using [`Default`].
    ///
    /// **Important:** If the file exists but is malformed/corrupted/badly encoded, it will be **silently overwritten** with the default value.
    /// Use [`Self::try_load_or_default_in_fs`] to avoid silently override a badly encoded file.
    fn load_or_default_in_fs<P: AsRef<Path>>(path: P, fs: FS) -> Self::Output
    where
        T: Default,
    {
        Self::load_or_create_in_fs(path, || ___(), fs)
    }
    /// See [`Self::load_or_default_in_fs`].
    fn load_or_default<P: AsRef<Path>>(path: P) -> Self::Output
    where
        T: Default,
        FS: Default,
    {
        Self::load_or_default_in_fs(path, FS::default())
    }
    /// See [`Self::load_or_default_in_fs`].
    fn load_or_default_in_sandbox<S: Deref<Target = Path>, P: AsRef<Path>>(path: P, sandbox: &IoSandboxOf<S>) -> Self::Output
    where
        T: Default,
        FS: Default,
    {
        Scoped::scope(&mut sandbox.to_interned(), || Self::load_or_default(path))
    }
    /// See [`Self::load_or_default_in_fs`].
    fn load_or_default_in_fs_and_sandbox<S: Deref<Target = Path>, P: AsRef<Path>>(path: P, fs: FS, sandbox: &IoSandboxOf<S>) -> Self::Output
    where
        T: Default,
    {
        Scoped::scope(&mut sandbox.to_interned(), || Self::load_or_default_in_fs(path, fs))
    }

    /// Like [`Self::try_load_or_create_in_fs`], with the value created using [`Default`].
    ///
    /// If the file exists but is malformed/corrupted/badly encoded, return an error and don't override the file.
    fn try_load_or_default_in_fs<P: AsRef<Path>>(path: P, fs: FS) -> FileResult<Self::Output>
    where
        T: Default,
    {
        Self::try_load_or_create_in_fs(path, || ___(), fs)
    }
    /// See [`Self::try_load_or_default_in_fs`].
    fn try_load_or_default<P: AsRef<Path>>(path: P) -> FileResult<Self::Output>
    where
        T: Default,
        FS: Default,
    {
        Self::try_load_or_default_in_fs(path, FS::default())
    }
    /// See [`Self::try_load_or_default_in_fs`].
    fn try_load_or_default_in_sandbox<S: Deref<Target = Path>, P: AsRef<Path>>(path: P, sandbox: &IoSandboxOf<S>) -> FileResult<Self::Output>
    where
        T: Default,
        FS: Default,
    {
        Scoped::scope(&mut sandbox.to_interned(), || Self::try_load_or_default(path))
    }
    /// See [`Self::try_load_or_default_in_fs`].
    fn try_load_or_default_in_fs_and_sandbox<S: Deref<Target = Path>, P: AsRef<Path>>(path: P, fs: FS, sandbox: &IoSandboxOf<S>) -> FileResult<Self::Output>
    where
        T: Default,
    {
        Scoped::scope(&mut sandbox.to_interned(), || Self::try_load_or_default_in_fs(path, fs))
    }
}

impl<T> FileSystemLoadSave<T, Io> for Io
where
    T: Load + Save,
{
    type Output = File<T, Io>;

    fn try_from_path_and_value_in_fs(path: Option<PathBuf>, value: T, fs: Io) -> FileResult<Self::Output> {
        File::<T, Io>::try_from_path_and_value_in_fs(path, value, fs)
    }

    fn from_path_and_fn_in_fs<F>(path: Option<PathBuf>, init: F, fs: Io) -> FileResult<Self::Output>
    where
        F: FnOnce(&mut Io, Option<&mut PathBuf>) -> FileResult<T>,
    {
        File::<T, Io>::from_path_and_fn_in_fs(path, init, fs)
    }
}

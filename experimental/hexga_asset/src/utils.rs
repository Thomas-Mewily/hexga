use super::*;

/// How an [`Asset`] / [`File`] is serialized: its portable path (see [`GetPath`]) if it has one, otherwise its value.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum AssetLocation<T, P> {
    Path(P),
    Value(T),
}

/// Attach the path to an I/O error.
pub(crate) fn io_at_path<T>(result: IoResult<T>, path: &Path) -> FileResult<T> {
    result.map_err(|e| FileError::new(e).with_path(Some(path.to_path_buf())))
}

/// Merge multiple results into one.
pub(crate) fn collect_errors<E>(results: impl IntoIterator<Item = Result<(), E>>) -> Result<(), Vec<E>> {
    let errors: Vec<E> = results.into_iter().filter_map(Result::err).collect();
    if errors.is_empty() { Ok(()) } else { Err(errors) }
}

/// The portable path (see [`GetPath`]). Without resolving (see [`GetAutoResolve`]), it keeps its extension:
/// `a.txt` and `a.ron` are different files.
pub(crate) fn portable_path(path: &Path, resolve: bool) -> PathBuf {
    let mut portable = path.to_portable_path();
    if !resolve && let Some(extension) = path.extension() {
        portable.set_extension(extension);
    }
    portable
}

/// The key of an asset in its manager: its file system, and its unsandboxed path (with its extension).
///
/// The same in all the sandboxes, resolving or not.
pub(crate) type AssetKey<FS> = (FS, PathBuf);

/// `path` must be an asset path (see [`asset_path`]).
pub(crate) fn asset_key<FS: Handle>(fs: &FS, path: &Path) -> AssetKey<FS> {
    (fs.clone_handle(), portable_path(path, false))
}

/// What a path is relative to (see [`IoSandbox`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum PathFrom {
    /// The home of the sandbox (see [`GetPath`]).
    Home,
    /// The root of the sandbox (see [`GetPathRoot`]).
    Root,
    /// The root of the file system, without sandbox (see [`GetPathRootUnsandboxed`]).
    RootUnsandboxed,
}

/// The path of an asset / file, used to read / write it: its unsandboxed path (see [`GetPathRootUnsandboxed`]),
/// canonicalized, with its extension resolved if `resolve` (see [`GetAutoResolve`]), and checked by the sandbox.
///
/// The same file always gives the same path, no matter how the path was written, or in which sandbox.
pub(crate) fn asset_path<T, FS, S>(fs: &mut FS, sandbox: &IoSandboxOf<S>, path: &Path, from: PathFrom, resolve: bool) -> IoResult<PathBuf>
where
    FS: FileSystem,
    T: Save,
    S: Deref<Target = Path>,
{
    let unsandboxed = match from {
        PathFrom::Home => sandbox.join(path),
        PathFrom::Root => sandbox.join_root(path),
        PathFrom::RootUnsandboxed => path.to_path_buf(),
    };
    let path = match resolve {
        // Checked after the extension is resolved: the resolved file can be a symbolic link.
        // The only file with the same name, otherwise the prefered extension.
        true => {
            let mut path = fs.resolve_path_root_unsandboxed(&unsandboxed).unwrap_or_else(|_| canonical_path(fs, &unsandboxed));
            if path.extension().is_none() {
                path.set_extension(T::prefered_extension());
            }
            path
        }
        false => fs.canonicalize_root_unsandboxed(&unsandboxed)?,
    };
    sandbox.check(fs, &path)?;
    Ok(path)
}

/// Canonicalize the unsandboxed path, without resolving the extension.
pub(crate) fn canonical_path<FS: FileSystem>(fs: &mut FS, path: &Path) -> PathBuf {
    fs.canonicalize_root_unsandboxed(path).unwrap_or_else(|_| path.to_path_buf())
}

// The files are read / written with the sandboxed functions (see `FileSystemRead` and `FileSystemWrite`),
// in the sandbox of the asset / file: the path is checked again before each operation
// (the file can have been replaced by a symbolic link since).

/// The asset path (see [`asset_path`]) for the sandboxed functions: relative to the home of the sandbox.
fn sandboxed_path<FS: FileSystem>(fs: &mut FS, sandbox: &IoSandboxInternedPath, path: &Path) -> PathBuf {
    sandbox.path_from_root_unsandboxed(fs, path)
}

/// Load the value at this asset path (see [`asset_path`]) in the sandbox: what it contains is also loaded in it.
pub(crate) fn sandboxed_load<T, FS>(fs: &mut FS, sandbox: &IoSandboxInternedPath, path: &Path) -> FileResult<T>
where
    FS: FileSystem,
    T: Load,
{
    (&mut sandbox.clone_handle()).scope(|| {
        let path = sandboxed_path(fs, sandbox, path);
        T::load_from_fs_at(fs, path)
    })
}

/// Save the value at this asset path (see [`asset_path`]) in the sandbox.
pub(crate) fn sandboxed_save<T, FS>(value: &T, fs: &mut FS, sandbox: &IoSandboxInternedPath, path: &Path) -> FileResult
where
    FS: FileSystem,
    T: Save,
{
    (&mut sandbox.clone_handle()).scope(|| {
        let path = sandboxed_path(fs, sandbox, path);
        value.save_to_fs_at(fs, path)
    })
}

/// Rename the file between these asset paths (see [`asset_path`]) in the sandbox.
pub(crate) fn sandboxed_rename<FS: FileSystem>(fs: &mut FS, sandbox: &IoSandboxInternedPath, from: &Path, to: &Path) -> IoResult {
    (&mut sandbox.clone_handle()).scope(|| {
        let (from, to) = (sandboxed_path(fs, sandbox, from), sandboxed_path(fs, sandbox, to));
        fs.rename_at(from, to)
    })
}

/// Load again the value at this asset path (see [`asset_path`]) in the sandbox (see [`sandboxed_load`]).
/// If `resolve` and the file is not found, look for a file with the same name but another extension.
///
/// Return the value, and the new asset path if it changed (already checked: the value was read from it).
pub(crate) fn sandboxed_reload<T, FS>(fs: &mut FS, sandbox: &IoSandboxInternedPath, path: &Path, resolve: bool) -> FileResult<(T, Option<PathBuf>)>
where
    FS: FileSystem,
    T: Load,
{
    if !resolve {
        return Ok((sandboxed_load(fs, sandbox, path)?, None));
    }
    (&mut sandbox.clone_handle()).scope(|| {
        let sandboxed = sandboxed_path(fs, sandbox, path);
        let (value, resolved) = match T::load_from_fs_resolved(fs, &sandboxed) {
            Ok(loaded) => loaded,
            Err(e) if e.is_io() && sandboxed.extension().is_some() => {
                // Maybe the extension was changed
                let without_extension = sandboxed.with_extension("");
                match T::load_from_fs_resolved(fs, &without_extension) {
                    Ok((value, resolved)) => (value, Some(resolved.unwrap_or(without_extension))),
                    Err(_) => return Err(e),
                }
            }
            Err(e) => return Err(e),
        };
        // Back to an asset path
        let new_path = resolved.map(|resolved| canonical_path(fs, &sandbox.join(&resolved))).filter(|new_path| new_path != path);
        Ok((value, new_path))
    })
}

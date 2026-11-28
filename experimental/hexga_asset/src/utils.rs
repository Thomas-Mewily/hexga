use super::*;

/// How an [`AssetIn`] / [`FileIn`] is serialized: its portable path (see [`GetPath`]) if it has one, otherwise its value.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum AssetLocation<T, P> {
    Path(P),
    Value(T),
}

/// Merge multiple results into one.
pub(crate) fn collect_errors<E>(results: impl IntoIterator<Item = Result<(), E>>) -> Result<(), Vec<E>> {
    let errors: Vec<E> = results.into_iter().filter_map(Result::err).collect();
    if errors.is_empty() { Ok(()) } else { Err(errors) }
}

/// The key of an asset in its manager: its portable path (see [`GetPath`]).
///
/// `path` must be an asset path (see [`asset_path`]).
pub(crate) fn asset_key(path: &Path) -> PathBuf {
    path.to_portable_path()
}

/// The path of an asset / file inside its file system, used to read / write it.
///
/// The path is resolved (missing extension) and canonicalized,
/// so the same file always gives the same path, no matter how the path was written.
///
/// This is not the portable path (see [`GetPath`] and [`asset_key`]).
pub(crate) fn asset_path<T, FS, P>(path: P) -> PathBuf
where
    FS: FileSystemProvider,
    T: Save,
    P: AsRef<Path>,
{
    let mut fs = FS::file_system();
    let path = fs.resolve_path_for::<T, _>(path);
    // resolve_path can return the path unchanged (ex: when the file doesn't exist yet)
    canonical_path::<FS, _>(path)
}

/// Canonicalize the path, without resolving the extension.
pub(crate) fn canonical_path<FS, P>(path: P) -> PathBuf
where
    FS: FileSystemProvider,
    P: AsRef<Path>,
{
    let path = path.as_ref();
    FS::file_system().canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

/// Load again the value at this asset path (see [`asset_path`]).
/// If the file is not found, look for a file with the same name but another extension.
///
/// Return the value, and the new asset path if it changed.
pub(crate) fn reload_from_fs<T, FS>(path: &Path) -> FileResult<(T, Option<PathBuf>)>
where
    FS: FileSystemProvider,
    T: Load + Save,
{
    let (value, new_path) = match T::load_from_fs_resolved(&mut FS::file_system(), path) {
        Ok((value, resolved)) => (value, resolved),
        Err(e) if e.is_io() && path.extension().is_some() => {
            // Maybe the extension was changed
            let without_extension = path.with_extension("");
            match T::load_from_fs_resolved(&mut FS::file_system(), &without_extension) {
                Ok((value, resolved)) => (value, Some(resolved.unwrap_or(without_extension))),
                Err(_) => return Err(e),
            }
        }
        Err(e) => return Err(e),
    };
    let new_path = new_path.map(canonical_path::<FS, _>).filter(|new_path| new_path != path);
    Ok((value, new_path))
}

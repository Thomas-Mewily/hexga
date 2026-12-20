use super::*;

/// How an [`Asset`] / [`File`] is serialized: its portable path (see [`GetPath`]) if it has one, otherwise its value.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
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

/// The key of an asset in its manager: its file system (with its sandbox), and its canonical path in it (with its extension).
///
/// The same file is always the same asset: whatever the current directory, and resolving or not.
pub(crate) type AssetKey = (FileSystem, PathBuf);

/// `path` must be an asset path (see [`asset_path`]), relative to the cursor.
pub(crate) fn asset_key(cursor: &CurrentWorkingDirectory, path: &Path) -> AssetKey {
    let absolute = absolute(cursor, path).unwrap_or_else(|_| cursor.join(path));
    (cursor.current_fs(), portable_path(&absolute, false))
}

/// The path in the file system of the cursor (relative to its current directory), normalized lexically.
pub(crate) fn absolute(cursor: &CurrentWorkingDirectory, path: &Path) -> IoResult<PathBuf> {
    Ok(NormalizeLexically::normalize_lexically(Path::new(&cursor.join(path)))?)
}

/// `path` (relative to the cursor), with the file name of `absolute` (ex: its resolved extension).
fn with_name_of(path: &Path, absolute: &Path) -> PathBuf {
    match (path.file_name(), absolute.file_name()) {
        (Some(_), Some(name)) => path.with_file_name(name),
        _ => absolute.to_path_buf(),
    }
}

/// The path of an asset / file, used to read / write it: relative to its cursor (as written),
/// with its extension resolved if `resolve` (see [`GetAutoResolve`]), and checked by the sandbox.
pub(crate) fn asset_path<T>(fs: &CurrentWorkingDirectory, path: &Path, resolve: bool) -> IoResult<PathBuf>
where
    T: Save,
{
    let resolved = match resolve {
        // The only file with the same name, otherwise the prefered extension.
        true => {
            let mut path = fs.resolve_path(path).or_else(|e| absolute(fs, path).map_err(|_| e))?;
            // A directory is not a file missing its extension (ex: a value loaded from a whole folder)
            let is_dir = matches!(fs.file_type_at(&path), Ok(Some(hexga_io::FileKind::Dir)));
            if path.extension().is_none() && !is_dir {
                path.set_extension(T::prefered_extension());
            }
            path
        }
        false => fs.join(path),
    };
    // Checked by the sandbox after the extension is resolved: the resolved file can be a symbolic link
    fs.canonicalize(&resolved)?;
    let absolute = absolute(fs, &resolved)?;
    Ok(with_name_of(path, &absolute))
}

/// Load the value at this asset path (see [`asset_path`]) in its file system: what it contains is also loaded in it.
pub(crate) fn load_value<T: Load>(fs: &CurrentWorkingDirectory, path: &Path) -> FileResult<T> {
    Fs.scope_fn_with(fs.clone_handle(), |_| T::load_from_fs_at(path))
}

/// Save the value at this asset path (see [`asset_path`]) in its file system.
pub(crate) fn save_value<T: Save>(value: &T, fs: &CurrentWorkingDirectory, path: &Path) -> FileResult {
    Fs.scope_fn_with(fs.clone_handle(), |_| value.save_to_fs_at(path))
}

/// Load again the value at this asset path (see [`asset_path`]) in its file system (see [`load_value`]).
/// If `resolve` and the file is not found, look for a file with the same name but another extension.
///
/// Return the value, and the new asset path if it changed (already checked: the value was read from it).
pub(crate) fn reload_value<T: Load>(fs: &CurrentWorkingDirectory, path: &Path, resolve: bool) -> FileResult<(T, Option<PathBuf>)> {
    if !resolve {
        return Ok((load_value(fs, path)?, None));
    }
    Fs.scope_fn_with(fs.clone_handle(), |_| {
        let (value, resolved) = match T::load_from_fs_resolved(path) {
            Ok(loaded) => loaded,
            Err(e) if e.is_io() && path.extension().is_some() => {
                // Maybe the extension was changed
                let without_extension = path.with_extension("");
                match T::load_from_fs_resolved(&without_extension) {
                    Ok((value, resolved)) => (value, Some(resolved.unwrap_or(without_extension))),
                    Err(_) => return Err(e),
                }
            }
            Err(e) => return Err(e),
        };
        // Still relative to the cursor
        let new_path = resolved.map(|resolved| with_name_of(path, &resolved)).filter(|new_path| new_path != path);
        Ok((value, new_path))
    })
}

/// The asset was moved (path or file system) while it was loaded without lock.
pub(crate) fn moved_during_the_load() -> IoError {
    IoError::new(IoErrorKind::Interrupted, "the asset was moved during the load")
}

use super::*;

// Replaced by a sandbox (see `IoSandbox::data`)
// pub type FileData<T> = File<T, IoData>;

/// A value of type `T`, with the path of its file in a file system (the current one by default, see [`Fs`]).
///
/// Unlike [`Asset`], it is not shared: two `File` can use the same file.
///
/// Like an allocator, its file system is stored inside it (see [`FileSystemLoadSave`]).
#[derive(Clone)]
pub struct File<T>
where
    T: Load + Save,
{
    /// If no path, it's just a value
    path: Option<PathBuf>,
    // Always Some. Is only used for Self::into_value()
    value: Option<DirtyTime<T>>,
    cursor: CurrentWorkingDirectory,
    /// `None`: the global one (see [`GetAutoResolve`]).
    auto_resolve: Option<bool>,
}

// Todo: better impl
/*
impl<T> Load for FileDataIn<T>
where
    FS: FsProvider,
    T: Load + Save,
{
}

impl<T> Save for FileDataIn<T>
where
    FS: FsProvider,
    T: Load + Save,
{
}

impl<T> FsProvider for FileDataIn<T>
where
    FS: FsProvider,
    T: Load + Save,
{
    type Fs = FS::Fs;
    fn provide_fs() -> Self::Fs { FS::provide_fs() }
}
*/

/// Serialize the portable path (see [`GetPath`]) if the file has one, otherwise the value (same as [`Asset`]).
#[cfg(feature = "serde")]
impl<T> Serialize for File<T>
where
    T: Load + Save + Serialize,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self.get_path() {
            Some(path) => AssetLocation::Path(path),
            None => AssetLocation::Value(self.value()),
        }
        .serialize(serializer)
    }
}

/// Load the file in the current file system (see [`Fs`]) if a path was serialized, otherwise use the serialized value.
#[cfg(feature = "serde")]
impl<'de, T> Deserialize<'de> for File<T>
where
    T: Load + Save + for<'de2> Deserialize<'de2>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        match AssetLocation::<T, PathBuf>::deserialize(deserializer)? {
            AssetLocation::Path(path) => Self::load(path).map_err(|e| serde::de::Error::custom(e.to_debug())),
            AssetLocation::Value(value) => Ok(Self::from_value(value)),
        }
    }
}

impl<T> From<T> for File<T>
where
    T: Load + Save,
{
    fn from(value: T) -> Self {
        Self::from_path_and_value(None, value)
    }
}

impl<T> Guarded<T> for File<T>
where
    T: Load + Save,
{
    type Guard<'a>
        = &'a T
    where
        Self: 'a;
    type Error<'a>
        = Never
    where
        Self: 'a;

    fn try_get<'a>(&'a self) -> Result<Self::Guard<'a>, Self::Error<'a>> {
        Ok(self.value())
    }
}
/*
impl<T,FS> GuardedMut<T> for FileDataOf<T,FS> where
    FS: FsProvider,
    T: Load + Save
{
    type GuardMut<'a> = &'a mut T where Self: 'a ;
    type Error<'a> = Never where Self: 'a;

    fn try_get_mut<'a>(&'a self) -> Result<Self::GuardMut<'a>, Self::Error<'a>> {
        Ok(self.value_mut())
    }
}
*/

impl<T> Saveable for File<T>
where
    T: Load + Save,
{
    fn save(&mut self) -> FileResult {
        if self.is_not_dirty() {
            return Ok(());
        }
        self.save_forced()
    }

    fn save_forced(&mut self) -> FileResult {
        let Some(path) = &self.path else {
            return Ok(());
        };
        save_value(self.value(), &self.cursor, path)?;
        /*
        if let Some(resolved) = self.value().save_to_fs_resolved(&FsCwd::provide_fs(), path)?
        {
            let _ = self.set_path(Some(resolved));
        }*/
        self.undirty();
        Ok(())
    }
}

impl<T> HotReload for File<T>
where
    T: Load + Save,
{
    type Ok = ();
    type Error = FileError;

    /// Reload the value from the file system, discarding the unsaved changes.
    ///
    /// The reloaded file is not dirty: it won't be written back when dropped.
    /// If the reload fail, nothing is changed.
    fn try_hot_reload(&mut self) -> Result<Self::Ok, Self::Error> {
        let Some(path) = &self.path else {
            return Ok(());
        };

        let (value, new_path) = reload_value::<T>(&self.cursor, path, self.auto_resolve())?;
        if let Some(new_path) = new_path {
            self.path = Some(new_path);
        }
        self.value = Some(DirtyTime::new(value, false));
        Ok(())
    }
}

impl<T> TimeLastChange for File<T>
where
    T: Load + Save,
{
    /// When the value was initialized (loaded / reloaded) or mutated for the last time.
    fn last_change(&self) -> Time {
        self.value.as_ref().unwrap().last_change()
    }
}

impl<T> File<T>
where
    T: Load + Save,
{
    /* AssetCow-specific write helper, disabled with AssetCow.
    /// Write the value to its file, even if it is not dirty: the dirty flag is not changed (see [`Saveable::save_forced`]).
    pub(crate) fn write(&self) -> FileResult {
        match &self.path {
            Some(path) => save_value(self.value(), &self.cursor, path),
            None => Ok(()),
        }
    }
    */

    /// `path` must already be an asset path (see [`asset_path`]) in this file system.
    fn new(path: Option<PathBuf>, value: DirtyTime<T>, fs: CurrentWorkingDirectory) -> Self {
        Self {
            path,
            value: Some(value),
            cursor: fs,
            auto_resolve: None,
        }
    }
}

impl<T> GetFsCwd for File<T>
where
    T: Load + Save,
{
    /// The file system of the file.
    fn current_fs_cwd(&self) -> CurrentWorkingDirectory {
        self.cursor.clone_handle()
    }
}

impl<T> SetFsCwd for File<T>
where
    T: Load + Save,
{
    fn set_current_fs_cwd(&mut self, fs: CurrentWorkingDirectory) -> Result<(), (CurrentWorkingDirectory, FileError)> {
        let Some(path) = self.path.clone() else {
            self.cursor = fs;
            return Ok(());
        };

        let (value, new_path) = match reload_value::<T>(&fs, &path, self.auto_resolve()) {
            Ok(loaded) => loaded,
            Err(e) => return Err((fs, e)),
        };
        // Don't lose the unsaved changes
        if let Err(e) = self.save() {
            return Err((fs, e));
        }

        self.cursor = fs;
        if let Some(new_path) = new_path {
            self.path = Some(new_path);
        }
        self.value = Some(DirtyTime::new(value, false));
        Ok(())
    }
}

impl<T> GetAutoResolve for File<T>
where
    T: Load + Save,
{
    /// Resolve its paths? Its own value, otherwise the global one (see [`Assets`]).
    fn auto_resolve(&self) -> bool {
        self.auto_resolve.unwrap_or_else(|| ASSET.get().auto_resolve)
    }
}

impl<T> SetAutoResolve for File<T>
where
    T: Load + Save,
{
    /// Only for this file. `None`: use the global one (see [`Assets`]).
    fn set_auto_resolve(&mut self, resolve: Option<bool>) {
        self.auto_resolve = resolve;
    }
}

impl<T> FileSystemLoadSave<T> for File<T>
where
    T: Load + Save,
{
    type Output = Self;

    fn from_path_and_fn<F>(path: Option<PathBuf>, init: F) -> FileResult<Self::Output>
    where
        F: FnOnce(IoInit<'_>) -> FileResult<T>,
    {
        let fs = Fs.current();
        let resolve = Assets.auto_resolve();
        let mut path = path.map(|path| io_at_path(asset_path::<T>(&fs, &path, resolve), &path)).transpose()?;
        let value = init(IoInit { fs: &fs, path: path.as_mut() })?;
        Ok(Self::new(path, DirtyTime::new(value, false), fs))
    }

    fn try_from_path_and_value(path: Option<PathBuf>, value: T) -> FileResult<Self::Output> {
        Self::from_path_and_fn(path, |_| Ok(value))
    }
}

/// Load / create a [`File`] in the current file system.
impl<T> FileSystemLoadSave<T> for Fs
where
    T: Load + Save,
{
    type Output = File<T>;

    fn from_path_and_fn<F>(path: Option<PathBuf>, init: F) -> FileResult<Self::Output>
    where
        F: FnOnce(IoInit<'_>) -> FileResult<T>,
    {
        File::<T>::from_path_and_fn(path, init)
    }

    fn try_from_path_and_value(path: Option<PathBuf>, value: T) -> FileResult<Self::Output> {
        File::<T>::try_from_path_and_value(path, value)
    }
}

impl<T> Hash for File<T>
where
    T: Load + Save + Hash,
{
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.cursor.hash(state);
        self.path.hash(state);
        self.value().hash(state);
    }
}

impl<T> Eq for File<T>
where
    T: Load + Save + Eq,
{
}
impl<T> PartialEq for File<T>
where
    T: Load + Save + PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.cursor == other.cursor && self.path == other.path && self.value() == other.value()
    }
}

impl<T> Wrapper for File<T>
where
    T: Load + Save,
{
    type Inside = (Option<PathBuf>, T);
}
impl<T> WrapperNew for File<T>
where
    T: Load + Save,
{
    fn new_wrapper(value: Self::Inside) -> Self {
        Self::from_path_and_value(value.0, value.1)
    }
}
impl<T> WrapperIntoInner for File<T>
where
    T: Load + Save,
{
    fn into_inner(self) -> Self::Inside {
        self.into_path_and_value()
    }
}
impl<T> WrapperTryIntoInnerOrClone for File<T>
where
    T: Load + Save,
{
    fn into_inner_or_clone(self) -> Self::Inside {
        self.into_path_and_value()
    }
}

impl<T> Debug for File<T>
where
    T: Load + Save + Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("File").field("path", &self.path).field("value", self.value()).field("fs", &self.cursor).finish()
    }
}
impl<T> Display for File<T>
where
    T: Load + Save + Display,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "File {}", self.value())?;
        if let Some(path) = &self.path {
            write!(f, " at {}", path.display())?;
        }
        Ok(())
    }
}

impl<T> std::fmt::Write for File<T>
where
    T: Load + Save + std::fmt::Write,
{
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.value_mut().write_str(s)
    }
}

impl<T> std::io::Write for File<T>
where
    T: Load + Save + std::io::Write,
{
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.value_mut().write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.value_mut().flush()
    }
}

impl<T> Deref for File<T>
where
    T: Load + Save,
{
    type Target = T;
    fn deref(&self) -> &Self::Target {
        self.value.as_ref().unwrap().deref()
    }
}
impl<T> DerefMut for File<T>
where
    T: Load + Save,
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.value.as_mut().unwrap().deref_mut()
    }
}

impl<T> File<T>
where
    T: Load + Save,
{
    pub fn value(&self) -> &T {
        self.deref()
    }
    pub fn value_mut(&mut self) -> &mut T {
        self.deref_mut()
    }

    /// Extract the value without saving it.
    pub fn into_value(self) -> T {
        self.into_path_and_value().1
    }
    /// Extract the path and value without saving it.
    ///
    /// The path is the one in its file system, with its extension: it can be used to create the file again in it.
    pub fn into_path_and_value(mut self) -> (Option<PathBuf>, T) {
        (self.path.take(), std::mem::take(&mut self.value).unwrap().into_value())
    }
}

impl<T> IsDirty for File<T>
where
    T: Load + Save,
{
    fn is_dirty(&self) -> bool {
        self.value.as_ref().unwrap().is_dirty()
    }
}
impl<T> SetDirty for File<T>
where
    T: Load + Save,
{
    fn set_dirty(&mut self, used: bool) -> &mut Self {
        self.value.as_mut().unwrap().set_dirty(used);
        self
    }
}
impl<T> GetPath for File<T>
where
    T: Load + Save,
{
    /// In its file system (see [`GetFileSystem`]).
    fn get_path(&self) -> Option<PathBuf> {
        Some(portable_path(self.path.as_ref()?, self.auto_resolve()))
    }
}

impl<T> File<T>
where
    T: Load + Save,
{
    fn set_path_from(&mut self, path: Option<&Path>) -> IoResult {
        let path = path.map(|p| asset_path::<T>(&self.cursor, p, self.auto_resolve())).transpose()?;
        if self.path == path {
            return Ok(());
        }
        self.path = path;
        self.mark_dirty();
        Ok(())
    }

    fn rename_path_from(&mut self, to: &Path) -> IoResult {
        let dest = asset_path::<T>(&self.cursor, to, self.auto_resolve())?;
        if self.path.as_ref() == Some(&dest) {
            return Ok(());
        }

        // If the rename fail, nothing is changed
        if let Some(path) = &self.path {
            self.cursor.move_to_at(path, &dest)?;
        }
        self.path = Some(dest);
        self.mark_dirty();
        Ok(())
    }
}

/// The paths are in the file system of the file (checked by its sandbox, see [`FsCwd`]).
///
/// Unlike [`Asset`], it doesn't check if a file (or another [`File`]) already use this path:
/// when renaming, an existing file at the destination is overwritten.
impl<T> SetPath for File<T>
where
    T: Load + Save,
{
    fn set_path<P: AsRef<Path>>(&mut self, path: Option<P>) -> IoResult {
        self.set_path_from(path.as_ref().map(|p| p.as_ref()))
    }

    fn rename_path<P: AsRef<Path>>(&mut self, to: P) -> IoResult {
        self.rename_path_from(to.as_ref())
    }
}

impl<T> Drop for File<T>
where
    T: Load + Save,
{
    fn drop(&mut self) {
        // Extracted by into_path_and_value: nothing to save
        if self.value.is_none() {
            return;
        }
        // Todo: if saving fail, try to save the file somewhere else / in a recovery folder ?
        let _ = self.save();
    }
}

/// Make a [`File`] from a value (see [`FileSystemLoadSave::from_path_and_value_in`]).
pub trait ToFile: Load + Save {
    /// In the current file system (see [`Fs`]).
    fn to_file(self, path: impl Into<Option<PathBuf>>) -> File<Self> {
        File::from_path_and_value(path.into(), self)
    }
    /// See [`Self::to_file`], in this file system.
    fn to_file_in(self, path: impl Into<Option<PathBuf>>, fs: CurrentWorkingDirectory) -> File<Self> {
        Fs.scope_fn_with(fs, |_| self.to_file(path))
    }
}
impl<T> ToFile for T where T: Load + Save {}

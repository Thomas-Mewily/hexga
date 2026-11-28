use super::*;

// Replaced by a sandbox (see `IoSandbox::data`)
// pub type FileData<T> = File<T, IoData>;

/// A value of type `T`, with the path of its file in the file system `FS` (the global one by default).
///
/// Unlike [`Asset`], it is not shared: two `File` can use the same file.
///
/// Like an allocator, its file system is stored inside it (see [`FileSystemLoadSave`]).
#[derive(Clone)]
pub struct File<T, FS = Io>
where
    FS: FileSystem,
    T: Load + Save,
{
    /// If no path, it's just a value
    path: Option<PathBuf>,
    // Always Some. Is only used for Self::into_value()
    value: Option<DirtyTime<T>>,
    /// The sandbox the file was created with.
    sandbox: IoSandboxInternedPath,
    fs: FS,
    /// `None`: the global one (see [`GetAutoResolve`]).
    auto_resolve: Option<bool>,
}

// Todo: better impl
/*
impl<T, FS> Load for FileDataIn<T, FS>
where
    FS: FsProvider,
    T: Load + Save,
{
}

impl<T, FS> Save for FileDataIn<T, FS>
where
    FS: FsProvider,
    T: Load + Save,
{
}

impl<T, FS> FsProvider for FileDataIn<T, FS>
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
impl<T, FS> Serialize for File<T, FS>
where
    FS: FileSystem,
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

/// Load the file in a new file system (see [`Default`]) if a path was serialized, otherwise use the serialized value.
#[cfg(feature = "serde")]
impl<'de, T, FS> Deserialize<'de> for File<T, FS>
where
    FS: FileSystem + Default,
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

impl<T, FS> From<T> for File<T, FS>
where
    FS: FileSystem + Default,
    T: Load + Save,
{
    fn from(value: T) -> Self {
        Self::from_path_and_value(None, value)
    }
}

impl<T, FS> Guarded<T> for File<T, FS>
where
    FS: FileSystem,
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

impl<T, FS> Saveable for File<T, FS>
where
    FS: FileSystem,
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
        sandboxed_save(self.value(), &mut self.fs.clone_handle(), &self.sandbox, path)?;
        /*
        if let Some(resolved) = self.value().save_to_fs_resolved(&mut FS::provide_fs(), path)?
        {
            let _ = self.set_path(Some(resolved));
        }*/
        self.undirty();
        Ok(())
    }
}

impl<T, FS> HotReload for File<T, FS>
where
    FS: FileSystem,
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

        let (value, new_path) = sandboxed_reload::<T, FS>(&mut self.fs.clone_handle(), &self.sandbox, path, self.auto_resolve())?;
        if let Some(new_path) = new_path {
            self.path = Some(new_path);
        }
        self.value = Some(DirtyTime::new(value, false));
        Ok(())
    }
}

impl<T, FS> TimeLastChange for File<T, FS>
where
    FS: FileSystem,
    T: Load + Save,
{
    /// When the value was initialized (loaded / reloaded) or mutated for the last time.
    fn last_time_change(&self) -> Time {
        self.value.as_ref().unwrap().last_time_change()
    }
}

impl<T, FS> File<T, FS>
where
    FS: FileSystem,
    T: Load + Save,
{
    /// `path` must already be an asset path (see [`asset_path`]) in this sandbox.
    fn new(path: Option<PathBuf>, value: DirtyTime<T>, sandbox: IoSandboxInternedPath, fs: FS) -> Self {
        Self {
            path,
            value: Some(value),
            sandbox,
            fs,
            auto_resolve: None,
        }
    }

    /// The path (see [`GetPath`]), relative to the home of another sandbox.
    pub fn get_path_in<S>(&self, sandbox: &IoSandboxOf<S>) -> Option<PathBuf>
    where
        S: Deref<Target = Path>,
    {
        let path = self.path.as_ref()?;
        Some(portable_path(&sandbox.path_from_root_unsandboxed(&mut self.fs.clone_handle(), path), self.auto_resolve()))
    }
}

impl<T, FS> GetSandbox for File<T, FS>
where
    FS: FileSystem,
    T: Load + Save,
{
    /// The sandbox the file was created with.
    fn sandbox(&self) -> IoSandboxInternedPath {
        self.sandbox.clone_handle()
    }
}

impl<T, FS> GetFileSystem for File<T, FS>
where
    FS: FileSystem,
    T: Load + Save,
{
    type FileSystem = FS;

    /// The file system of the file.
    fn fs(&self) -> FS {
        self.fs.clone_handle()
    }
}

impl<T, FS> SetFileSystem for File<T, FS>
where
    FS: FileSystem,
    T: Load + Save,
{
    type FileSystem = FS;

    fn set_fs(&mut self, mut fs: FS) -> Result<(), FS> {
        let Some(path) = self.path.clone() else {
            self.fs = fs;
            return Ok(());
        };

        let Ok((value, new_path)) = sandboxed_reload::<T, FS>(&mut fs, &self.sandbox, &path, self.auto_resolve()) else {
            return Err(fs);
        };
        // Don't lose the unsaved changes
        if self.save().is_err() {
            return Err(fs);
        }

        self.fs = fs;
        if let Some(new_path) = new_path {
            self.path = Some(new_path);
        }
        self.value = Some(DirtyTime::new(value, false));
        Ok(())
    }
}

impl<T, FS> GetAutoResolve for File<T, FS>
where
    FS: FileSystem,
    T: Load + Save,
{
    /// Resolve its paths? Its own value, otherwise the global one (see [`Assets`]).
    fn auto_resolve(&self) -> bool {
        self.auto_resolve.unwrap_or_else(|| ASSET.get().auto_resolve)
    }
}

impl<T, FS> SetAutoResolve for File<T, FS>
where
    FS: FileSystem,
    T: Load + Save,
{
    /// Only for this file. `None`: use the global one (see [`Assets`]).
    fn set_auto_resolve(&mut self, resolve: Option<bool>) {
        self.auto_resolve = resolve;
    }
}

impl<T, FS> FileSystemLoadSave<T, FS> for File<T, FS>
where
    FS: FileSystem,
    T: Load + Save,
{
    type Output = Self;

    fn from_path_and_fn_in_fs<F>(path: Option<PathBuf>, init: F, mut fs: FS) -> FileResult<Self::Output>
    where
        F: FnOnce(&mut FS, Option<&mut PathBuf>) -> FileResult<T>,
    {
        let sandbox = IoSandbox::current();
        let resolve = Assets.auto_resolve();
        let mut path = path
            .map(|path| io_at_path(asset_path::<T, FS, _>(&mut fs, &sandbox, &path, PathFrom::Home, resolve), &path))
            .transpose()?;
        let value = init(&mut fs, path.as_mut())?;
        Ok(Self::new(path, DirtyTime::new(value, false), sandbox, fs))
    }

    fn try_from_path_and_value_in_fs(path: Option<PathBuf>, value: T, fs: FS) -> FileResult<Self::Output> {
        Self::from_path_and_fn_in_fs(path, |_, _| Ok(value), fs)
    }
}

impl<T, FS> Hash for File<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Hash,
{
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.fs.hash(state);
        self.path.hash(state);
        self.value().hash(state);
    }
}

impl<T, FS> Ord for File<T, FS>
where
    FS: FileSystem + Ord,
    T: Load + Save + Ord,
{
    fn cmp(&self, other: &Self) -> Ordering {
        (&self.fs, &self.path, self.value()).cmp(&(&other.fs, &other.path, other.value()))
    }
}
impl<T, FS> PartialOrd for File<T, FS>
where
    FS: FileSystem + PartialOrd,
    T: Load + Save + PartialOrd,
{
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        (&self.fs, &self.path, self.value()).partial_cmp(&(&other.fs, &other.path, other.value()))
    }
}

impl<T, FS> Eq for File<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Eq,
{
}
impl<T, FS> PartialEq for File<T, FS>
where
    FS: FileSystem,
    T: Load + Save + PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.fs == other.fs && self.path == other.path && self.value() == other.value()
    }
}

impl<T, FS> Wrapper for File<T, FS>
where
    FS: FileSystem,
    T: Load + Save,
{
    type Inside = (Option<PathBuf>, T);
}
impl<T, FS> WrapperNew for File<T, FS>
where
    FS: FileSystem + Default,
    T: Load + Save,
{
    fn new_wrapper(value: Self::Inside) -> Self {
        Self::from_path_and_value(value.0, value.1)
    }
}
impl<T, FS> WrapperIntoInner for File<T, FS>
where
    FS: FileSystem,
    T: Load + Save,
{
    fn into_inner(self) -> Self::Inside {
        self.into_path_and_value()
    }
}
impl<T, FS> WrapperTryIntoInnerOrClone for File<T, FS>
where
    FS: FileSystem,
    T: Load + Save,
{
    fn into_inner_or_clone(self) -> Self::Inside {
        self.into_path_and_value()
    }
}

impl<T, FS> Debug for File<T, FS>
where
    FS: FileSystem + Debug,
    T: Load + Save + Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("File").field("path", &self.path).field("value", self.value()).field("fs", &self.fs).finish()
    }
}
impl<T, FS> Display for File<T, FS>
where
    FS: FileSystem,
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

impl<T, FS> std::fmt::Write for File<T, FS>
where
    FS: FileSystem,
    T: Load + Save + std::fmt::Write,
{
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.value_mut().write_str(s)
    }
}

impl<T, FS> std::io::Write for File<T, FS>
where
    FS: FileSystem,
    T: Load + Save + std::io::Write,
{
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.value_mut().write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.value_mut().flush()
    }
}

impl<T, FS> Deref for File<T, FS>
where
    FS: FileSystem,
    T: Load + Save,
{
    type Target = T;
    fn deref(&self) -> &Self::Target {
        self.value.as_ref().unwrap().deref()
    }
}
impl<T, FS> DerefMut for File<T, FS>
where
    FS: FileSystem,
    T: Load + Save,
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.value.as_mut().unwrap().deref_mut()
    }
}

impl<T, FS> File<T, FS>
where
    FS: FileSystem,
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
    /// The path is relative to the home of its sandbox (see [`GetPath`]), with its extension:
    /// it can be used to create the file again in the same sandbox.
    pub fn into_path_and_value(mut self) -> (Option<PathBuf>, T) {
        let path = std::mem::take(&mut self.path).map(|path| self.sandbox.path_from_root_unsandboxed(&mut self.fs.clone_handle(), &path));
        (path, std::mem::take(&mut self.value).unwrap().into_value())
    }
}

impl<T, FS> IsDirty for File<T, FS>
where
    FS: FileSystem,
    T: Load + Save,
{
    fn is_dirty(&self) -> bool {
        self.value.as_ref().unwrap().is_dirty()
    }
}
impl<T, FS> SetDirty for File<T, FS>
where
    FS: FileSystem,
    T: Load + Save,
{
    fn set_dirty(&mut self, used: bool) -> &mut Self {
        self.value.as_mut().unwrap().set_dirty(used);
        self
    }
}
impl<T, FS> GetPath for File<T, FS>
where
    FS: FileSystem,
    T: Load + Save,
{
    /// Relative to the home of its sandbox (see [`IoSandbox`]).
    fn get_path(&self) -> Option<PathBuf> {
        self.get_path_in(&self.sandbox)
    }
}
impl<T, FS> GetPathRoot for File<T, FS>
where
    FS: FileSystem,
    T: Load + Save,
{
    /// Relative to the root of its sandbox (see [`IoSandbox`]).
    fn get_path_root(&self) -> Option<PathBuf> {
        let path = self.path.as_ref()?;
        Some(portable_path(&self.sandbox.path_root_from_root_unsandboxed(&mut self.fs.clone_handle(), path), self.auto_resolve()))
    }
}
impl<T, FS> GetPathRootUnsandboxed for File<T, FS>
where
    FS: FileSystem,
    T: Load + Save,
{
    /// Relative to the root of its file system, without sandbox (see [`IoSandbox`]).
    fn get_path_root_unsandboxed(&self) -> Option<PathBuf> {
        self.path.clone()
    }
}

impl<T, FS> File<T, FS>
where
    FS: FileSystem,
    T: Load + Save,
{
    fn set_path_from(&mut self, path: Option<&Path>, from: PathFrom) -> IoResult {
        let path = path.map(|p| asset_path::<T, FS, _>(&mut self.fs.clone_handle(), &self.sandbox, p, from, self.auto_resolve())).transpose()?;
        if self.path == path {
            return Ok(());
        }
        self.path = path;
        self.mark_dirty();
        Ok(())
    }

    fn rename_path_from(&mut self, to: &Path, from: PathFrom) -> IoResult {
        let dest = asset_path::<T, FS, _>(&mut self.fs.clone_handle(), &self.sandbox, to, from, self.auto_resolve())?;
        if self.path.as_ref() == Some(&dest) {
            return Ok(());
        }

        let renamed = match &self.path {
            Some(path) => sandboxed_rename(&mut self.fs.clone_handle(), &self.sandbox, path, &dest),
            None => Ok(()),
        };
        // Even if the rename failed, the file now use the destination (it will be saved there).
        self.path = Some(dest);
        self.mark_dirty();
        renamed
    }
}

/// The paths are checked by the sandbox of the file (see [`IoSandbox`]).
///
/// Unlike [`Asset`], it doesn't check if a file (or another [`File`]) already use this path:
/// when renaming, an existing file at the destination is overwritten.
impl<T, FS> SetPath for File<T, FS>
where
    FS: FileSystem,
    T: Load + Save,
{
    fn set_path<P: AsRef<Path>>(&mut self, path: Option<P>) -> IoResult {
        self.set_path_from(path.as_ref().map(|p| p.as_ref()), PathFrom::Home)
    }

    fn rename_path<P: AsRef<Path>>(&mut self, to: P) -> IoResult {
        self.rename_path_from(to.as_ref(), PathFrom::Home)
    }
}
/// See [`SetPath`].
impl<T, FS> SetPathRoot for File<T, FS>
where
    FS: FileSystem,
    T: Load + Save,
{
    fn set_path_root<P: AsRef<Path>>(&mut self, path: Option<P>) -> IoResult {
        self.set_path_from(path.as_ref().map(|p| p.as_ref()), PathFrom::Root)
    }

    fn rename_path_root<P: AsRef<Path>>(&mut self, to: P) -> IoResult {
        self.rename_path_from(to.as_ref(), PathFrom::Root)
    }
}
/// See [`SetPath`].
impl<T, FS> SetPathRootUnsandboxed for File<T, FS>
where
    FS: FileSystem,
    T: Load + Save,
{
    fn set_path_root_unsandboxed<P: AsRef<Path>>(&mut self, path: Option<P>) -> IoResult {
        self.set_path_from(path.as_ref().map(|p| p.as_ref()), PathFrom::RootUnsandboxed)
    }

    fn rename_path_root_unsandboxed<P: AsRef<Path>>(&mut self, to: P) -> IoResult {
        self.rename_path_from(to.as_ref(), PathFrom::RootUnsandboxed)
    }
}

impl<T, FS> Drop for File<T, FS>
where
    FS: FileSystem,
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

pub trait ToFileData: Load + Save {
    fn to_file_data<FS: FileSystem + Default>(self, path: Option<PathBuf>) -> File<Self, FS> {
        File::from_path_and_value(path, self)
    }
}
impl<T> ToFileData for T where T: Load + Save {}

use super::*;

pub type FileData<T> = FileIn<T, IoData>;
pub type FileGlobal<T> = FileIn<T, IoGlobal>;

#[derive(Clone)]
pub struct FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save,
{
    /// If no path, it's just a value
    path: Option<PathBuf>,
    // Always Some. Is only used for Self::into_value()
    value: Option<DirtyTime<T>>,
    phantom: PhantomData<FS>,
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

/// Serialize the portable path (see [`GetPath`]) if the file has one, otherwise the value (same as [`AssetIn`]).
#[cfg(feature = "serde")]
impl<T, FS> Serialize for FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save + Serialize,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match &self.path {
            Some(path) => AssetLocation::Path(path.to_portable_path()),
            None => AssetLocation::Value(self.value()),
        }
        .serialize(serializer)
    }
}

/// Load the file if a path was serialized, otherwise use the serialized value.
#[cfg(feature = "serde")]
impl<'de, T, FS> Deserialize<'de> for FileIn<T, FS>
where
    FS: FileSystemProvider,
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

impl<T, FS> From<T> for FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save,
{
    fn from(value: T) -> Self {
        Self::from_path_and_value(None, value)
    }
}

impl<T, FS> Guarded<T> for FileIn<T, FS>
where
    FS: FileSystemProvider,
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

impl<T, FS> Saveable for FileIn<T, FS>
where
    FS: FileSystemProvider,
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
        self.value().save_to_fs_at(&mut FS::file_system(), path)?;
        /*
        if let Some(resolved) = self.value().save_to_fs_resolved(&mut FS::provide_fs(), path)?
        {
            let _ = self.set_path(Some(resolved));
        }*/
        self.undirty();
        Ok(())
    }
}

impl<T, FS> HotReload for FileIn<T, FS>
where
    FS: FileSystemProvider,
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

        let (value, new_path) = reload_from_fs::<T, FS>(path)?;
        if let Some(new_path) = new_path {
            self.path = Some(new_path);
        }
        self.value = Some(DirtyTime::new(value, false));
        Ok(())
    }
}

impl<T, FS> TimeLastChange for FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save,
{
    /// When the value was initialized (loaded / reloaded) or mutated for the last time.
    fn last_time_change(&self) -> Time {
        self.value.as_ref().unwrap().last_time_change()
    }
}

impl<T, FS> FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save,
{
    /// `path` must already be an asset path (see [`asset_path`]).
    fn new(path: Option<PathBuf>, value: DirtyTime<T>) -> Self {
        Self {
            path,
            value: Some(value),
            phantom: PhantomData,
        }
    }
}

impl<T, FS> FileSystemLoadSave<T, FS> for FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save,
{
    type Output = Self;

    fn from_path_and_fn<F>(path: Option<PathBuf>, init: F) -> FileResult<Self::Output>
    where
        F: FnOnce(Option<&mut PathBuf>) -> FileResult<T>,
    {
        let mut path = path.map(asset_path::<T, FS, _>);
        let value = init(path.as_mut())?;
        Ok(Self::new(path, DirtyTime::new(value, false)))
    }

    fn from_path_and_value(path: Option<PathBuf>, value: T) -> Self::Output {
        Self::new(path.map(asset_path::<T, FS, _>), DirtyTime::new(value, false))
    }
}

impl<T, FS> Hash for FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save + Hash,
{
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.path.hash(state);
        self.value().hash(state);
    }
}

impl<T, FS> Ord for FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save + Ord,
{
    fn cmp(&self, other: &Self) -> Ordering {
        (&self.path, self.value()).cmp(&(&other.path, other.value()))
    }
}
impl<T, FS> PartialOrd for FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save + PartialOrd,
{
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        (&self.path, self.value()).partial_cmp(&(&other.path, other.value()))
    }
}

impl<T, FS> Eq for FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save + Eq,
{
}
impl<T, FS> PartialEq for FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save + PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.path == other.path && self.value() == other.value()
    }
}

impl<T, FS> Wrapper for FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save,
{
    type Inside = (Option<PathBuf>, T);
}
impl<T, FS> WrapperNew for FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save,
{
    fn new_wrapper(value: Self::Inside) -> Self {
        Self::from_path_and_value(value.0, value.1)
    }
}
impl<T, FS> WrapperIntoInner for FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save,
{
    fn into_inner(self) -> Self::Inside {
        self.into_path_and_value()
    }
}
impl<T, FS> WrapperTryIntoInnerOrClone for FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save,
{
    fn into_inner_or_clone(self) -> Self::Inside {
        self.into_path_and_value()
    }
}

impl<T, FS> Debug for FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save + Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("File").field("path", &self.path).field("value", self.value()).finish()
    }
}
impl<T, FS> Display for FileIn<T, FS>
where
    FS: FileSystemProvider,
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

impl<T, FS> std::fmt::Write for FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save + std::fmt::Write,
{
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.value_mut().write_str(s)
    }
}

impl<T, FS> std::io::Write for FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save + std::io::Write,
{
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.value_mut().write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.value_mut().flush()
    }
}

impl<T, FS> Deref for FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save,
{
    type Target = T;
    fn deref(&self) -> &Self::Target {
        self.value.as_ref().unwrap().deref()
    }
}
impl<T, FS> DerefMut for FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save,
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.value.as_mut().unwrap().deref_mut()
    }
}

impl<T, FS> FileIn<T, FS>
where
    FS: FileSystemProvider,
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
    pub fn into_path_and_value(mut self) -> (Option<PathBuf>, T) {
        (std::mem::take(&mut self.path), std::mem::take(&mut self.value).unwrap().into_value())
    }
}

impl<T, FS> IsDirty for FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save,
{
    fn is_dirty(&self) -> bool {
        self.value.as_ref().unwrap().is_dirty()
    }
}
impl<T, FS> SetDirty for FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save,
{
    fn set_dirty(&mut self, used: bool) -> &mut Self {
        self.value.as_mut().unwrap().set_dirty(used);
        self
    }
}
impl<T, FS> GetPath for FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save,
{
    fn get_path(&self) -> Option<PathBuf> {
        self.path.as_ref().map(|path| path.to_portable_path())
    }
}
impl<T, FS> GetPlatformPath for FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save,
{
    fn get_platform_path(&self) -> Option<PathBuf> {
        FS::file_system().platform_path(self.path.as_ref()?).ok()
    }
}
impl<T, FS> SetPlatformPath for FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save,
{
    /// See [`SetPath::set_path`].
    fn set_platform_path<P: AsRef<Path>>(&mut self, path: Option<P>) -> IoResult {
        let path = path.map(|path| FS::file_system().path_from_platform(path)).transpose()?;
        self.set_path(path)
    }

    /// See [`SetPath::rename_path`].
    fn rename_platform_path<P: AsRef<Path>>(&mut self, to: P) -> IoResult {
        let to = FS::file_system().path_from_platform(to)?;
        self.rename_path(to)
    }
}
impl<T, FS> SetPath for FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save,
{
    /// Unlike [`AssetIn`], it doesn't check if a file (or another [`FileIn`]) already use this path.
    fn set_path<P: AsRef<Path>>(&mut self, path: Option<P>) -> IoResult {
        let path = path.map(|p| asset_path::<T, FS, _>(p));
        if self.path == path {
            return Ok(());
        }
        self.path = path;
        self.mark_dirty();
        Ok(())
    }

    /// Unlike [`AssetIn`], it doesn't check if a file (or another [`FileIn`]) already use the destination:
    /// an existing file at the destination is overwritten.
    fn rename_path<P: AsRef<Path>>(&mut self, to: P) -> IoResult {
        let dest = asset_path::<T, FS, _>(to);
        if self.path.as_ref() == Some(&dest) {
            return Ok(());
        }

        let renamed = match &self.path {
            Some(path) => FS::file_system().rename_at(path, &dest),
            None => Ok(()),
        };
        // Even if the rename failed, the file now use the destination (it will be saved there).
        self.path = Some(dest);
        self.mark_dirty();
        renamed
    }
}

impl<T, FS> Drop for FileIn<T, FS>
where
    FS: FileSystemProvider,
    T: Load + Save,
{
    fn drop(&mut self) {
        // Todo: if saving fail, try to save the file somewhere else / in a recovery folder ?
        let _ = self.save();
    }
}

pub trait ToFileData: Load + Save {
    fn to_file_data<FS: FileSystemProvider>(self, path: Option<PathBuf>) -> FileIn<Self, FS> {
        FileIn::from_path_and_value(path, self)
    }
}
impl<T> ToFileData for T where T: Load + Save {}

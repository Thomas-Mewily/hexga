use std::any::TypeId;

use super::*;

//pub type AssetData<T> = AssetDataIn<T>;

// Not a FileData, because every operation that can modify the Path also need to update hashmap<Path, Asset> inside the global AssetsManager.
#[derive(Clone)]
pub struct AssetValue<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    /// If no path, it's just a value. The asset path (see [`asset_path`]).
    pub(crate) path: Option<PathBuf>,

    // Always Some. Is only used for Self::into_value()
    pub(crate) value: Option<DirtyTime<T>>,
    /// The sandbox the asset was created with.
    pub(crate) sandbox: IoSandboxInternedPath,
    /// The file system of the asset: part of its identity.
    pub(crate) fs: FS,
    /// `None`: the one of its type (see [`GetAutoResolve`]).
    pub(crate) auto_resolve: Option<bool>,
}

impl<T, FS> Hash for AssetValue<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async + Hash,
{
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.fs.hash(state);
        self.path.hash(state);
        self.value().hash(state);
    }
}

impl<T, FS> Ord for AssetValue<T, FS>
where
    FS: FileSystem + Ord,
    T: Load + Save + Async + Ord,
{
    fn cmp(&self, other: &Self) -> Ordering {
        (&self.fs, &self.path, self.value()).cmp(&(&other.fs, &other.path, other.value()))
    }
}
impl<T, FS> PartialOrd for AssetValue<T, FS>
where
    FS: FileSystem + PartialOrd,
    T: Load + Save + Async + PartialOrd,
{
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        (&self.fs, &self.path, self.value()).partial_cmp(&(&other.fs, &other.path, other.value()))
    }
}

impl<T, FS> Eq for AssetValue<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async + Eq,
{
}
impl<T, FS> PartialEq for AssetValue<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async + PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.fs == other.fs && self.path == other.path && self.value() == other.value()
    }
}

impl<T, FS> Debug for AssetValue<T, FS>
where
    FS: FileSystem + Debug,
    T: Load + Save + Async + Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("Asset").field("path", &self.path).field("value", self.value()).field("fs", &self.fs).finish()
    }
}

impl<T, FS> Display for AssetValue<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async + Display,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "Asset {}", self.value())?;
        if let Some(path) = &self.path {
            write!(f, " at {}", path.display())?;
        }
        Ok(())
    }
}

impl<T, FS> Deref for AssetValue<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    type Target = T;
    fn deref(&self) -> &Self::Target {
        self.value.as_ref().unwrap().deref()
    }
}
impl<T, FS> DerefMut for AssetValue<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.value.as_mut().unwrap().deref_mut()
    }
}

impl<T, FS> AssetValue<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    pub(crate) fn new(path: Option<PathBuf>, value: DirtyTime<T>, sandbox: IoSandboxInternedPath, fs: FS) -> Self {
        Self {
            path,
            value: Some(value),
            sandbox,
            fs,
            auto_resolve: None,
        }
    }

    /// Resolve its paths? Its own value, otherwise the one of its type (see [`GetAutoResolve`]).
    pub(crate) fn auto_resolve(&self) -> bool {
        // Lock order: asset, then global
        self.auto_resolve.unwrap_or_else(|| ASSET.get().auto_resolve_of::<T, FS>())
    }

    /// The key of the asset in its manager, if it has a path.
    pub(crate) fn key(&self) -> Option<AssetKey<FS>> {
        Some(asset_key(&self.fs, self.path.as_ref()?))
    }

    /// Replace the value with one that match the file on disk (not dirty).
    pub(crate) fn set_reloaded_value(&mut self, value: T) {
        self.value = Some(DirtyTime::new(value, false));
    }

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
    /// it can be used to create the asset again in the same sandbox.
    pub fn into_path_and_value(mut self) -> (Option<PathBuf>, T) {
        (self.path_with_extension(), std::mem::take(&mut self.value).unwrap().into_value())
    }

    /// The path relative to the home of its sandbox (see [`GetPath`]), not portable: with its extension.
    pub(crate) fn path_with_extension(&self) -> Option<PathBuf> {
        Some(self.sandbox.path_from_root_unsandboxed(&mut self.fs.clone_handle(), self.path.as_ref()?))
    }
}

impl<T, FS> GetSandbox for AssetValue<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    /// The sandbox the asset was created with.
    fn sandbox(&self) -> IoSandboxInternedPath {
        self.sandbox.clone_handle()
    }
}

impl<T, FS> GetFileSystem for AssetValue<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    type FileSystem = FS;

    /// The file system of the asset: part of its identity.
    fn fs(&self) -> FS {
        self.fs.clone_handle()
    }
}

impl<T, FS> TimeLastChange for AssetValue<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    /// When the value was initialized (loaded / reloaded) or mutated for the last time.
    fn last_time_change(&self) -> Time {
        self.value.as_ref().unwrap().last_time_change()
    }
}

impl<T, FS> IsDirty for AssetValue<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    fn is_dirty(&self) -> bool {
        self.value.as_ref().unwrap().is_dirty()
    }
}
impl<T, FS> SetDirty for AssetValue<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    fn set_dirty(&mut self, used: bool) -> &mut Self {
        self.value.as_mut().unwrap().set_dirty(used);
        self
    }
}

impl<T, FS> Drop for AssetValue<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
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

impl<T, FS> Saveable for AssetValue<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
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
        self.undirty();
        Ok(())
    }
}

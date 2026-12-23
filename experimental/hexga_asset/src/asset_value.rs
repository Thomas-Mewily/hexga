use super::*;

// Not a FileData, because every operation that can modify the Path also need to update hashmap<Path, Asset> inside the global AssetsManager.
#[derive(Clone)]
pub struct AssetValue<T>
where
    T: Load + Save + Async,
{
    /// If no path, it's just a value. The asset path (see [`asset_path`]).
    pub(crate) path: Option<PathBuf>,

    // Always Some. Is only used for Self::into_value()
    pub(crate) value: Option<DirtyTime<T>>,
    /// The file system of the asset, with its sandbox: part of its identity.
    pub(crate) cursor: CurrentWorkingDirectory,
    /// `None`: the one of its type (see [`GetAutoResolve`]).
    pub(crate) auto_resolve: Option<bool>,
    /// When it was loaded (or made), since the launch of the app: see [`AssetInfo::loaded`].
    pub(crate) loaded: Time,
}

impl<T> Hash for AssetValue<T>
where
    T: Load + Save + Async + Hash,
{
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.cursor.hash(state);
        self.path.hash(state);
        self.value().hash(state);
    }
}

impl<T> Eq for AssetValue<T> where T: Load + Save + Async + Eq {}
impl<T> PartialEq for AssetValue<T>
where
    T: Load + Save + Async + PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.cursor == other.cursor && self.path == other.path && self.value() == other.value()
    }
}

impl<T> Debug for AssetValue<T>
where
    T: Load + Save + Async + Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("Asset").field("path", &self.path).field("value", self.value()).field("fs", &self.cursor).finish()
    }
}

impl<T> Display for AssetValue<T>
where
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

impl<T> Deref for AssetValue<T>
where
    T: Load + Save + Async,
{
    type Target = T;
    fn deref(&self) -> &Self::Target {
        self.value.as_ref().unwrap().deref()
    }
}
impl<T> DerefMut for AssetValue<T>
where
    T: Load + Save + Async,
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.value.as_mut().unwrap().deref_mut()
    }
}

impl<T> AssetValue<T>
where
    T: Load + Save + Async,
{
    pub(crate) fn new(path: Option<PathBuf>, value: DirtyTime<T>, fs: CurrentWorkingDirectory) -> Self {
        Self {
            path,
            value: Some(value),
            cursor: fs,
            auto_resolve: None,
            loaded: Time::since_launch(),
        }
    }

    /// Resolve its paths? Its own value, otherwise the one of its type (see [`GetAutoResolve`]).
    pub(crate) fn auto_resolve(&self) -> bool {
        // Lock order: asset, then global
        self.auto_resolve.unwrap_or_else(|| ASSET.get().auto_resolve_of::<T>())
    }

    /// The key of the asset in its manager, if it has a path.
    pub(crate) fn key(&self) -> Option<AssetKey> {
        Some(asset_key(&self.cursor, self.path.as_ref()?))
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
    /// The path is the one in its file system, with its extension: it can be used to create the asset again in it.
    pub fn into_path_and_value(mut self) -> (Option<PathBuf>, T) {
        (self.path.take(), std::mem::take(&mut self.value).unwrap().into_value())
    }
}

impl<T> GetFsCwd for AssetValue<T>
where
    T: Load + Save + Async,
{
    /// The file system of the asset: part of its identity.
    fn current_fs_cwd(&self) -> CurrentWorkingDirectory {
        self.cursor.clone_handle()
    }
}

impl<T> TimeLastChange for AssetValue<T>
where
    T: Load + Save + Async,
{
    /// When the value was initialized (loaded / reloaded) or mutated for the last time.
    fn last_change(&self) -> Time {
        self.value.as_ref().unwrap().last_change()
    }
}

impl<T> IsDirty for AssetValue<T>
where
    T: Load + Save + Async,
{
    fn is_dirty(&self) -> bool {
        self.value.as_ref().unwrap().is_dirty()
    }
}
impl<T> SetDirty for AssetValue<T>
where
    T: Load + Save + Async,
{
    fn set_dirty(&mut self, used: bool) -> &mut Self {
        self.value.as_mut().unwrap().set_dirty(used);
        self
    }
}

impl<T> Drop for AssetValue<T>
where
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

impl<T> Saveable for AssetValue<T>
where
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
        save_value(self.value(), &self.cursor, path)?;
        self.undirty();
        Ok(())
    }
}

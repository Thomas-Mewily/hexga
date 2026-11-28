use std::sync::{Arc, RwLock, RwLockWriteGuard};

use super::*;

/*
pub struct AssetIn<T, IO>
    where
    IO: FsProvider,
    T: Load + Save + Async
{
    data: FileDataOf<T, IO>
}
*/

pub type AssetGlobal<T> = AssetIn<T, IoGlobal>;
pub type AssetData<T> = AssetIn<T, IoData>;

pub struct AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    inner: Arc<RwLock<AssetValue<T, FS>>>,
}

#[cfg(feature = "serde")]
impl<T, FS> Serialize for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async + Serialize,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let asset = self.get();
        match &asset.path {
            Some(path) => AssetLocation::Path(path.to_portable_path()),
            None => AssetLocation::Value(asset.value()),
        }
        .serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de, T, FS> Deserialize<'de> for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async + for<'de2> Deserialize<'de2>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let val = AssetLocation::<T, PathBuf>::deserialize(deserializer)?;
        match val {
            AssetLocation::Path(path) => AssetIn::load(path).map_err(|e| serde::de::Error::custom(e.to_debug())),
            AssetLocation::Value(value) => Ok(AssetIn::from_value(value)),
        }
    }
}

impl<T, FS> Clone for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    fn clone(&self) -> Self {
        Self { inner: self.inner.clone() }
    }
}
impl<T, FS> SharedCount for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    fn strong_count(&self) -> usize {
        self.inner.strong_count()
    }

    fn weak_count(&self) -> usize {
        self.inner.weak_count()
    }
}
impl<T, FS> SharedDowngrade for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    type Ouput = AssetWeakIn<T, FS>;

    fn downgrade(&self) -> Self::Ouput {
        AssetWeakIn { inner: self.inner.downgrade() }
    }
}

impl<T, FS> Wrapper for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    type Inside = (Option<PathBuf>, T);
}
impl<T, FS> WrapperNew for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    fn new_wrapper(value: Self::Inside) -> Self {
        Self::from_path_and_value(value.0, value.1)
    }
}
impl<T, FS> WrapperTryIntoInner for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    fn into_inner(self) -> Option<Self::Inside> {
        Some(WrapperIntoInner::into_inner(Arc::into_inner(self.inner)?).into_path_and_value())
    }
}
impl<T, FS> WrapperTryIntoInnerOrClone for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async + Clone,
{
    fn into_inner_or_clone(self) -> Self::Inside {
        match Arc::try_unwrap(self.inner) {
            Ok(guard) => WrapperIntoInner::into_inner(guard).into_path_and_value(),
            Err(inner) => {
                let asset = AssetIn { inner };
                let v = asset.get();
                (v.path.clone(), v.value().clone())
            }
        }
    }
}

impl<T, FS> Debug for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async + Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self.try_get() {
            Ok(v) => write!(f, "{:?}", v.deref()),
            Err(e) => write!(f, "Can't read asset {:?}", e),
        }
    }
}
impl<T, FS> Display for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async + Display,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self.try_get() {
            Ok(v) => write!(f, "{}", v.deref()),
            Err(e) => write!(f, "Can't read asset {:?}", e),
        }
    }
}

impl<T, FS> std::fmt::Write for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async + std::fmt::Write,
{
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.value_mut().write_str(s)
    }
}

impl<T, FS> std::io::Write for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async + std::io::Write,
{
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.value_mut().write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.value_mut().flush()
    }
}

impl<T, FS> Guarded<AssetValue<T, FS>> for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    type Guard<'a>
        = <RwLock<AssetValue<T, FS>> as Guarded<AssetValue<T, FS>>>::Guard<'a>
    where
        Self: 'a;
    type Error<'a>
        = <RwLock<AssetValue<T, FS>> as Guarded<AssetValue<T, FS>>>::Error<'a>
    where
        Self: 'a;
    fn try_get<'a>(&'a self) -> Result<Self::Guard<'a>, Self::Error<'a>> {
        self.inner.try_get()
    }
}
impl<T, FS> GuardedMut<AssetValue<T, FS>> for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    type GuardMut<'a>
        = <RwLock<AssetValue<T, FS>> as GuardedMut<AssetValue<T, FS>>>::GuardMut<'a>
    where
        Self: 'a;
    type Error<'a>
        = <RwLock<AssetValue<T, FS>> as GuardedMut<AssetValue<T, FS>>>::Error<'a>
    where
        Self: 'a;
    fn try_get_mut<'a>(&'a self) -> Result<Self::GuardMut<'a>, Self::Error<'a>> {
        self.inner.try_get_mut()
    }
}

impl<T, FS> AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    pub fn value(&self) -> impl Deref<Target = T> {
        hexga_core::utils::DoubleDeref::from(self.get())
    }
    pub fn value_mut(&mut self) -> impl DerefMut<Target = T> {
        hexga_core::utils::DoubleDeref::from(self.get_mut())
    }
}

impl<T, FS> TimeLastChange for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    /// When the asset was initialized (loaded / reloaded) or mutated for the last time.
    fn last_time_change(&self) -> Time {
        self.get().last_time_change()
    }
}

impl<T, FS> IsDirty for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    fn is_dirty(&self) -> bool {
        self.get().is_dirty()
    }
}

impl<T, FS> SetDirty for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    fn set_dirty(&mut self, used: bool) -> &mut Self {
        self.get_mut().set_dirty(used);
        self
    }
}

impl<T, FS> GetPath for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    fn get_path(&self) -> Option<PathBuf> {
        self.get().path.as_ref().map(|path| path.to_portable_path())
    }
}

impl<T, FS> GetPlatformPath for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    fn get_platform_path(&self) -> Option<PathBuf> {
        let path = self.get().path.clone()?;
        FS::file_system().platform_path(path).ok()
    }
}

impl<T, FS> SetPlatformPath for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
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

impl<T, FS> AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    /// Return true if both point to the same asset.
    pub fn ptr_eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner)
    }

    /// The lifetime of this asset. Set when it is loaded (see [`AssetsOfTypeIn::default_lifetime`]).
    ///
    /// An asset without path is not stored by the manager: it is always [`AssetLifetime::ReferenceCounted`].
    pub fn lifetime(&self) -> AssetLifetime {
        // Lock order: asset, then global
        let data = self.get();
        let Some(path) = &data.path else {
            return AssetLifetime::ReferenceCounted;
        };
        ASSET
            .get()
            .try_manager::<T, FS>()
            .and_then(|manager| manager.values.get(&asset_key(path)))
            .filter(|shared| shared.ptr_eq(self))
            .map_or(AssetLifetime::ReferenceCounted, |shared| shared.lifetime())
    }

    /// No effect if the asset has no path (it is not stored by the manager).
    pub fn set_lifetime(&self, lifetime: AssetLifetime) {
        // Lock order: asset, then global
        let data = self.get();
        let Some(path) = &data.path else {
            return;
        };
        let mut assets = ASSET.get_mut();
        let manager: &mut AssetsManagerOfType<T, FS> = assets.manager_mut::<T, FS>();
        if let Some(shared) = manager.values.get_mut(&asset_key(path))
            && shared.ptr_eq(self)
        {
            // The replaced strong ref is not the last one (`self` is alive): it never unload the asset.
            *shared = AssetShared::new(self, lifetime);
        }
    }

    /// Move this asset to `path` inside the manager, and update `data.path`.
    /// The asset keep its lifetime.
    ///
    /// `path` must already be an asset path (see [`asset_path`]).
    ///
    /// Fail with [`IoErrorKind::AlreadyExists`] if another loaded asset already use `path`.
    /// In that case nothing is changed.
    pub(crate) fn force_set_path(&self, data: &mut RwLockWriteGuard<'_, AssetValue<T, FS>>, path: Option<PathBuf>, manager: &mut AssetsManagerOfType<T, FS>) -> IoResult {
        if data.path == path {
            return Ok(());
        }
        if let Some(path) = &path {
            manager.check_path_not_loaded(&asset_key(path), self)?;
        }

        // Only remove our own entry. Dropping it never unload the asset (`self` is alive).
        let mut moved = None;
        if let Some(old_path) = data.path.take() {
            let old_key = asset_key(&old_path);
            if manager.values.get(&old_key).is_some_and(|shared| shared.ptr_eq(self)) {
                moved = manager.values.remove(&old_key);
            }
        }

        if let Some(path) = path {
            let shared = moved.unwrap_or_else(|| manager.new_shared(self));
            // The replaced entry is either ours or a dead weak (checked above): dropping it never unload an asset.
            manager.values.insert(asset_key(&path), shared);
            data.path = Some(path);
        }
        Ok(())
    }

    fn new_unregistered(path: Option<PathBuf>, value: DirtyTime<T>) -> Self {
        Self {
            inner: Arc::new(RwLock::new(AssetValue::new(path, value))),
        }
    }

    /// Create a new asset at this asset path (see [`asset_path`]) and register it in the manager.
    ///
    /// The caller must check that no loaded asset already use this path.
    fn new_registered(manager: &mut AssetsManagerOfType<T, FS>, path: PathBuf, value: DirtyTime<T>) -> Self {
        let key = asset_key(&path);
        let asset = Self::new_unregistered(Some(path), value);
        let shared = manager.new_shared(&asset);
        manager.values.insert(key, shared);
        asset
    }
}

impl<T, FS> SetPath for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    /// Fail with [`IoErrorKind::AlreadyExists`] if another loaded asset already use this path,
    /// or if another file already exist at this path (whatever its extension).
    fn set_path<P: AsRef<Path>>(&mut self, path: Option<P>) -> IoResult {
        let path = path.map(|p| asset_path::<T, FS, _>(p));

        // Lock order: asset, then global
        let mut data: RwLockWriteGuard<'_, AssetValue<T, FS>> = self.get_mut();
        if data.path == path {
            return Ok(());
        }
        let mut assets = ASSET.get_mut();
        let manager: &mut AssetsManagerOfType<T, FS> = assets.manager_mut::<T, FS>();

        if let Some(path) = &path {
            manager.check_path_available(path, self, data.path.as_deref())?;
        }
        self.force_set_path(&mut data, path, manager)?;
        data.mark_dirty();
        Ok(())
    }

    /// Fail with [`IoErrorKind::AlreadyExists`] if another loaded asset already use the destination,
    /// or if another file already exist at the destination (whatever its extension).
    /// In that case nothing is changed (including the file system).
    fn rename_path<P: AsRef<Path>>(&mut self, to: P) -> IoResult {
        let dest = asset_path::<T, FS, _>(to);

        // Lock order: asset, then global
        let mut data = self.get_mut();
        if data.path.as_ref() == Some(&dest) {
            return Ok(());
        }
        let mut assets = ASSET.get_mut();
        let manager: &mut AssetsManagerOfType<T, FS> = assets.manager_mut::<T, FS>();

        // Check before touching the file system: the rename would overwrite the existing file.
        manager.check_path_available(&dest, self, data.path.as_deref())?;

        let renamed = match data.path.clone() {
            Some(path) => FS::file_system().rename_at(&path, &dest),
            None => Ok(()),
        };
        // Even if the rename failed, the asset now use the destination (it will be saved there).
        self.force_set_path(&mut data, Some(dest), manager)?;
        data.mark_dirty();
        renamed
    }
}

impl<T, FS> Saveable for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    fn save(&mut self) -> FileResult {
        self.get_mut().save()
    }

    fn save_forced(&mut self) -> FileResult {
        self.get_mut().save_forced()
    }
}

impl<T, FS> HotReload for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    type Ok = ();
    type Error = FileError;

    /// Reload the value from the file system, discarding the unsaved changes.
    ///
    /// The reloaded asset is not dirty: it won't be written back when dropped.
    fn try_hot_reload(&mut self) -> Result<Self::Ok, Self::Error> {
        let mut data = self.get_mut();
        // Work on a copy: data.path must only be changed with force_set_path, to keep the manager in sync.
        let Some(path) = data.path.clone() else {
            return Ok(());
        };

        let (value, new_path) = reload_from_fs::<T, FS>(&path)?;

        if let Some(new_path) = new_path {
            // Lock order: asset, then global
            let mut assets = ASSET.get_mut();
            let manager: &mut AssetsManagerOfType<T, FS> = assets.manager_mut::<T, FS>();
            self.force_set_path(&mut data, Some(new_path), manager)
                .map_err(|e| FileError::new(e).with_path(Some(path)))?;
        }

        data.set_reloaded_value(value);
        Ok(())
    }
}

impl<T, FS> AutoSave for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    type Error = FileError;

    fn try_update_auto_save(&mut self) -> Result<(), Self::Error> {
        let Some(duration) = self.auto_save_duration() else {
            return Ok(());
        };
        self.save_if_unchanged_for(duration)
    }

    /// The duration is not stored per asset: the one of its type (see [`AssetsOfTypeIn`]).
    fn auto_save_duration(&self) -> Option<Duration> {
        AssetsOfTypeIn::<T, FS>::new().auto_save_duration()
    }

    /// The duration is not stored per asset: set it for all the assets of the same type.
    fn set_auto_save_duration(&mut self, duration: Option<Duration>) {
        AssetsOfTypeIn::<T, FS>::new().set_auto_save_duration(duration);
    }
}

impl<T, FS> AssetDyn for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    fn try_hot_reload_dyn(&mut self) -> Result<(), FileError> {
        self.try_hot_reload()
    }

    fn try_auto_save_dyn(&mut self, duration: Duration) -> FileResult {
        self.save_if_unchanged_for(duration)
    }
}

impl<T, FS> FileSystemLoadSave<T, FS> for AssetIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    type Output = Self;

    fn from_path_and_fn<F>(path: Option<PathBuf>, init: F) -> FileResult<Self::Output>
    where
        F: FnOnce(Option<&mut PathBuf>) -> FileResult<T>,
    {
        let Some(path) = path else {
            return Ok(Self::new_unregistered(None, DirtyTime::new(init(None)?, false)));
        };

        let mut path = asset_path::<T, FS, _>(path);

        if let Some(asset) = AssetsOfTypeIn::<T, FS>::loaded_at(&asset_key(&path)) {
            return Ok(asset);
        }

        // Don't hold the assets lock during init, because it can take some time.
        // That way multiple asset can be loaded in parallel (and init can load other assets).
        let value = init(Some(&mut path))?;

        let mut assets = ASSET.get_mut();
        let manager: &mut AssetsManagerOfType<T, FS> = assets.manager_mut::<T, FS>();

        if let Some(asset) = manager.values.get(&asset_key(&path)).and_then(|shared| shared.upgrade()) {
            // The asset was loaded by someone else during init.
            // Keep the existing one (it may already be used/modified) and discard our value.
            // Never lock the asset here (see ASSET lock order).
            drop(assets);
            drop(value);
            return Ok(asset);
        }

        Ok(Self::new_registered(manager, path, DirtyTime::new(value, false)))
    }

    /// If an asset is already loaded at this path, its value is replaced (and marked dirty).
    fn from_path_and_value(path: Option<PathBuf>, value: T) -> Self::Output {
        let Some(path) = path else {
            return Self::new_unregistered(None, DirtyTime::new(value, false));
        };
        let path = asset_path::<T, FS, _>(path);

        let mut assets = ASSET.get_mut();
        let manager: &mut AssetsManagerOfType<T, FS> = assets.manager_mut::<T, FS>();

        match manager.values.get(&asset_key(&path)).and_then(|shared| shared.upgrade()) {
            Some(asset) => {
                // Lock the asset only after releasing the global lock (see ASSET lock order)
                drop(assets);
                *asset.get_mut().value_mut() = value;
                asset
            }
            None => Self::new_registered(manager, path, DirtyTime::new(value, false)),
        }
    }
}

pub struct AssetWeakIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    inner: ArcWeak<RwLock<AssetValue<T, FS>>>,
}

impl<T, FS> AssetWeakIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    /// Constructs a new `AssetWeakIn<T, FS>`, without allocating any memory, technically in the provided
    /// allocator.
    /// Calling [`SharedUpgrade::upgrade`] on the return value always gives [`None`].
    pub const fn new() -> Self {
        Self { inner: ArcWeak::new() }
    }

    /// Return true if it points to this asset.
    pub fn ptr_eq(&self, asset: &AssetIn<T, FS>) -> bool {
        std::ptr::eq(self.inner.as_ptr(), Arc::as_ptr(&asset.inner))
    }

    /// Return a weak pointer of the asset from the path.
    ///
    /// If the asset is not loaded, return `Self::new()` (always return [`None`] when upgrading),
    /// even if an asset with the same path is loaded later.
    pub fn from_path<P: AsRef<Path>>(path: &P) -> Self {
        let key = asset_key(&asset_path::<T, FS, _>(path));

        match ASSET.get().try_manager() {
            Some(manager) => match manager.values.get(&key) {
                Some(shared) => shared.downgrade(),
                None => Self::new(),
            },
            None => Self::new(),
        }
    }

    /*
    pub fn from_path<P: AsRef<Path>>(path: &P) -> Self
    {
        let path = path.as_ref();

        let mut guard = ASSET.get_mut();
        let manager = guard.manager_mut();

        match ASSET.get_mut().manager_mut().values.get(path)
        {
            Some(shared) => shared.downgrade(),
            None =>
            {
                manager.values.insert(path.to_owned(), AssetShared::Weak(()))
            },
        }
    }
    */
}
impl<T, FS> Default for AssetWeakIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    fn default() -> Self {
        Self::new()
    }
}
impl<T, FS> Clone for AssetWeakIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    fn clone(&self) -> Self {
        Self { inner: self.inner.clone() }
    }
}
impl<T, FS> SharedCount for AssetWeakIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    fn strong_count(&self) -> usize {
        self.inner.strong_count()
    }

    fn weak_count(&self) -> usize {
        self.inner.weak_count()
    }
}
impl<T, FS> SharedUpgrade for AssetWeakIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    type Output = AssetIn<T, FS>;

    fn upgrade(&self) -> Option<Self::Output> {
        self.inner.upgrade().map(|inner| AssetIn { inner })
    }
}

impl<T, FS> Debug for AssetWeakIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async + Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self.upgrade() {
            Some(asset) => write!(f, "{:?}", asset),
            None => write!(f, "Asset was dropped"),
        }
    }
}

use std::sync::{Arc, RwLock, RwLockWriteGuard};

use super::*;

/*
pub struct Asset<T, IO>
    where
    IO: FsProvider,
    T: Load + Save + Async
{
    data: FileDataOf<T, IO>
}
*/

// Replaced by a sandbox (see `IoSandbox::data`)
// pub type AssetData<T> = Asset<T, IoData>;

/// A shared value of type `T`, loaded from a file system (the current one by default, see [`Fs`]).
///
/// The same file is always the same asset: loading it again gives the already loaded asset.
///
/// Like an allocator, its file system is stored inside it (see [`FileSystemLoadSave`]).
pub struct Asset<T>
where
    T: Load + Save + Async,
{
    inner: Arc<RwLock<AssetValue<T>>>,
}

#[cfg(feature = "serde")]
impl<T> Serialize for Asset<T>
where
    T: Load + Save + Async + Serialize,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let asset = self.get();
        match &asset.path {
            Some(path) => AssetLocation::Path(portable_path(path, asset.auto_resolve())),
            None => AssetLocation::Value(asset.value()),
        }
        .serialize(serializer)
    }
}

/// Load the asset in the current file system (see [`Fs`]) if a path was serialized, otherwise use the serialized value.
#[cfg(feature = "serde")]
impl<'de, T> Deserialize<'de> for Asset<T>
where
    T: Load + Save + Async + for<'de2> Deserialize<'de2>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let val = AssetLocation::<T, PathBuf>::deserialize(deserializer)?;
        match val {
            AssetLocation::Path(path) => Asset::load(path).map_err(|e| serde::de::Error::custom(e.to_debug())),
            AssetLocation::Value(value) => Ok(Asset::from_value(value)),
        }
    }
}

impl<T> Clone for Asset<T>
where
    T: Load + Save + Async,
{
    fn clone(&self) -> Self {
        Self { inner: self.inner.clone_handle() }
    }
}

/// Cloning it only increment its reference count: the clones are the same asset.
impl<T> CloneHandle for Asset<T>
where
    T: Load + Save + Async,
{
}
impl<T> SharedCount for Asset<T>
where
    T: Load + Save + Async,
{
    fn strong_count(&self) -> usize {
        self.inner.strong_count()
    }

    fn weak_count(&self) -> usize {
        self.inner.weak_count()
    }
}
impl<T> SharedDowngrade for Asset<T>
where
    T: Load + Save + Async,
{
    type Output = AssetWeak<T>;

    fn downgrade(&self) -> Self::Output {
        AssetWeak { inner: self.inner.downgrade() }
    }
}

impl<T> Wrapper for Asset<T>
where
    T: Load + Save + Async,
{
    type Inside = (Option<PathBuf>, T);
}
impl<T> WrapperNew for Asset<T>
where
    T: Load + Save + Async,
{
    fn new_wrapper(value: Self::Inside) -> Self {
        Self::from_path_and_value(value.0, value.1)
    }
}
impl<T> WrapperTryIntoInner for Asset<T>
where
    T: Load + Save + Async,
{
    fn into_inner(self) -> Option<Self::Inside> {
        Some(WrapperIntoInner::into_inner(Arc::into_inner(self.inner)?).into_path_and_value())
    }
}
impl<T> WrapperTryIntoInnerOrClone for Asset<T>
where
    T: Load + Save + Async + Clone,
{
    fn into_inner_or_clone(self) -> Self::Inside {
        match Arc::try_unwrap(self.inner) {
            Ok(guard) => WrapperIntoInner::into_inner(guard).into_path_and_value(),
            Err(inner) => {
                let asset = Self { inner };
                let v = asset.get();
                (v.path.clone(), v.value().clone())
            }
        }
    }
}

impl<T> Debug for Asset<T>
where
    T: Load + Save + Async + Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self.try_get() {
            Ok(v) => write!(f, "{:?}", v.deref()),
            Err(e) => write!(f, "Can't read asset {:?}", e),
        }
    }
}
impl<T> Display for Asset<T>
where
    T: Load + Save + Async + Display,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self.try_get() {
            Ok(v) => write!(f, "{}", v.deref()),
            Err(e) => write!(f, "Can't read asset {:?}", e),
        }
    }
}

impl<T> std::fmt::Write for Asset<T>
where
    T: Load + Save + Async + std::fmt::Write,
{
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.value_mut().write_str(s)
    }
}

impl<T> std::io::Write for Asset<T>
where
    T: Load + Save + Async + std::io::Write,
{
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.value_mut().write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.value_mut().flush()
    }
}

impl<T> Guarded<AssetValue<T>> for Asset<T>
where
    T: Load + Save + Async,
{
    type Guard<'a>
        = <RwLock<AssetValue<T>> as Guarded<AssetValue<T>>>::Guard<'a>
    where
        Self: 'a;
    type Error<'a>
        = <RwLock<AssetValue<T>> as Guarded<AssetValue<T>>>::Error<'a>
    where
        Self: 'a;
    fn try_get<'a>(&'a self) -> Result<Self::Guard<'a>, Self::Error<'a>> {
        self.inner.try_get()
    }
}
impl<T> GuardedMut<AssetValue<T>> for Asset<T>
where
    T: Load + Save + Async,
{
    type GuardMut<'a>
        = <RwLock<AssetValue<T>> as GuardedMut<AssetValue<T>>>::GuardMut<'a>
    where
        Self: 'a;
    type Error<'a>
        = <RwLock<AssetValue<T>> as GuardedMut<AssetValue<T>>>::Error<'a>
    where
        Self: 'a;
    fn try_get_mut<'a>(&'a self) -> Result<Self::GuardMut<'a>, Self::Error<'a>> {
        self.inner.try_get_mut()
    }
}

impl<T> Asset<T>
where
    T: Load + Save + Async,
{
    pub fn value(&self) -> impl Deref<Target = T> {
        hexga_core::utils::DoubleDeref::from(self.get())
    }
    pub fn value_mut(&mut self) -> impl DerefMut<Target = T> {
        hexga_core::utils::DoubleDeref::from(self.get_mut())
    }
}

impl<T> TimeLastChange for Asset<T>
where
    T: Load + Save + Async,
{
    /// When the asset was initialized (loaded / reloaded) or mutated for the last time.
    fn last_change(&self) -> Time {
        self.get().last_change()
    }
}

impl<T> IsDirty for Asset<T>
where
    T: Load + Save + Async,
{
    fn is_dirty(&self) -> bool {
        self.get().is_dirty()
    }
}

impl<T> SetDirty for Asset<T>
where
    T: Load + Save + Async,
{
    fn set_dirty(&mut self, used: bool) -> &mut Self {
        self.get_mut().set_dirty(used);
        self
    }
}

impl<T> GetPath for Asset<T>
where
    T: Load + Save + Async,
{
    /// In its file system (see [`GetFileSystem`]).
    fn get_path(&self) -> Option<PathBuf> {
        let data = self.get();
        Some(portable_path(data.path.as_ref()?, data.auto_resolve()))
    }
}

impl<T> Asset<T>
where
    T: Load + Save + Async,
{
    /// The lifetime of this asset. Set when it is loaded (see [`AssetsOfType::default_lifetime`]).
    ///
    /// An asset without path is not stored by the manager: it is always [`AssetLifetime::ReferenceCounted`].
    pub fn lifetime(&self) -> AssetLifetime {
        // Lock order: asset, then global
        let data = self.get();
        let Some(key) = data.key() else {
            return AssetLifetime::ReferenceCounted;
        };
        ASSET
            .get()
            .try_manager::<T>()
            .and_then(|manager| manager.values.get(&key))
            .filter(|shared| PtrEq::<Self>::ptr_eq(*shared, self))
            .map_or(AssetLifetime::ReferenceCounted, |shared| shared.lifetime())
    }

    /// No effect if the asset has no path (it is not stored by the manager).
    pub fn set_lifetime(&mut self, lifetime: AssetLifetime) {
        // Lock order: asset, then global
        let data = self.get();
        let Some(key) = data.key() else {
            return;
        };
        let mut assets = ASSET.get_mut();
        let manager: &mut AssetsManagerOfType<T> = assets.manager_mut::<T>();
        if let Some(shared) = manager.values.get_mut(&key)
            && PtrEq::<Self>::ptr_eq(&*shared, self)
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
    pub(crate) fn force_set_path(&self, data: &mut RwLockWriteGuard<'_, AssetValue<T>>, path: Option<PathBuf>, manager: &mut AssetsManagerOfType<T>) -> IoResult {
        if data.path == path {
            return Ok(());
        }
        let fs = data.cursor.clone_handle();
        if let Some(path) = &path {
            manager.check_path_not_loaded(&asset_key(&fs, path), self)?;
        }

        // Only remove our own entry. Dropping it never unload the asset (`self` is alive).
        let mut moved = None;
        if let Some(old_key) = data.key() {
            if manager.values.get(&old_key).is_some_and(|shared| shared.ptr_eq(self)) {
                moved = manager.values.remove(&old_key);
            }
        }
        data.path = None;

        if let Some(path) = path {
            let shared = moved.unwrap_or_else(|| manager.new_shared(self));
            // The replaced entry is either ours or a dead weak (checked above): dropping it never unload an asset.
            manager.values.insert(asset_key(&fs, &path), shared);
            data.path = Some(path);
        }
        Ok(())
    }

    fn new_unregistered(path: Option<PathBuf>, value: DirtyTime<T>, fs: CurrentWorkingDirectory) -> Self {
        Self {
            inner: Arc::new(RwLock::new(AssetValue::new(path, value, fs))),
        }
    }

    /// Create a new asset at this asset path (see [`asset_path`]) of the file system and register it in the manager.
    ///
    /// The caller must check that no loaded asset already use this path.
    fn new_registered(manager: &mut AssetsManagerOfType<T>, path: PathBuf, value: DirtyTime<T>, fs: CurrentWorkingDirectory) -> Self {
        let key = asset_key(&fs, &path);
        let asset = Self::new_unregistered(Some(path), value, fs);
        let shared = manager.new_shared(&asset);
        manager.values.insert(key, shared);
        asset
    }

    /// Fail with [`IoErrorKind::AlreadyExists`] if another loaded asset already use this path,
    /// or if another file already exist at this path (whatever its extension when resolving).
    fn set_path_from(&mut self, path: Option<&Path>) -> IoResult {
        let (fs, resolve) = {
            let data = self.get();
            (data.cursor.clone_handle(), data.auto_resolve())
        };
        let path = path.map(|p| asset_path::<T>(&fs, p, resolve)).transpose()?;

        // Lock order: asset, then global
        let mut data: RwLockWriteGuard<'_, AssetValue<T>> = self.get_mut();
        if data.path == path {
            return Ok(());
        }
        let mut assets = ASSET.get_mut();
        let manager: &mut AssetsManagerOfType<T> = assets.manager_mut::<T>();

        if let Some(path) = &path {
            manager.check_path_available(&fs, path, self, data.path.as_deref(), resolve)?;
        }
        self.force_set_path(&mut data, path, manager)?;
        data.mark_dirty();
        Ok(())
    }

    /// Fail with [`IoErrorKind::AlreadyExists`] if another loaded asset already use the destination,
    /// or if another file already exist at the destination (whatever its extension when resolving).
    /// In that case nothing is changed (including the file system).
    fn rename_path_from(&mut self, to: &Path) -> IoResult {
        let (fs, resolve) = {
            let data = self.get();
            (data.cursor.clone_handle(), data.auto_resolve())
        };
        let dest = asset_path::<T>(&fs, to, resolve)?;

        // Lock order: asset, then global
        let mut data = self.get_mut();
        if data.path.as_ref() == Some(&dest) {
            return Ok(());
        }
        let mut assets = ASSET.get_mut();
        let manager: &mut AssetsManagerOfType<T> = assets.manager_mut::<T>();

        // Check before touching the file system: the rename would overwrite the existing file.
        manager.check_path_available(&fs, &dest, self, data.path.as_deref(), resolve)?;

        // If the rename fail, nothing is changed
        if let Some(path) = data.path.clone() {
            fs.move_to_at(&path, &dest)?;
        }
        self.force_set_path(&mut data, Some(dest), manager)?;
        data.mark_dirty();
        Ok(())
    }

    /// The path, file system and resolve of the asset, if it has a path.
    fn location(&self) -> Option<(PathBuf, CurrentWorkingDirectory, bool)> {
        let data = self.get();
        let path = data.path.clone()?;
        Some((path, data.cursor.clone_handle(), data.auto_resolve()))
    }
}

/// The paths are in the file system of the asset (checked by its sandbox, see [`FsCwd`]).
///
/// Fail with [`IoErrorKind::AlreadyExists`] if another loaded asset already use this path,
/// or if another file already exist at this path (whatever its extension).
/// In that case nothing is changed (including the file system).
impl<T> SetPath for Asset<T>
where
    T: Load + Save + Async,
{
    fn set_path<P: AsRef<Path>>(&mut self, path: Option<P>) -> IoResult {
        self.set_path_from(path.as_ref().map(|p| p.as_ref()))
    }

    fn rename_path<P: AsRef<Path>>(&mut self, to: P) -> IoResult {
        self.rename_path_from(to.as_ref())
    }
}

impl<T> Saveable for Asset<T>
where
    T: Load + Save + Async,
{
    fn save(&mut self) -> FileResult {
        self.get_mut().save()
    }

    fn save_forced(&mut self) -> FileResult {
        self.get_mut().save_forced()
    }
}

impl<T> HotReload for Asset<T>
where
    T: Load + Save + Async,
{
    type Ok = ();
    type Error = FileError;

    /// Reload the value from the file system, discarding the unsaved changes.
    ///
    /// The reloaded asset is not dirty: it won't be written back when dropped.
    fn try_hot_reload(&mut self) -> Result<Self::Ok, Self::Error> {
        let Some((path, fs, resolve)) = self.location() else {
            return Ok(());
        };
        // Loaded without locking the asset: what it contains can use it
        let (value, new_path) = reload_value::<T>(&fs, &path, resolve)?;

        let mut data = self.get_mut();
        if data.path.as_ref() != Some(&path) || data.cursor != fs {
            return Err(FileError::new(moved_during_the_load()).with_path(Some(path)));
        }
        if let Some(new_path) = new_path {
            // Lock order: asset, then global
            let mut assets = ASSET.get_mut();
            let manager: &mut AssetsManagerOfType<T> = assets.manager_mut::<T>();
            self.force_set_path(&mut data, Some(new_path), manager)
                .map_err(|e| FileError::new(e).with_path(Some(path)))?;
        }

        data.set_reloaded_value(value);
        Ok(())
    }
}

impl<T> PtrEq for Asset<T>
where
    T: Load + Save + Async,
{
    /// Return true if both are the same asset.
    fn ptr_eq(&self, other: &Self) -> bool {
        self.inner.ptr_eq(&other.inner)
    }
}

/// Equal if it is the same asset (see [`PtrEq`]), not if the values are equal: it never reads the values.
impl<T> PartialEq for Asset<T>
where
    T: Load + Save + Async,
{
    fn eq(&self, other: &Self) -> bool {
        PtrEq::<Self>::ptr_eq(self, other)
    }
}
impl<T> Eq for Asset<T> where T: Load + Save + Async {}

/// Compare the values (read-locked), unlike [`PartialEq`] that only compares the identity.
///
/// The same asset is always equal to itself, without locking it twice.
impl<T> PartialOrd for Asset<T>
where
    T: Load + Save + Async + PartialOrd,
{
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        if PtrEq::<Self>::ptr_eq(self, other) {
            return Some(std::cmp::Ordering::Equal);
        }
        self.value().partial_cmp(&*other.value())
    }
}

/// Compare the values (read-locked), unlike [`PartialEq`] that only compares the identity: two different assets
/// with equal values are [`Ordering::Equal`](std::cmp::Ordering::Equal) but not `==`.
impl<T> Ord for Asset<T>
where
    T: Load + Save + Async + Ord,
{
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if PtrEq::<Self>::ptr_eq(self, other) {
            return std::cmp::Ordering::Equal;
        }
        self.value().cmp(&*other.value())
    }
}

/// Hash the value (read-locked).
impl<T> std::hash::Hash for Asset<T>
where
    T: Load + Save + Async + std::hash::Hash,
{
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.value().hash(state);
    }
}

impl<T> PtrEq for AssetWeak<T>
where
    T: Load + Save + Async,
{
    /// Return true if both point to the same asset.
    fn ptr_eq(&self, other: &Self) -> bool {
        self.inner.ptr_eq(&other.inner)
    }
}

impl<T> PtrEq<Asset<T>> for AssetWeak<T>
where
    T: Load + Save + Async,
{
    /// Return true if it points to this asset.
    fn ptr_eq(&self, asset: &Asset<T>) -> bool {
        // Not the inherent `Weak::ptr_eq`: compared to the strong pointer
        PtrEq::<Arc<_>>::ptr_eq(&self.inner, &asset.inner)
    }
}

impl<T> GetFsCwd for Asset<T>
where
    T: Load + Save + Async,
{
    /// The file system of the asset: part of its identity.
    fn current_fs_cwd(&self) -> CurrentWorkingDirectory {
        self.get().cursor.clone_handle()
    }
}

impl<T> SetFsCwd for Asset<T>
where
    T: Load + Save + Async,
{
    /// Also fail if another loaded asset already use this path in `fs`.
    fn set_current_fs_cwd(&mut self, fs: CurrentWorkingDirectory) -> Result<(), (CurrentWorkingDirectory, FileError)> {
        if self.get().cursor == fs {
            return Ok(());
        }
        let Some((path, old_fs, resolve)) = self.location() else {
            self.get_mut().cursor = fs;
            return Ok(());
        };
        // Loaded without locking the asset: what it contains can use it
        let (value, new_path) = match reload_value::<T>(&fs, &path, resolve) {
            Ok(loaded) => loaded,
            Err(e) => return Err((fs, e)),
        };
        let new_path = new_path.unwrap_or_else(|| path.clone());

        let mut data = self.get_mut();
        if data.path.as_ref() != Some(&path) || data.cursor != old_fs {
            return Err((fs, FileError::new(moved_during_the_load()).with_path(Some(path))));
        }
        // Lock order: asset, then global
        let mut assets = ASSET.get_mut();
        let manager: &mut AssetsManagerOfType<T> = assets.manager_mut::<T>();
        let new_key = asset_key(&fs, &new_path);
        if let Err(e) = manager.check_path_not_loaded(&new_key, self) {
            return Err((fs, FileError::new(e).with_path(Some(new_path))));
        }
        // Don't lose the unsaved changes
        if let Err(e) = data.save() {
            return Err((fs, e));
        }

        // Only move our own entry. Dropping it never unload the asset (`self` is alive).
        let old_key = data.key().unwrap();
        let moved = match manager.values.get(&old_key).is_some_and(|shared| shared.ptr_eq(self)) {
            true => manager.values.remove(&old_key),
            false => None,
        };
        let shared = moved.unwrap_or_else(|| manager.new_shared(self));
        // The replaced entry is a dead weak (checked above): dropping it never unload an asset.
        manager.values.insert(new_key, shared);

        data.cursor = fs;
        data.path = Some(new_path);
        data.set_reloaded_value(value);
        Ok(())
    }
}

impl<T> AutoSave for Asset<T>
where
    T: Load + Save + Async,
{
    type Error = FileError;

    fn try_update_auto_save(&mut self) -> Result<(), Self::Error> {
        let Some(duration) = self.auto_save_duration() else {
            return Ok(());
        };
        self.save_if_unchanged_for(duration)
    }

    /// The duration is not stored per asset: the one of its type (see [`AssetsOfType`]).
    fn auto_save_duration(&self) -> Option<Duration> {
        ASSET.get().auto_save_duration_of::<T>()
    }

    /// The duration is not stored per asset: set it for all the assets of the same type.
    fn set_auto_save_duration(&mut self, duration: Option<Duration>) {
        ASSET.get_mut().manager_mut::<T>().auto_save_duration = duration;
    }
}

impl<T> GetAutoResolve for Asset<T>
where
    T: Load + Save + Async,
{
    /// Resolve its paths? Its own value, otherwise the one of its type (see [`AssetsOfType`]).
    fn auto_resolve(&self) -> bool {
        self.get().auto_resolve()
    }
}

impl<T> SetAutoResolve for Asset<T>
where
    T: Load + Save + Async,
{
    /// Only for this asset. `None`: use the one of its type (see [`AssetsOfType`]).
    fn set_auto_resolve(&mut self, resolve: Option<bool>) {
        self.get_mut().auto_resolve = resolve;
    }
}

impl<T> AssetDyn for Asset<T>
where
    T: Load + Save + Async,
{
    fn try_hot_reload_dyn(&mut self) -> Result<(), FileError> {
        self.try_hot_reload()
    }

    fn try_auto_save_dyn(&mut self, duration: Duration) -> FileResult {
        self.save_if_unchanged_for(duration)
    }

    fn info_dyn(&self) -> AssetInfo {
        let asset = self.get();
        let file_size = asset.path.as_ref().and_then(|path| asset.cursor.metadata(path).ok()).map(|metadata| metadata.len());
        AssetInfo {
            type_name: std::any::type_name::<T>(),
            path: asset.path.clone(),
            file_size,
            loaded: asset.loaded,
            // Without the one of this function.
            handles: self.strong_count().saturating_sub(1),
            lifetime: self.lifetime(),
        }
    }
}

impl<T> FileSystemLoadSave<T> for Asset<T>
where
    T: Load + Save + Async,
{
    type Output = Self;

    /// If an asset is already loaded at this path, it is returned (`init` is not called).
    fn from_path_and_fn<F>(path: Option<PathBuf>, init: F) -> FileResult<Self::Output>
    where
        F: FnOnce(IoInit<'_>) -> FileResult<T>,
    {
        let fs = Fs.current();
        let Some(path) = path else {
            let value = init(IoInit { fs: &fs, path: None })?;
            return Ok(Self::new_unregistered(None, DirtyTime::new(value, false), fs));
        };

        let resolve = ASSET.get().auto_resolve_of::<T>();
        let mut path = io_at_path(asset_path::<T>(&fs, &path, resolve), &path)?;

        if let Some(asset) = AssetsOfType::<T>::loaded_at(&asset_key(&fs, &path)) {
            return Ok(asset);
        }

        // Don't hold the assets lock during init, because it can take some time.
        // That way multiple asset can be loaded in parallel (and init can load other assets).
        let value = init(IoInit { fs: &fs, path: Some(&mut path) })?;
        let key = asset_key(&fs, &path);

        let mut assets = ASSET.get_mut();
        let manager: &mut AssetsManagerOfType<T> = assets.manager_mut::<T>();

        if let Some(asset) = manager.values.get(&key).and_then(|shared| shared.upgrade()) {
            // The asset was loaded by someone else during init.
            // Keep the existing one (it may already be used/modified) and discard our value.
            // Never lock the asset here (see ASSET lock order).
            drop(assets);
            drop(value);
            return Ok(asset);
        }

        Ok(Self::new_registered(manager, path, DirtyTime::new(value, false), fs))
    }

    /// If an asset is already loaded at this path, its value is replaced (and marked dirty).
    fn try_from_path_and_value(path: Option<PathBuf>, value: T) -> FileResult<Self::Output> {
        let fs = Fs.current();
        let Some(path) = path else {
            return Ok(Self::new_unregistered(None, DirtyTime::new(value, false), fs));
        };
        let resolve = ASSET.get().auto_resolve_of::<T>();
        let path = io_at_path(asset_path::<T>(&fs, &path, resolve), &path)?;
        let key = asset_key(&fs, &path);

        let mut assets = ASSET.get_mut();
        let manager: &mut AssetsManagerOfType<T> = assets.manager_mut::<T>();

        match manager.values.get(&key).and_then(|shared| shared.upgrade()) {
            Some(asset) => {
                // Lock the asset only after releasing the global lock (see ASSET lock order)
                drop(assets);
                *asset.get_mut().value_mut() = value;
                Ok(asset)
            }
            None => Ok(Self::new_registered(manager, path, DirtyTime::new(value, false), fs)),
        }
    }
}

pub struct AssetWeak<T>
where
    T: Load + Save + Async,
{
    inner: ArcWeak<RwLock<AssetValue<T>>>,
}

impl<T> AssetWeak<T>
where
    T: Load + Save + Async,
{
    /// Constructs a new `AssetWeak<T>`, without allocating any memory, technically in the provided
    /// allocator.
    /// Calling [`SharedUpgrade::upgrade`] on the return value always gives [`None`].
    pub const fn new() -> Self {
        Self { inner: ArcWeak::new() }
    }

    /// See [`Self::from_path`], in this file system.
    pub fn from_path_in<P: AsRef<Path>>(path: P, fs: CurrentWorkingDirectory) -> Self {
        Fs.scope_fn_with(fs, |_| Self::from_path(path))
    }

    /// Return a weak pointer of the asset from the path, in the current file system (see [`Fs`]).
    ///
    /// If the asset is not loaded (or the path is outside of the sandbox), return `Self::new()` (always return [`None`] when upgrading),
    /// even if an asset with the same path is loaded later.
    pub fn from_path<P: AsRef<Path>>(path: P) -> Self {
        let fs = Fs.current();
        let resolve = ASSET.get().auto_resolve_of::<T>();
        let Ok(path) = asset_path::<T>(&fs, path.as_ref(), resolve) else {
            return Self::new();
        };
        let key = asset_key(&fs, &path);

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
impl<T> Default for AssetWeak<T>
where
    T: Load + Save + Async,
{
    fn default() -> Self {
        Self::new()
    }
}
impl<T> Clone for AssetWeak<T>
where
    T: Load + Save + Async,
{
    fn clone(&self) -> Self {
        Self { inner: self.inner.clone_handle() }
    }
}

/// Cloning it only increment its weak reference count.
impl<T> CloneHandle for AssetWeak<T>
where
    T: Load + Save + Async,
{
}
impl<T> SharedCount for AssetWeak<T>
where
    T: Load + Save + Async,
{
    fn strong_count(&self) -> usize {
        self.inner.strong_count()
    }

    fn weak_count(&self) -> usize {
        self.inner.weak_count()
    }
}
impl<T> SharedUpgrade for AssetWeak<T>
where
    T: Load + Save + Async,
{
    type Output = Asset<T>;

    fn upgrade(&self) -> Option<Self::Output> {
        self.inner.upgrade().map(|inner| Asset { inner })
    }
}

impl<T> Debug for AssetWeak<T>
where
    T: Load + Save + Async + Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self.upgrade() {
            Some(asset) => write!(f, "{:?}", asset),
            None => write!(f, "Asset was dropped"),
        }
    }
}

/// Make an [`Asset`] from a value (see [`FileSystemLoadSave::from_path_and_value_in`]).
pub trait ToAsset: Load + Save + Async {
    /// In the current file system (see [`Fs`]).
    fn to_asset(self, path: impl Into<Option<PathBuf>>) -> Asset<Self> {
        Asset::from_path_and_value(path.into(), self)
    }
    /// See [`Self::to_asset`], in this file system.
    fn to_asset_in(self, path: impl Into<Option<PathBuf>>, fs: CurrentWorkingDirectory) -> Asset<Self> {
        Fs.scope_fn_with(fs, |_| self.to_asset(path))
    }
}
impl<T> ToAsset for T where T: Load + Save + Async {}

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

/// A shared value of type `T`, loaded from the file system `FS` (the global one by default).
///
/// The same file is always the same asset: loading it again gives the already loaded asset.
///
/// Like an allocator, its file system is stored inside it (see [`FileSystemLoadSave`]).
pub struct Asset<T, FS = Io>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    inner: Arc<RwLock<AssetValue<T, FS>>>,
}

#[cfg(feature = "serde")]
impl<T, FS> Serialize for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async + Serialize,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let asset = self.get();
        match &asset.path {
            Some(path) => {
                let path = asset.sandbox.path_from_root_unsandboxed(&mut asset.fs.clone_handle(), path);
                AssetLocation::Path(portable_path(&path, asset.auto_resolve()))
            }
            None => AssetLocation::Value(asset.value()),
        }
        .serialize(serializer)
    }
}

/// Load the asset in a new file system (see [`Default`]) if a path was serialized, otherwise use the serialized value.
#[cfg(feature = "serde")]
impl<'de, T, FS> Deserialize<'de> for Asset<T, FS>
where
    FS: FileSystem + Default,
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

impl<T, FS> Clone for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    fn clone(&self) -> Self {
        Self { inner: self.inner.clone_handle() }
    }
}

/// Cloning it only increment its reference count: the clones are the same asset.
impl<T, FS> Handle for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
}
impl<T, FS> SharedCount for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    fn strong_count(&self) -> usize {
        self.inner.strong_count()
    }

    fn weak_count(&self) -> usize {
        self.inner.weak_count()
    }
}
impl<T, FS> SharedDowngrade for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    type Ouput = AssetWeak<T, FS>;

    fn downgrade(&self) -> Self::Ouput {
        AssetWeak { inner: self.inner.downgrade() }
    }
}

impl<T, FS> Wrapper for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    type Inside = (Option<PathBuf>, T);
}
impl<T, FS> WrapperNew for Asset<T, FS>
where
    FS: FileSystem + Default,
    T: Load + Save + Async,
{
    fn new_wrapper(value: Self::Inside) -> Self {
        Self::from_path_and_value(value.0, value.1)
    }
}
impl<T, FS> WrapperTryIntoInner for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    fn into_inner(self) -> Option<Self::Inside> {
        Some(WrapperIntoInner::into_inner(Arc::into_inner(self.inner)?).into_path_and_value())
    }
}
impl<T, FS> WrapperTryIntoInnerOrClone for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async + Clone,
{
    fn into_inner_or_clone(self) -> Self::Inside {
        match Arc::try_unwrap(self.inner) {
            Ok(guard) => WrapperIntoInner::into_inner(guard).into_path_and_value(),
            Err(inner) => {
                let asset = Self { inner };
                let v = asset.get();
                (v.path_with_extension(), v.value().clone())
            }
        }
    }
}

impl<T, FS> Debug for Asset<T, FS>
where
    FS: FileSystem + Debug,
    T: Load + Save + Async + Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self.try_get() {
            Ok(v) => write!(f, "{:?}", v.deref()),
            Err(e) => write!(f, "Can't read asset {:?}", e),
        }
    }
}
impl<T, FS> Display for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async + Display,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self.try_get() {
            Ok(v) => write!(f, "{}", v.deref()),
            Err(e) => write!(f, "Can't read asset {:?}", e),
        }
    }
}

impl<T, FS> std::fmt::Write for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async + std::fmt::Write,
{
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.value_mut().write_str(s)
    }
}

impl<T, FS> std::io::Write for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async + std::io::Write,
{
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.value_mut().write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.value_mut().flush()
    }
}

impl<T, FS> Guarded<AssetValue<T, FS>> for Asset<T, FS>
where
    FS: FileSystem,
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
impl<T, FS> GuardedMut<AssetValue<T, FS>> for Asset<T, FS>
where
    FS: FileSystem,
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

impl<T, FS> Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    pub fn value(&self) -> impl Deref<Target = T> {
        hexga_core::utils::DoubleDeref::from(self.get())
    }
    pub fn value_mut(&mut self) -> impl DerefMut<Target = T> {
        hexga_core::utils::DoubleDeref::from(self.get_mut())
    }
}

impl<T, FS> TimeLastChange for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    /// When the asset was initialized (loaded / reloaded) or mutated for the last time.
    fn last_time_change(&self) -> Time {
        self.get().last_time_change()
    }
}

impl<T, FS> IsDirty for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    fn is_dirty(&self) -> bool {
        self.get().is_dirty()
    }
}

impl<T, FS> SetDirty for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    fn set_dirty(&mut self, used: bool) -> &mut Self {
        self.get_mut().set_dirty(used);
        self
    }
}

impl<T, FS> GetPath for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    /// Relative to the home of its sandbox (see [`IoSandbox`]).
    fn get_path(&self) -> Option<PathBuf> {
        let data = self.get();
        let path = data.path.as_ref()?;
        Some(portable_path(&data.sandbox.path_from_root_unsandboxed(&mut data.fs.clone_handle(), path), data.auto_resolve()))
    }
}

impl<T, FS> GetPathRoot for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    /// Relative to the root of its sandbox (see [`IoSandbox`]).
    fn get_path_root(&self) -> Option<PathBuf> {
        let data = self.get();
        let path = data.path.as_ref()?;
        Some(portable_path(&data.sandbox.path_root_from_root_unsandboxed(&mut data.fs.clone_handle(), path), data.auto_resolve()))
    }
}

impl<T, FS> GetPathRootUnsandboxed for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    /// Relative to the root of its file system, without sandbox (see [`IoSandbox`]).
    fn get_path_root_unsandboxed(&self) -> Option<PathBuf> {
        self.get().path.clone()
    }
}

impl<T, FS> Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    /// The path (see [`GetPath`]), relative to the home of another sandbox.
    pub fn get_path_in<S>(&self, sandbox: &IoSandboxOf<S>) -> Option<PathBuf>
    where
        S: Deref<Target = Path>,
    {
        let data = self.get();
        let path = data.path.as_ref()?;
        Some(portable_path(&sandbox.path_from_root_unsandboxed(&mut data.fs.clone_handle(), path), data.auto_resolve()))
    }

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
            .try_manager::<T, FS>()
            .and_then(|manager| manager.values.get(&key))
            .filter(|shared| PtrEq::<Self>::ptr_eq(*shared, self))
            .map_or(AssetLifetime::ReferenceCounted, |shared| shared.lifetime())
    }

    /// No effect if the asset has no path (it is not stored by the manager).
    pub fn set_lifetime(&self, lifetime: AssetLifetime) {
        // Lock order: asset, then global
        let data = self.get();
        let Some(key) = data.key() else {
            return;
        };
        let mut assets = ASSET.get_mut();
        let manager: &mut AssetsManagerOfType<T, FS> = assets.manager_mut::<T, FS>();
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
    pub(crate) fn force_set_path(&self, data: &mut RwLockWriteGuard<'_, AssetValue<T, FS>>, path: Option<PathBuf>, manager: &mut AssetsManagerOfType<T, FS>) -> IoResult {
        if data.path == path {
            return Ok(());
        }
        let fs = data.fs.clone_handle();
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

    fn new_unregistered(path: Option<PathBuf>, value: DirtyTime<T>, sandbox: IoSandboxInternedPath, fs: FS) -> Self {
        Self {
            inner: Arc::new(RwLock::new(AssetValue::new(path, value, sandbox, fs))),
        }
    }

    /// Create a new asset at this asset path (see [`asset_path`]) of the sandbox and register it in the manager.
    ///
    /// The caller must check that no loaded asset already use this path.
    fn new_registered(manager: &mut AssetsManagerOfType<T, FS>, path: PathBuf, value: DirtyTime<T>, sandbox: IoSandboxInternedPath, fs: FS) -> Self {
        let key = asset_key(&fs, &path);
        let asset = Self::new_unregistered(Some(path), value, sandbox, fs);
        let shared = manager.new_shared(&asset);
        manager.values.insert(key, shared);
        asset
    }

    /// Fail with [`IoErrorKind::AlreadyExists`] if another loaded asset already use this path,
    /// or if another file already exist at this path (whatever its extension when resolving).
    fn set_path_from(&mut self, path: Option<&Path>, from: PathFrom) -> IoResult {
        let (sandbox, mut fs, resolve) = {
            let data = self.get();
            (data.sandbox.clone_handle(), data.fs.clone_handle(), data.auto_resolve())
        };
        let path = path.map(|p| asset_path::<T, FS, _>(&mut fs, &sandbox, p, from, resolve)).transpose()?;

        // Lock order: asset, then global
        let mut data: RwLockWriteGuard<'_, AssetValue<T, FS>> = self.get_mut();
        if data.path == path {
            return Ok(());
        }
        let mut assets = ASSET.get_mut();
        let manager: &mut AssetsManagerOfType<T, FS> = assets.manager_mut::<T, FS>();

        if let Some(path) = &path {
            manager.check_path_available(&mut fs, path, self, data.path.as_deref(), resolve)?;
        }
        self.force_set_path(&mut data, path, manager)?;
        data.mark_dirty();
        Ok(())
    }

    /// Fail with [`IoErrorKind::AlreadyExists`] if another loaded asset already use the destination,
    /// or if another file already exist at the destination (whatever its extension when resolving).
    /// In that case nothing is changed (including the file system).
    fn rename_path_from(&mut self, to: &Path, from: PathFrom) -> IoResult {
        let (sandbox, mut fs, resolve) = {
            let data = self.get();
            (data.sandbox.clone_handle(), data.fs.clone_handle(), data.auto_resolve())
        };
        let dest = asset_path::<T, FS, _>(&mut fs, &sandbox, to, from, resolve)?;

        // Lock order: asset, then global
        let mut data = self.get_mut();
        if data.path.as_ref() == Some(&dest) {
            return Ok(());
        }
        let mut assets = ASSET.get_mut();
        let manager: &mut AssetsManagerOfType<T, FS> = assets.manager_mut::<T, FS>();

        // Check before touching the file system: the rename would overwrite the existing file.
        manager.check_path_available(&mut fs, &dest, self, data.path.as_deref(), resolve)?;

        let renamed = match data.path.clone() {
            Some(path) => sandboxed_rename(&mut fs, &data.sandbox, &path, &dest),
            None => Ok(()),
        };
        // Even if the rename failed, the asset now use the destination (it will be saved there).
        self.force_set_path(&mut data, Some(dest), manager)?;
        data.mark_dirty();
        renamed
    }
}

/// The paths are checked by the sandbox of the asset (see [`IoSandbox`]).
///
/// Fail with [`IoErrorKind::AlreadyExists`] if another loaded asset already use this path,
/// or if another file already exist at this path (whatever its extension).
/// In that case nothing is changed (including the file system).
impl<T, FS> SetPath for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    fn set_path<P: AsRef<Path>>(&mut self, path: Option<P>) -> IoResult {
        self.set_path_from(path.as_ref().map(|p| p.as_ref()), PathFrom::Home)
    }

    fn rename_path<P: AsRef<Path>>(&mut self, to: P) -> IoResult {
        self.rename_path_from(to.as_ref(), PathFrom::Home)
    }
}
/// See [`SetPath`].
impl<T, FS> SetPathRoot for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    fn set_path_root<P: AsRef<Path>>(&mut self, path: Option<P>) -> IoResult {
        self.set_path_from(path.as_ref().map(|p| p.as_ref()), PathFrom::Root)
    }

    fn rename_path_root<P: AsRef<Path>>(&mut self, to: P) -> IoResult {
        self.rename_path_from(to.as_ref(), PathFrom::Root)
    }
}
/// See [`SetPath`].
impl<T, FS> SetPathRootUnsandboxed for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    fn set_path_root_unsandboxed<P: AsRef<Path>>(&mut self, path: Option<P>) -> IoResult {
        self.set_path_from(path.as_ref().map(|p| p.as_ref()), PathFrom::RootUnsandboxed)
    }

    fn rename_path_root_unsandboxed<P: AsRef<Path>>(&mut self, to: P) -> IoResult {
        self.rename_path_from(to.as_ref(), PathFrom::RootUnsandboxed)
    }
}

impl<T, FS> Saveable for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    fn save(&mut self) -> FileResult {
        self.get_mut().save()
    }

    fn save_forced(&mut self) -> FileResult {
        self.get_mut().save_forced()
    }
}

impl<T, FS> HotReload for Asset<T, FS>
where
    FS: FileSystem,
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

        let mut fs = data.fs.clone_handle();
        let resolve = data.auto_resolve();
        let (value, new_path) = sandboxed_reload::<T, FS>(&mut fs, &data.sandbox, &path, resolve)?;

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

impl<T, FS> GetSandbox for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    /// The sandbox the asset was created with.
    ///
    /// The same file loaded from two sandboxes is the same asset: it keep the sandbox of the first load.
    fn sandbox(&self) -> IoSandboxInternedPath {
        self.get().sandbox.clone_handle()
    }
}

impl<T, FS> PtrEq for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    /// Return true if both are the same asset.
    fn ptr_eq(&self, other: &Self) -> bool {
        self.inner.ptr_eq(&other.inner)
    }
}

impl<T, FS> PtrEq for AssetWeak<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    /// Return true if both point to the same asset.
    fn ptr_eq(&self, other: &Self) -> bool {
        self.inner.ptr_eq(&other.inner)
    }
}

impl<T, FS> PtrEq<Asset<T, FS>> for AssetWeak<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    /// Return true if it points to this asset.
    fn ptr_eq(&self, asset: &Asset<T, FS>) -> bool {
        // Not the inherent `Weak::ptr_eq`: compared to the strong pointer
        PtrEq::<Arc<_>>::ptr_eq(&self.inner, &asset.inner)
    }
}

impl<T, FS> GetFileSystem for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    type FileSystem = FS;

    /// The file system of the asset: part of its identity.
    fn fs(&self) -> FS {
        self.get().fs.clone_handle()
    }
}

impl<T, FS> SetFileSystem for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    type FileSystem = FS;

    /// Also fail if another loaded asset already use this path in `fs`.
    fn set_fs(&mut self, mut fs: FS) -> Result<(), FS> {
        let mut data = self.get_mut();
        if data.fs == fs {
            return Ok(());
        }
        // Work on a copy: data.path must stay in sync with the manager.
        let Some(path) = data.path.clone() else {
            data.fs = fs;
            return Ok(());
        };

        let resolve = data.auto_resolve();
        let Ok((value, new_path)) = sandboxed_reload::<T, FS>(&mut fs, &data.sandbox, &path, resolve) else {
            return Err(fs);
        };
        let new_path = new_path.unwrap_or(path);

        // Lock order: asset, then global
        let mut assets = ASSET.get_mut();
        let manager: &mut AssetsManagerOfType<T, FS> = assets.manager_mut::<T, FS>();
        let new_key = asset_key(&fs, &new_path);
        if manager.check_path_not_loaded(&new_key, self).is_err() {
            return Err(fs);
        }
        // Don't lose the unsaved changes
        if data.save().is_err() {
            return Err(fs);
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

        data.fs = fs;
        data.path = Some(new_path);
        data.set_reloaded_value(value);
        Ok(())
    }
}

impl<T, FS> AutoSave for Asset<T, FS>
where
    FS: FileSystem,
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
        ASSET.get().auto_save_duration_of::<T, FS>()
    }

    /// The duration is not stored per asset: set it for all the assets of the same type.
    fn set_auto_save_duration(&mut self, duration: Option<Duration>) {
        ASSET.get_mut().manager_mut::<T, FS>().auto_save_duration = duration;
    }
}

impl<T, FS> GetAutoResolve for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    /// Resolve its paths? Its own value, otherwise the one of its type (see [`AssetsOfType`]).
    fn auto_resolve(&self) -> bool {
        self.get().auto_resolve()
    }
}

impl<T, FS> SetAutoResolve for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    /// Only for this asset. `None`: use the one of its type (see [`AssetsOfType`]).
    fn set_auto_resolve(&mut self, resolve: Option<bool>) {
        self.get_mut().auto_resolve = resolve;
    }
}

impl<T, FS> AssetDyn for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    fn try_hot_reload_dyn(&mut self) -> Result<(), FileError> {
        self.try_hot_reload()
    }

    fn try_auto_save_dyn(&mut self, duration: Duration) -> FileResult {
        self.save_if_unchanged_for(duration)
    }
}

impl<T, FS> FileSystemLoadSave<T, FS> for Asset<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    type Output = Self;

    /// If an asset is already loaded at this path, it is returned (`init` is not called).
    fn from_path_and_fn_in_fs<F>(path: Option<PathBuf>, init: F, mut fs: FS) -> FileResult<Self::Output>
    where
        F: FnOnce(&mut FS, Option<&mut PathBuf>) -> FileResult<T>,
    {
        let sandbox = IoSandbox::current();
        let Some(path) = path else {
            let value = init(&mut fs, None)?;
            return Ok(Self::new_unregistered(None, DirtyTime::new(value, false), sandbox, fs));
        };

        let resolve = ASSET.get().auto_resolve_of::<T, FS>();
        let mut path = io_at_path(asset_path::<T, FS, _>(&mut fs, &sandbox, &path, PathFrom::Home, resolve), &path)?;

        if let Some(asset) = AssetsOfType::<T, FS>::loaded_at(&asset_key(&fs, &path)) {
            return Ok(asset);
        }

        // Don't hold the assets lock during init, because it can take some time.
        // That way multiple asset can be loaded in parallel (and init can load other assets).
        let value = init(&mut fs, Some(&mut path))?;
        let key = asset_key(&fs, &path);

        let mut assets = ASSET.get_mut();
        let manager: &mut AssetsManagerOfType<T, FS> = assets.manager_mut::<T, FS>();

        if let Some(asset) = manager.values.get(&key).and_then(|shared| shared.upgrade()) {
            // The asset was loaded by someone else during init.
            // Keep the existing one (it may already be used/modified) and discard our value.
            // Never lock the asset here (see ASSET lock order).
            drop(assets);
            drop(value);
            return Ok(asset);
        }

        Ok(Self::new_registered(manager, path, DirtyTime::new(value, false), sandbox, fs))
    }

    /// If an asset is already loaded at this path, its value is replaced (and marked dirty).
    fn try_from_path_and_value_in_fs(path: Option<PathBuf>, value: T, mut fs: FS) -> FileResult<Self::Output> {
        let sandbox = IoSandbox::current();
        let Some(path) = path else {
            return Ok(Self::new_unregistered(None, DirtyTime::new(value, false), sandbox, fs));
        };
        let resolve = ASSET.get().auto_resolve_of::<T, FS>();
        let path = io_at_path(asset_path::<T, FS, _>(&mut fs, &sandbox, &path, PathFrom::Home, resolve), &path)?;
        let key = asset_key(&fs, &path);

        let mut assets = ASSET.get_mut();
        let manager: &mut AssetsManagerOfType<T, FS> = assets.manager_mut::<T, FS>();

        match manager.values.get(&key).and_then(|shared| shared.upgrade()) {
            Some(asset) => {
                // Lock the asset only after releasing the global lock (see ASSET lock order)
                drop(assets);
                *asset.get_mut().value_mut() = value;
                Ok(asset)
            }
            None => Ok(Self::new_registered(manager, path, DirtyTime::new(value, false), sandbox, fs)),
        }
    }
}

pub struct AssetWeak<T, FS = Io>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    inner: ArcWeak<RwLock<AssetValue<T, FS>>>,
}

impl<T, FS> AssetWeak<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    /// Constructs a new `AssetWeak<T, FS>`, without allocating any memory, technically in the provided
    /// allocator.
    /// Calling [`SharedUpgrade::upgrade`] on the return value always gives [`None`].
    pub const fn new() -> Self {
        Self { inner: ArcWeak::new() }
    }

    /// See [`Self::from_path_in_fs`], with a new file system (see [`Default`]).
    pub fn from_path<P: AsRef<Path>>(path: &P) -> Self
    where
        FS: Default,
    {
        Self::from_path_in_fs(path, FS::default())
    }

    /// Return a weak pointer of the asset from the path, in this file system,
    /// resolved in the current sandbox (see [`IoSandbox::current`]).
    ///
    /// If the asset is not loaded (or the path is outside of the sandbox), return `Self::new()` (always return [`None`] when upgrading),
    /// even if an asset with the same path is loaded later.
    pub fn from_path_in_fs<P: AsRef<Path>>(path: &P, mut fs: FS) -> Self {
        let resolve = ASSET.get().auto_resolve_of::<T, FS>();
        let Ok(path) = asset_path::<T, FS, _>(&mut fs, &IoSandbox::current(), path.as_ref(), PathFrom::Home, resolve) else {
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
impl<T, FS> Default for AssetWeak<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    fn default() -> Self {
        Self::new()
    }
}
impl<T, FS> Clone for AssetWeak<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    fn clone(&self) -> Self {
        Self { inner: self.inner.clone_handle() }
    }
}

/// Cloning it only increment its weak reference count.
impl<T, FS> Handle for AssetWeak<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
}
impl<T, FS> SharedCount for AssetWeak<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    fn strong_count(&self) -> usize {
        self.inner.strong_count()
    }

    fn weak_count(&self) -> usize {
        self.inner.weak_count()
    }
}
impl<T, FS> SharedUpgrade for AssetWeak<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    type Output = Asset<T, FS>;

    fn upgrade(&self) -> Option<Self::Output> {
        self.inner.upgrade().map(|inner| Asset { inner })
    }
}

impl<T, FS> Debug for AssetWeak<T, FS>
where
    FS: FileSystem + Debug,
    T: Load + Save + Async + Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self.upgrade() {
            Some(asset) => write!(f, "{:?}", asset),
            None => write!(f, "Asset was dropped"),
        }
    }
}

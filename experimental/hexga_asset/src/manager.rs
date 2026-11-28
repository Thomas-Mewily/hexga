use std::{
    any::{Any, TypeId},
    mem,
};

use super::*;

/// The global assets managers.
///
/// **Lock order:** an asset lock ([`Asset`] inner `RwLock`) can be taken *before* this global lock,
/// but an asset must **never** be locked while this global lock is held, otherwise two threads can deadlock.
///
/// This also means that no asset should be dropped while holding this lock (dropping an asset save it, and saving may lock other assets).
pub(crate) static ASSET: SingletonLazyRw<AssetsManager> = SingletonLazyRw::default();

/// Type erased loaded asset, to hot reload / auto save the assets of all types.
pub(crate) trait AssetDyn {
    fn try_hot_reload_dyn(&mut self) -> Result<(), FileError>;
    fn try_auto_save_dyn(&mut self, duration: Duration) -> FileResult;
}

/// Loaded assets of one type, and their auto save duration.
pub(crate) type LoadedAssetsDyn = (Option<Duration>, Vec<Box<dyn AssetDyn>>);

/// Type erased [`AssetsManagerOfType`], to act on the assets of all types.
pub(crate) trait AssetsManagerOfTypeDyn: AnyAsync {
    /// The number of loaded assets.
    fn len_dyn(&self) -> usize;
    /// The loaded assets, and the auto save duration of their type.
    fn loaded_dyn(&self) -> LoadedAssetsDyn;
}

pub(crate) struct AssetsManager {
    /// HashMap<typeof(AssetsManagerOfType<T,FS>), AssetsManagerOfType<T,FS>>
    managers: HashMap<TypeId, Box<dyn AssetsManagerOfTypeDyn>>,
    /// Auto save duration of the types that don't define their own. `None`: no auto save.
    pub(crate) auto_save_duration: Option<Duration>,
    /// Resolve the paths of the types and files that don't define it (see [`GetAutoResolve`]).
    pub(crate) auto_resolve: bool,
}
impl Default for AssetsManager {
    fn default() -> Self {
        Self {
            managers: ___(),
            auto_save_duration: None,
            auto_resolve: RESOLVE,
        }
    }
}
impl AssetsManager {
    pub(crate) fn manager_mut<T, FS>(&mut self) -> &mut AssetsManagerOfType<T, FS>
    where
        FS: FileSystem,
        T: Load + Save + Async,
    {
        let manager: &mut dyn AssetsManagerOfTypeDyn = self
            .managers
            .entry(TypeId::of::<AssetsManagerOfType<T, FS>>())
            .or_insert_with(|| Box::new(AssetsManagerOfType::<T, FS>::default()))
            .as_mut();

        // Trait upcasting, to downcast the manager itself (not the `Box`)
        let manager: &mut dyn Any = manager;
        manager.downcast_mut::<AssetsManagerOfType<T, FS>>().expect("Type mismatch")
    }

    pub(crate) fn try_manager<T, FS>(&self) -> Option<&AssetsManagerOfType<T, FS>>
    where
        FS: FileSystem,
        T: Load + Save + Async,
    {
        let manager: &dyn AssetsManagerOfTypeDyn = self.managers.get(&TypeId::of::<AssetsManagerOfType<T, FS>>())?.as_ref();

        // Trait upcasting, to downcast the manager itself (not the `Box`)
        let manager: &dyn Any = manager;
        manager.downcast_ref::<AssetsManagerOfType<T, FS>>()
    }

    /// The loaded assets of all types, with their effective auto save duration.
    pub(crate) fn loaded_dyn(&self) -> Vec<LoadedAssetsDyn> {
        self.managers
            .values()
            .map(|manager| {
                let (duration, assets) = manager.loaded_dyn();
                (duration.or(self.auto_save_duration), assets)
            })
            .collect()
    }

    /// The number of loaded assets of all types.
    pub(crate) fn len(&self) -> usize {
        self.managers.values().map(|manager| manager.len_dyn()).sum()
    }

    /// The auto save duration of this type, or the global one if this type don't have one.
    pub(crate) fn auto_save_duration_of<T, FS>(&self) -> Option<Duration>
    where
        FS: FileSystem,
        T: Load + Save + Async,
    {
        self.try_manager::<T, FS>()
            .and_then(|manager| manager.auto_save_duration)
            .or(self.auto_save_duration)
    }

    /// Resolve the paths of this type? Its own value, or the global one (see [`GetAutoResolve`]).
    pub(crate) fn auto_resolve_of<T, FS>(&self) -> bool
    where
        FS: FileSystem,
        T: Load + Save + Async,
    {
        self.try_manager::<T, FS>()
            .and_then(|manager| manager.auto_resolve)
            .unwrap_or(self.auto_resolve)
    }
}

/// The state of the manager of all the assets of type `T` in the file systems of type `FS`.
pub(crate) struct AssetsManagerOfType<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    /// The lifetime of an asset is how it is stored: [`AssetShared::Strong`] is [`AssetLifetime::Persistant`],
    /// [`AssetShared::Weak`] is [`AssetLifetime::ReferenceCounted`].
    pub(crate) values: HashMap<AssetKey<FS>, AssetShared<T, FS>>,
    /// The lifetime of the assets when they are loaded.
    pub(crate) default_lifetime: AssetLifetime,
    /// `None`: use the global one (see [`Assets`]).
    pub(crate) auto_save_duration: Option<Duration>,
    /// `None`: use the global one (see [`Assets`]).
    pub(crate) auto_resolve: Option<bool>,
}
impl<T, FS> Default for AssetsManagerOfType<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    fn default() -> Self {
        Self {
            values: ___(),
            default_lifetime: ___(),
            auto_save_duration: None,
            auto_resolve: None,
        }
    }
}

impl<T, FS> AssetsManagerOfTypeDyn for AssetsManagerOfType<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    fn len_dyn(&self) -> usize {
        self.len()
    }

    fn loaded_dyn(&self) -> LoadedAssetsDyn {
        let assets = self.loaded().into_iter().map(|asset| Box::new(asset) as Box<dyn AssetDyn>).collect();
        (self.auto_save_duration, assets)
    }
}

impl<T, FS> AssetsManagerOfType<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    pub(crate) fn loaded(&self) -> Vec<Asset<T, FS>> {
        self.values.values().filter_map(|shared| shared.upgrade()).collect()
    }

    /// The number of loaded assets.
    ///
    /// Don't upgrade the assets, so this never drop an asset (see [`ASSET`] lock order).
    pub(crate) fn len(&self) -> usize {
        self.values.values().filter(|shared| shared.strong_count() > 0).count()
    }

    /// How to store this asset when it is loaded: depend on the default lifetime.
    pub(crate) fn new_shared(&self, asset: &Asset<T, FS>) -> AssetShared<T, FS> {
        AssetShared::new(asset, self.default_lifetime)
    }

    /// Fail with [`IoErrorKind::AlreadyExists`] if another loaded asset already use this asset key (see [`asset_key`]).
    ///
    /// Don't upgrade the asset, so this never drop an asset (see [`ASSET`] lock order).
    pub(crate) fn check_path_not_loaded(&self, key: &AssetKey<FS>, asset: &Asset<T, FS>) -> IoResult {
        match self.values.get(key) {
            Some(shared) if shared.strong_count() > 0 && !shared.ptr_eq(asset) => Err(IoError::new(
                IoErrorKind::AlreadyExists,
                format!("Another loaded asset already use the path {}", key.1.display()),
            )),
            _ => Ok(()),
        }
    }

    /// Fail with [`IoErrorKind::AlreadyExists`] if another loaded asset already use this asset path (see [`asset_path`]),
    /// or if a file with the same portable path already exist, other than `current` (the current file of the asset).
    ///
    /// When resolving (see [`GetAutoResolve`]), the files with the same name but another extension have the same portable path.
    pub(crate) fn check_path_available(&self, fs: &mut FS, path: &Path, asset: &Asset<T, FS>, current: Option<&Path>, resolve: bool) -> IoResult {
        self.check_path_not_loaded(&asset_key(fs, path), asset)?;

        let same_name = match resolve {
            true => fs.resolve_paths_root_unsandboxed(&path.with_extension("")).unwrap_or_default(),
            false => vec![path.to_path_buf()],
        };
        if let Some(existing) = same_name.into_iter().find(|p| Some(p.as_path()) != current && fs.exist_root_unsandboxed_at(p)) {
            return Err(IoError::new(
                IoErrorKind::AlreadyExists,
                format!("A file already exist at the path {}", existing.display()),
            ));
        }
        Ok(())
    }
}

/// How long an asset stay loaded in memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum AssetLifetime {
    /// If Persistant, the asset will continue to be loaded even if no one is using it.
    Persistant,
    /// If ReferenceCounted, the asset will unloaded when nobody use it. It will be loaded back from FS if someone need it.
    #[default]
    ReferenceCounted,
    // TODO impl it

    // If more asset need to be loaded, older asset will be unloaded first.
    // An existing instance of Asset may contains no data (None T), but when readed it can read/load the data back from the disk again (assuming the deserialization will work)
    // MaxBytes(usize),

    // Hint that the asset should be unloaded if not used for at least the wait time.
    // Wait(Time)
}

#[derive(Debug)]
pub enum AssetShared<T, FS = Io>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    Strong(Asset<T, FS>),
    Weak(AssetWeak<T, FS>),
}
impl<T, FS> AssetShared<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    /// Store the asset depending on its lifetime.
    pub fn new(asset: &Asset<T, FS>, lifetime: AssetLifetime) -> Self {
        match lifetime {
            AssetLifetime::Persistant => Self::Strong(asset.clone_handle()),
            AssetLifetime::ReferenceCounted => Self::Weak(asset.downgrade()),
        }
    }

    /// The lifetime of the stored asset.
    pub fn lifetime(&self) -> AssetLifetime {
        match self {
            Self::Strong(_) => AssetLifetime::Persistant,
            Self::Weak(_) => AssetLifetime::ReferenceCounted,
        }
    }

    pub fn is_strong(&self) -> bool {
        matches!(self, Self::Strong(_))
    }
    pub fn is_weak(&self) -> bool {
        matches!(self, Self::Weak(_))
    }

}

impl<T, FS> Clone for AssetShared<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    fn clone(&self) -> Self {
        match self {
            Self::Strong(v) => Self::Strong(v.clone_handle()),
            Self::Weak(v) => Self::Weak(v.clone_handle()),
        }
    }
}

impl<T, FS> SharedCount for AssetShared<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    fn strong_count(&self) -> usize {
        match self {
            AssetShared::Strong(v) => v.strong_count(),
            AssetShared::Weak(v) => v.strong_count(),
        }
    }

    fn weak_count(&self) -> usize {
        match self {
            AssetShared::Strong(v) => v.weak_count(),
            AssetShared::Weak(v) => v.weak_count(),
        }
    }
}
impl<T, FS> SharedDowngrade for AssetShared<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    type Ouput = AssetWeak<T, FS>;

    fn downgrade(&self) -> Self::Ouput {
        match self {
            AssetShared::Strong(v) => v.downgrade(),
            AssetShared::Weak(v) => v.clone_handle(),
        }
    }
}

impl<T, FS> PtrEq<Asset<T, FS>> for AssetShared<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    /// Return true if it points to this asset.
    fn ptr_eq(&self, asset: &Asset<T, FS>) -> bool {
        match self {
            Self::Strong(v) => v.ptr_eq(asset),
            Self::Weak(v) => v.ptr_eq(asset),
        }
    }
}

impl<T, FS> SharedUpgrade for AssetShared<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    type Output = Asset<T, FS>;

    fn upgrade(&self) -> Option<Self::Output> {
        match self {
            AssetShared::Strong(v) => Some(v.clone_handle()),
            AssetShared::Weak(v) => v.upgrade(),
        }
    }
}

/// Handle to all the (global) assets of type `T` in the file systems of type `FS` (see [`Assets::of`]).
///
/// Like an allocator, it stores a file system: used to find an asset by path (see [`Get`]).
/// The other operations are for all the assets of this type, whatever their file system.
pub struct AssetsOfType<T, FS = Io>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    fs: FS,
    phantom: PhantomData<fn() -> T>,
}
impl<T, FS> Clone for AssetsOfType<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    fn clone(&self) -> Self {
        Self::new_in_fs(self.fs.clone_handle())
    }
}
impl<T, FS> Copy for AssetsOfType<T, FS>
where
    FS: FileSystem + Copy,
    T: Load + Save + Async,
{
}
impl<T, FS> Default for AssetsOfType<T, FS>
where
    FS: FileSystem + Default,
    T: Load + Save + Async,
{
    fn default() -> Self {
        Self::new()
    }
}
impl<T, FS> Debug for AssetsOfType<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "AssetsOfType<{}, {}>", std::any::type_name::<T>(), std::any::type_name::<FS>())
    }
}

impl<T, FS> AssetsOfType<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    /// With a new file system (see [`Default`]).
    pub fn new() -> Self
    where
        FS: Default,
    {
        Self::new_in_fs(FS::default())
    }

    /// With this file system.
    pub const fn new_in_fs(fs: FS) -> Self {
        Self { fs, phantom: PhantomData }
    }

    /// Return all the assets that are loaded of this type.
    pub fn assets(&self) -> Vec<Asset<T, FS>> {
        match ASSET.get().try_manager::<T, FS>() {
            Some(manager) => manager.loaded(),
            None => Vec::new(),
        }
    }

    /// The lifetime of the assets of this type when they are loaded.
    pub fn default_lifetime(&self) -> AssetLifetime {
        match ASSET.get().try_manager::<T, FS>() {
            Some(manager) => manager.default_lifetime,
            None => AssetLifetime::default(),
        }
    }

    /// Only for the assets loaded after: the loaded assets keep their lifetime (see [`Asset::set_lifetime`]).
    pub fn set_default_lifetime(&self, lifetime: AssetLifetime) {
        ASSET.get_mut().manager_mut::<T, FS>().default_lifetime = lifetime;
    }

    /// The loaded asset at this asset key (see [`asset_key`]), if any.
    pub(crate) fn loaded_at(key: &AssetKey<FS>) -> Option<Asset<T, FS>> {
        ASSET.get().try_manager::<T, FS>()?.values.get(key)?.upgrade()
    }

    /// The asset key (see [`asset_key`]) of this path, in the file system of `self`
    /// and the current sandbox (see [`IoSandbox::current`]).
    ///
    /// `None` if the path is outside of the sandbox.
    fn key<P: AsRef<Path>>(&self, path: P) -> Option<AssetKey<FS>> {
        let mut fs = self.fs.clone_handle();
        let path = asset_path::<T, FS, _>(&mut fs, &IoSandbox::current(), path.as_ref(), PathFrom::Home, self.auto_resolve()).ok()?;
        Some(asset_key(&fs, &path))
    }
}

impl<T, FS> GetFileSystem for AssetsOfType<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    type FileSystem = FS;

    /// The file system used to find an asset by path (see [`Get`]).
    fn fs(&self) -> FS {
        self.fs.clone_handle()
    }
}

impl<T, FS> SetFileSystem for AssetsOfType<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    type FileSystem = FS;

    /// Only change where the assets are found by path: the loaded assets keep their file system.
    fn set_fs(&mut self, fs: FS) -> Result<(), FS> {
        self.fs = fs;
        Ok(())
    }
}

impl<T, FS> HotReload for AssetsOfType<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    type Ok = ();
    type Error = Vec<FileError>;

    /// Reload all the loaded assets of this type, discarding their unsaved changes.
    fn try_hot_reload(&mut self) -> Result<Self::Ok, Self::Error> {
        collect_errors(self.assets().into_iter().map(|mut asset| asset.try_hot_reload()))
    }
}

impl<T, FS> AutoSave for AssetsOfType<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    type Error = Vec<FileError>;

    /// Auto save all the loaded assets of this type.
    fn try_update_auto_save(&mut self) -> Result<(), Self::Error> {
        let Some(duration) = self.auto_save_duration() else {
            return Ok(());
        };
        collect_errors(self.assets().into_iter().map(|mut asset| asset.save_if_unchanged_for(duration)))
    }

    /// The auto save duration of this type, or the global one if this type don't have one (see [`Assets`]).
    fn auto_save_duration(&self) -> Option<Duration> {
        ASSET.get().auto_save_duration_of::<T, FS>()
    }

    /// Set the auto save duration of this type. `None`: use the global one (see [`Assets`]).
    fn set_auto_save_duration(&mut self, duration: Option<Duration>) {
        ASSET.get_mut().manager_mut::<T, FS>().auto_save_duration = duration;
    }
}

impl<T, FS> GetAutoResolve for AssetsOfType<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    /// Resolve the paths of this type? Its own value, otherwise the global one (see [`Assets`]).
    fn auto_resolve(&self) -> bool {
        ASSET.get().auto_resolve_of::<T, FS>()
    }
}

impl<T, FS> SetAutoResolve for AssetsOfType<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    /// For the assets of this type without their own value. `None`: use the global one (see [`Assets`]).
    fn set_auto_resolve(&mut self, resolve: Option<bool>) {
        ASSET.get_mut().manager_mut::<T, FS>().auto_resolve = resolve;
    }
}

/// Iterate on all the loaded assets of this type (see [`AssetsOfType::assets`]).
impl<T, FS> IntoIterator for AssetsOfType<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    type Item = Asset<T, FS>;
    type IntoIter = std::vec::IntoIter<Asset<T, FS>>;

    fn into_iter(self) -> Self::IntoIter {
        self.assets().into_iter()
    }
}
/// Iterate on all the loaded assets of this type (see [`AssetsOfType::assets`]).
impl<T, FS> IntoIterator for &AssetsOfType<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    type Item = Asset<T, FS>;
    type IntoIter = std::vec::IntoIter<Asset<T, FS>>;

    fn into_iter(self) -> Self::IntoIter {
        self.assets().into_iter()
    }
}

impl<T, FS> Length for AssetsOfType<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    /// The number of loaded assets of this type.
    fn len(&self) -> usize {
        ASSET.get().try_manager::<T, FS>().map_or(0, |manager| manager.len())
    }
}

impl<T, FS> Collection<Asset<T, FS>> for AssetsOfType<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
{
    type Ref<'a>
        = Identity<Asset<T, FS>>
    where
        Self: 'a,
        Asset<T, FS>: 'a;
}

impl<T, FS, P> CollectionIndex<P> for AssetsOfType<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
    P: AsRef<Path>,
{
    type Output = Asset<T, FS>;
    type Ref<'a>
        = Identity<Asset<T, FS>>
    where
        Self: 'a,
        Self::Output: 'a;
}

/// Access the loaded assets by path, in the file system of `self` (see [`GetFileSystem`])
/// and the current sandbox (see [`IoSandbox::current`]). It never load an asset.
impl<T, FS, P> Get<P> for AssetsOfType<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
    P: AsRef<Path>,
{
    /// The loaded asset at this path, if any. It doesn't load it.
    fn get<'a>(&'a self, path: P) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        Self::loaded_at(&self.key(path)?).map(Identity::new)
    }

    /// True if an asset is loaded at this path.
    fn contains(&self, path: P) -> bool {
        let Some(key) = self.key(path) else {
            return false;
        };
        // Don't upgrade the asset, so this never drop an asset (see ASSET lock order)
        ASSET
            .get()
            .try_manager::<T, FS>()
            .and_then(|manager| manager.values.get(&key))
            .is_some_and(|shared| shared.strong_count() > 0)
    }

    fn is_index_valid(&self, path: P) -> bool {
        self.contains(path)
    }

    fn is_index_invalid(&self, path: P) -> bool {
        !self.contains(path)
    }
}

impl<T, FS, P> TryGet<P> for AssetsOfType<T, FS>
where
    FS: FileSystem,
    T: Load + Save + Async,
    P: AsRef<Path>,
{
    /// The portable path of the missing asset.
    type Error = MissingKey<PathBuf>;

    /// The loaded asset at this path. It doesn't load it.
    fn try_get<'a>(&'a self, path: P) -> Result<Self::Ref<'a>, Self::Error>
    where
        Self::Output: 'a,
    {
        let Some(key) = self.key(&path) else {
            return Err(MissingKey::new(portable_path(path.as_ref(), self.auto_resolve())));
        };
        let missing = portable_path(&key.1, self.auto_resolve());
        Self::loaded_at(&key).map(Identity::new).ok_or_else(|| MissingKey::new(missing))
    }
}

/// Handle to all the (global) assets of all types.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Assets;

impl Length for Assets {
    /// The number of loaded assets of all types.
    fn len(&self) -> usize {
        ASSET.get().len()
    }
}

impl Assets {
    /// All the assets of type `T` in the global file system (similar to [`std::any::TypeId::of`]).
    ///
    /// ```ignore
    /// Assets::of::<String>().assets();
    /// ```
    pub const fn of<T>() -> AssetsOfType<T>
    where
        T: Load + Save + Async,
    {
        AssetsOfType::new_in_fs(Io)
    }

    /// All the assets of type `T` in the file systems of type `FS`.
    /// The given one is used to find an asset by path (see [`GetFileSystem`]).
    pub const fn of_in_fs<T, FS>(fs: FS) -> AssetsOfType<T, FS>
    where
        FS: FileSystem,
        T: Load + Save + Async,
    {
        AssetsOfType::new_in_fs(fs)
    }
}

impl HotReload for Assets {
    type Ok = ();
    type Error = Vec<FileError>;

    /// Reload all the loaded assets of all types, discarding their unsaved changes.
    fn try_hot_reload(&mut self) -> Result<Self::Ok, Self::Error> {
        // The global lock is released before reloading
        let loaded = ASSET.get().loaded_dyn();
        collect_errors(loaded.into_iter().flat_map(|(_, assets)| assets).map(|mut asset| asset.try_hot_reload_dyn()))
    }
}

impl AutoSave for Assets {
    type Error = Vec<FileError>;

    /// Auto save all the loaded assets of all types.
    fn try_update_auto_save(&mut self) -> Result<(), Self::Error> {
        // The global lock is released before saving
        let loaded = ASSET.get().loaded_dyn();
        collect_errors(
            loaded
                .into_iter()
                // Skip the types without auto save
                .filter_map(|(duration, assets)| Some((duration?, assets)))
                .flat_map(|(duration, assets)| assets.into_iter().map(move |asset| (duration, asset)))
                .map(|(duration, mut asset)| asset.try_auto_save_dyn(duration)),
        )
    }

    /// The auto save duration of all the asset types that don't define their own. `None`: no auto save.
    fn auto_save_duration(&self) -> Option<Duration> {
        ASSET.get().auto_save_duration
    }

    /// The auto save duration of all the asset types that don't define their own. `None`: no auto save.
    fn set_auto_save_duration(&mut self, duration: Option<Duration>) {
        ASSET.get_mut().auto_save_duration = duration;
    }
}

impl GetAutoResolve for Assets {
    /// Resolve the paths of the asset types and the files that don't define it?
    fn auto_resolve(&self) -> bool {
        ASSET.get().auto_resolve
    }
}

impl SetAutoResolve for Assets {
    /// For the asset types and the files that don't define it. `None`: [`RESOLVE`].
    fn set_auto_resolve(&mut self, resolve: Option<bool>) {
        ASSET.get_mut().auto_resolve = resolve.unwrap_or(RESOLVE);
    }
}

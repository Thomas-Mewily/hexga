use std::{
    any::{Any, TypeId},
    mem,
};

use super::*;

/// The global assets managers.
///
/// **Lock order:** an asset lock ([`AssetIn`] inner `RwLock`) can be taken *before* this global lock,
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

#[derive(Default)]
pub(crate) struct AssetsManager {
    /// HashMap<typeof(AssetsManagerOfType<T,FS>), AssetsManagerOfType<T,FS>>
    managers: HashMap<TypeId, Box<dyn AssetsManagerOfTypeDyn>>,
    /// Auto save duration of the types that don't define their own. `None`: no auto save.
    pub(crate) auto_save_duration: Option<Duration>,
}
impl AssetsManager {
    pub(crate) fn manager_mut<T, FS>(&mut self) -> &mut AssetsManagerOfType<T, FS>
    where
        FS: FileSystemProvider + Async,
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
        FS: FileSystemProvider + Async,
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
        FS: FileSystemProvider + Async,
        T: Load + Save + Async,
    {
        self.try_manager::<T, FS>()
            .and_then(|manager| manager.auto_save_duration)
            .or(self.auto_save_duration)
    }
}

/// The state of the manager of all the assets of type `T` in the file system `FS`.
pub(crate) struct AssetsManagerOfType<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    /// The lifetime of an asset is how it is stored: [`AssetShared::Strong`] is [`AssetLifetime::Persistant`],
    /// [`AssetShared::Weak`] is [`AssetLifetime::ReferenceCounted`].
    pub(crate) values: HashMap<PathBuf, AssetShared<T, FS>>,
    /// The lifetime of the assets when they are loaded.
    pub(crate) default_lifetime: AssetLifetime,
    /// `None`: use the global one (see [`Assets`]).
    pub(crate) auto_save_duration: Option<Duration>,
}
impl<T, FS> Default for AssetsManagerOfType<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    fn default() -> Self {
        Self {
            values: ___(),
            default_lifetime: ___(),
            auto_save_duration: None,
        }
    }
}

impl<T, FS> AssetsManagerOfTypeDyn for AssetsManagerOfType<T, FS>
where
    FS: FileSystemProvider + Async,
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
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    pub(crate) fn loaded(&self) -> Vec<AssetIn<T, FS>> {
        self.values.values().filter_map(|shared| shared.upgrade()).collect()
    }

    /// The number of loaded assets.
    ///
    /// Don't upgrade the assets, so this never drop an asset (see [`ASSET`] lock order).
    pub(crate) fn len(&self) -> usize {
        self.values.values().filter(|shared| shared.strong_count() > 0).count()
    }

    /// How to store this asset when it is loaded: depend on the default lifetime.
    pub(crate) fn new_shared(&self, asset: &AssetIn<T, FS>) -> AssetShared<T, FS> {
        AssetShared::new(asset, self.default_lifetime)
    }

    /// Fail with [`IoErrorKind::AlreadyExists`] if another loaded asset already use this asset key (see [`asset_key`]).
    ///
    /// Don't upgrade the asset, so this never drop an asset (see [`ASSET`] lock order).
    pub(crate) fn check_path_not_loaded(&self, key: &Path, asset: &AssetIn<T, FS>) -> IoResult {
        match self.values.get(key) {
            Some(shared) if shared.strong_count() > 0 && !shared.ptr_eq(asset) => Err(IoError::new(
                IoErrorKind::AlreadyExists,
                format!("Another loaded asset already use the path {}", key.display()),
            )),
            _ => Ok(()),
        }
    }

    /// Fail with [`IoErrorKind::AlreadyExists`] if another loaded asset already use this asset path (see [`asset_path`]),
    /// or if a file with the same portable path (whatever its extension) already exist, other than `current` (the current file of the asset).
    pub(crate) fn check_path_available(&self, path: &Path, asset: &AssetIn<T, FS>, current: Option<&Path>) -> IoResult {
        self.check_path_not_loaded(&asset_key(path), asset)?;

        let mut fs = FS::file_system();
        let same_name = fs.resolve_paths(path.with_extension("")).unwrap_or_default();
        if let Some(existing) = same_name.into_iter().find(|p| Some(p.as_path()) != current && fs.exist_at(p)) {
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
pub enum AssetShared<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    Strong(AssetIn<T, FS>),
    Weak(AssetWeakIn<T, FS>),
}
impl<T, FS> AssetShared<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    /// Store the asset depending on its lifetime.
    pub fn new(asset: &AssetIn<T, FS>, lifetime: AssetLifetime) -> Self {
        match lifetime {
            AssetLifetime::Persistant => Self::Strong(asset.clone()),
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

    /// Return true if it points to the same asset.
    pub fn ptr_eq(&self, asset: &AssetIn<T, FS>) -> bool {
        match self {
            Self::Strong(v) => v.ptr_eq(asset),
            Self::Weak(v) => v.ptr_eq(asset),
        }
    }
}

impl<T, FS> Clone for AssetShared<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    fn clone(&self) -> Self {
        match self {
            Self::Strong(v) => Self::Strong(v.clone()),
            Self::Weak(v) => Self::Weak(v.clone()),
        }
    }
}

impl<T, FS> SharedCount for AssetShared<T, FS>
where
    FS: FileSystemProvider + Async,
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
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    type Ouput = AssetWeakIn<T, FS>;

    fn downgrade(&self) -> Self::Ouput {
        match self {
            AssetShared::Strong(v) => v.downgrade(),
            AssetShared::Weak(v) => v.clone(),
        }
    }
}

impl<T, FS> SharedUpgrade for AssetShared<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    type Output = AssetIn<T, FS>;

    fn upgrade(&self) -> Option<Self::Output> {
        match self {
            AssetShared::Strong(v) => Some(v.clone()),
            AssetShared::Weak(v) => v.upgrade(),
        }
    }
}

pub type AssetsOfTypeData<T> = AssetsOfTypeIn<T, IoData>;
pub type AssetsOfType<T> = AssetsOfTypeIn<T, IoGlobal>;

/// Handle to all the (global) assets of type `T` in the file system `FS`.
///
/// See [`Assets::of`] and [`Assets::of_in`].
pub struct AssetsOfTypeIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    phantom: PhantomData<fn() -> (T, FS)>,
}
impl<T, FS> Clone for AssetsOfTypeIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    fn clone(&self) -> Self {
        *self
    }
}
impl<T, FS> Copy for AssetsOfTypeIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
}
impl<T, FS> Default for AssetsOfTypeIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    fn default() -> Self {
        Self::new()
    }
}
impl<T, FS> Debug for AssetsOfTypeIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "AssetsOfType<{}, {}>", std::any::type_name::<T>(), std::any::type_name::<FS>())
    }
}

impl<T, FS> AssetsOfTypeIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    pub const fn new() -> Self {
        Self { phantom: PhantomData }
    }

    /// Return all the assets that are loaded of this type.
    pub fn assets(&self) -> Vec<AssetIn<T, FS>> {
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

    /// Only for the assets loaded after: the loaded assets keep their lifetime (see [`AssetIn::set_lifetime`]).
    pub fn set_default_lifetime(&self, lifetime: AssetLifetime) {
        ASSET.get_mut().manager_mut::<T, FS>().default_lifetime = lifetime;
    }

    /// The loaded asset at this asset key (see [`asset_key`]), if any.
    pub(crate) fn loaded_at(key: &Path) -> Option<AssetIn<T, FS>> {
        ASSET.get().try_manager::<T, FS>()?.values.get(key)?.upgrade()
    }
}

impl<T, FS> HotReload for AssetsOfTypeIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    type Ok = ();
    type Error = Vec<FileError>;

    /// Reload all the loaded assets of this type, discarding their unsaved changes.
    fn try_hot_reload(&mut self) -> Result<Self::Ok, Self::Error> {
        collect_errors(self.assets().into_iter().map(|mut asset| asset.try_hot_reload()))
    }
}

impl<T, FS> AutoSave for AssetsOfTypeIn<T, FS>
where
    FS: FileSystemProvider + Async,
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

/// Iterate on all the loaded assets of this type (see [`AssetsOfTypeIn::assets`]).
impl<T, FS> IntoIterator for AssetsOfTypeIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    type Item = AssetIn<T, FS>;
    type IntoIter = std::vec::IntoIter<AssetIn<T, FS>>;

    fn into_iter(self) -> Self::IntoIter {
        self.assets().into_iter()
    }
}
/// Iterate on all the loaded assets of this type (see [`AssetsOfTypeIn::assets`]).
impl<T, FS> IntoIterator for &AssetsOfTypeIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    type Item = AssetIn<T, FS>;
    type IntoIter = std::vec::IntoIter<AssetIn<T, FS>>;

    fn into_iter(self) -> Self::IntoIter {
        self.assets().into_iter()
    }
}

impl<T, FS> Length for AssetsOfTypeIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    /// The number of loaded assets of this type.
    fn len(&self) -> usize {
        ASSET.get().try_manager::<T, FS>().map_or(0, |manager| manager.len())
    }
}

impl<T, FS> Collection<AssetIn<T, FS>> for AssetsOfTypeIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
{
    type Ref<'a>
        = Identity<AssetIn<T, FS>>
    where
        Self: 'a,
        AssetIn<T, FS>: 'a;
}

impl<T, FS, P> CollectionIndex<P> for AssetsOfTypeIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
    P: AsRef<Path>,
{
    type Output = AssetIn<T, FS>;
    type Ref<'a>
        = Identity<AssetIn<T, FS>>
    where
        Self: 'a,
        Self::Output: 'a;
}

/// Access the loaded assets by path. It never load an asset.
impl<T, FS, P> Get<P> for AssetsOfTypeIn<T, FS>
where
    FS: FileSystemProvider + Async,
    T: Load + Save + Async,
    P: AsRef<Path>,
{
    /// The loaded asset at this path, if any. It doesn't load it.
    fn get<'a>(&'a self, path: P) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        Self::loaded_at(&asset_key(&asset_path::<T, FS, _>(path))).map(Identity::new)
    }

    /// True if an asset is loaded at this path.
    fn contains(&self, path: P) -> bool {
        let key = asset_key(&asset_path::<T, FS, _>(path));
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

impl<T, FS, P> TryGet<P> for AssetsOfTypeIn<T, FS>
where
    FS: FileSystemProvider + Async,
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
        let key = asset_key(&asset_path::<T, FS, _>(path));
        Self::loaded_at(&key).map(Identity::new).ok_or_else(|| MissingKey::new(key))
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
        AssetsOfTypeIn::new()
    }

    /// All the assets of type `T` in the file system `FS`.
    pub const fn of_in<T, FS>() -> AssetsOfTypeIn<T, FS>
    where
        FS: FileSystemProvider + Async,
        T: Load + Save + Async,
    {
        AssetsOfTypeIn::new()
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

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
    fn info_dyn(&self) -> AssetInfo;
}

/// What a loaded asset is: its type, its file, when it was loaded... See [`Assets::infos`].
#[derive(Clone, Debug, PartialEq)]
pub struct AssetInfo {
    /// The name of its type, with its path: `hexga_graphics::texture::Texture` (see [`Self::short_type_name`]).
    pub type_name: &'static str,
    /// Its file, relative to the current directory of its file system. `None` for a value without a file.
    pub path: Option<PathBuf>,
    /// The size of its file in bytes, when the file system knows it.
    pub file_size: Option<u64>,
    /// When it was loaded (or made), since the launch of the app.
    pub loaded: Time,
    /// The handles to it, the one of the manager included when it keeps it loaded ([`AssetLifetime::Persistent`]).
    pub handles: usize,
    pub lifetime: AssetLifetime,
}
impl AssetInfo {
    /// The name of its type without the paths: `Texture`, `Vec<u8>`, `Animation<Texture>`...
    pub fn short_type_name(&self) -> String {
        let mut short = String::with_capacity(self.type_name.len());
        let mut word = String::new();
        for c in self.type_name.chars().chain(std::iter::once(' ')) {
            if c.is_alphanumeric() || c == '_' || c == ':' {
                word.push(c);
            } else {
                short.push_str(word.rsplit("::").next().unwrap_or(&word));
                word.clear();
                if c != ' ' || !short.is_empty() {
                    short.push(c);
                }
            }
        }
        short.trim_end().to_string()
    }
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
    /// HashMap<typeof(AssetsManagerOfType<T>), AssetsManagerOfType<T>>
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
    pub(crate) fn manager_mut<T>(&mut self) -> &mut AssetsManagerOfType<T>
    where
        T: Load + Save + Async,
    {
        let manager: &mut dyn AssetsManagerOfTypeDyn = self
            .managers
            .entry(TypeId::of::<AssetsManagerOfType<T>>())
            .or_insert_with(|| Box::new(AssetsManagerOfType::<T>::default()))
            .as_mut();

        // Trait upcasting, to downcast the manager itself (not the `Box`)
        let manager: &mut dyn Any = manager;
        manager.downcast_mut::<AssetsManagerOfType<T>>().expect("Type mismatch")
    }

    pub(crate) fn try_manager<T>(&self) -> Option<&AssetsManagerOfType<T>>
    where
        T: Load + Save + Async,
    {
        let manager: &dyn AssetsManagerOfTypeDyn = self.managers.get(&TypeId::of::<AssetsManagerOfType<T>>())?.as_ref();

        // Trait upcasting, to downcast the manager itself (not the `Box`)
        let manager: &dyn Any = manager;
        manager.downcast_ref::<AssetsManagerOfType<T>>()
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
    pub(crate) fn auto_save_duration_of<T>(&self) -> Option<Duration>
    where
        T: Load + Save + Async,
    {
        self.try_manager::<T>()
            .and_then(|manager| manager.auto_save_duration)
            .or(self.auto_save_duration)
    }

    /// Resolve the paths of this type? Its own value, or the global one (see [`GetAutoResolve`]).
    pub(crate) fn auto_resolve_of<T>(&self) -> bool
    where
        T: Load + Save + Async,
    {
        self.try_manager::<T>()
            .and_then(|manager| manager.auto_resolve)
            .unwrap_or(self.auto_resolve)
    }
}

/// The state of the manager of all the assets of type `T` in all the file systems.
pub(crate) struct AssetsManagerOfType<T>
where
    T: Load + Save + Async,
{
    /// The lifetime of an asset is how it is stored: [`AssetShared::Strong`] is [`AssetLifetime::Persistent`],
    /// [`AssetShared::Weak`] is [`AssetLifetime::ReferenceCounted`].
    pub(crate) values: HashMap<AssetKey, AssetShared<T>>,
    /// The lifetime of the assets when they are loaded.
    pub(crate) default_lifetime: AssetLifetime,
    /// `None`: use the global one (see [`Assets`]).
    pub(crate) auto_save_duration: Option<Duration>,
    /// `None`: use the global one (see [`Assets`]).
    pub(crate) auto_resolve: Option<bool>,
}
impl<T> Default for AssetsManagerOfType<T>
where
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

impl<T> AssetsManagerOfTypeDyn for AssetsManagerOfType<T>
where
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

impl<T> AssetsManagerOfType<T>
where
    T: Load + Save + Async,
{
    pub(crate) fn loaded(&self) -> Vec<Asset<T>> {
        self.values.values().filter_map(|shared| shared.upgrade()).collect()
    }

    /// The number of loaded assets.
    ///
    /// Don't upgrade the assets, so this never drop an asset (see [`ASSET`] lock order).
    pub(crate) fn len(&self) -> usize {
        self.values.values().filter(|shared| shared.strong_count() > 0).count()
    }

    /// How to store this asset when it is loaded: depend on the default lifetime.
    pub(crate) fn new_shared(&self, asset: &Asset<T>) -> AssetShared<T> {
        AssetShared::new(asset, self.default_lifetime)
    }

    /// Fail with [`IoErrorKind::AlreadyExists`] if another loaded asset already use this asset key (see [`asset_key`]).
    ///
    /// Don't upgrade the asset, so this never drop an asset (see [`ASSET`] lock order).
    pub(crate) fn check_path_not_loaded(&self, key: &AssetKey, asset: &Asset<T>) -> IoResult {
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
    pub(crate) fn check_path_available(&self, fs: &CurrentWorkingDirectory, path: &Path, asset: &Asset<T>, current: Option<&Path>, resolve: bool) -> IoResult {
        self.check_path_not_loaded(&asset_key(fs, path), asset)?;

        // Compared as canonical paths: the paths are relative to the cursor
        let absolute = |p: &Path| absolute(fs, p).unwrap_or_else(|_| fs.join(p));
        let same_name = match resolve {
            true => fs.resolve_paths(path.with_extension("")).unwrap_or_default().iter().map(|p| absolute(p)).collect(),
            false => vec![absolute(path)],
        };
        let current = current.map(absolute);
        if let Some(existing) = same_name.into_iter().find(|p| Some(p) != current.as_ref() && fs.exist_at(p)) {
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
    /// If Persistent, the asset will continue to be loaded even if no one is using it.
    Persistent,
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
pub enum AssetShared<T>
where
    T: Load + Save + Async,
{
    Strong(Asset<T>),
    Weak(AssetWeak<T>),
}
impl<T> AssetShared<T>
where
    T: Load + Save + Async,
{
    /// Store the asset depending on its lifetime.
    pub fn new(asset: &Asset<T>, lifetime: AssetLifetime) -> Self {
        match lifetime {
            AssetLifetime::Persistent => Self::Strong(asset.clone_handle()),
            AssetLifetime::ReferenceCounted => Self::Weak(asset.downgrade()),
        }
    }

    /// The lifetime of the stored asset.
    pub fn lifetime(&self) -> AssetLifetime {
        match self {
            Self::Strong(_) => AssetLifetime::Persistent,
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

impl<T> Clone for AssetShared<T>
where
    T: Load + Save + Async,
{
    fn clone(&self) -> Self {
        match self {
            Self::Strong(v) => Self::Strong(v.clone_handle()),
            Self::Weak(v) => Self::Weak(v.clone_handle()),
        }
    }
}

impl<T> SharedCount for AssetShared<T>
where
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
impl<T> SharedDowngrade for AssetShared<T>
where
    T: Load + Save + Async,
{
    type Output = AssetWeak<T>;

    fn downgrade(&self) -> Self::Output {
        match self {
            AssetShared::Strong(v) => v.downgrade(),
            AssetShared::Weak(v) => v.clone_handle(),
        }
    }
}

impl<T> PtrEq<Asset<T>> for AssetShared<T>
where
    T: Load + Save + Async,
{
    /// Return true if it points to this asset.
    fn ptr_eq(&self, asset: &Asset<T>) -> bool {
        match self {
            Self::Strong(v) => v.ptr_eq(asset),
            Self::Weak(v) => v.ptr_eq(asset),
        }
    }
}

impl<T> SharedUpgrade for AssetShared<T>
where
    T: Load + Save + Async,
{
    type Output = Asset<T>;

    fn upgrade(&self) -> Option<Self::Output> {
        match self {
            AssetShared::Strong(v) => Some(v.clone_handle()),
            AssetShared::Weak(v) => v.upgrade(),
        }
    }
}

/// Handle to all the (global) assets of type `T` in all the file systems (see [`Assets::of`]).
///
/// Like an allocator, it stores a file system: used to find an asset by path (see [`Get`]).
/// The other operations are for all the assets of this type, whatever their file system.
pub struct AssetsOfType<T>
where
    T: Load + Save + Async,
{
    cursor: CurrentWorkingDirectory,
    phantom: PhantomData<fn() -> T>,
}
impl<T> Clone for AssetsOfType<T>
where
    T: Load + Save + Async,
{
    fn clone(&self) -> Self {
        Self::new_in(self.cursor.clone_handle())
    }
}
impl<T> Default for AssetsOfType<T>
where
    T: Load + Save + Async,
{
    fn default() -> Self {
        Self::new()
    }
}
impl<T> Debug for AssetsOfType<T>
where
    T: Load + Save + Async,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "AssetsOfType<{}>", std::any::type_name::<T>())
    }
}

impl<T> AssetsOfType<T>
where
    T: Load + Save + Async,
{
    /// With a new file system (see [`Default`]).
    pub fn new() -> Self {
        Self::new_in(Fs.current())
    }

    /// With this file system.
    pub const fn new_in(fs: CurrentWorkingDirectory) -> Self {
        Self { cursor: fs, phantom: PhantomData }
    }

    /// Return all the assets that are loaded of this type.
    pub fn assets(&self) -> Vec<Asset<T>> {
        match ASSET.get().try_manager::<T>() {
            Some(manager) => manager.loaded(),
            None => Vec::new(),
        }
    }

    /// The lifetime of the assets of this type when they are loaded.
    pub fn default_lifetime(&self) -> AssetLifetime {
        match ASSET.get().try_manager::<T>() {
            Some(manager) => manager.default_lifetime,
            None => AssetLifetime::default(),
        }
    }

    /// Only for the assets loaded after: the loaded assets keep their lifetime (see [`Asset::set_lifetime`]).
    pub fn set_default_lifetime(&self, lifetime: AssetLifetime) {
        ASSET.get_mut().manager_mut::<T>().default_lifetime = lifetime;
    }

    /// The loaded asset at this asset key (see [`asset_key`]), if any.
    pub(crate) fn loaded_at(key: &AssetKey) -> Option<Asset<T>> {
        ASSET.get().try_manager::<T>()?.values.get(key)?.upgrade()
    }

    /// The asset key (see [`asset_key`]) of this path, in the file system of `self`.
    ///
    /// `None` if the path is outside of the sandbox.
    fn key<P: AsRef<Path>>(&self, path: P) -> Option<AssetKey> {
        let path = asset_path::<T>(&self.cursor, path.as_ref(), self.auto_resolve()).ok()?;
        Some(asset_key(&self.cursor, &path))
    }
}

impl<T> GetFsCwd for AssetsOfType<T>
where
    T: Load + Save + Async,
{
    /// The file system used to find an asset by path (see [`Get`]).
    fn current_fs_cwd(&self) -> CurrentWorkingDirectory {
        self.cursor.clone_handle()
    }
}

impl<T> SetFsCwd for AssetsOfType<T>
where
    T: Load + Save + Async,
{
    /// Only change where the assets are found by path: the loaded assets keep their file system.
    fn set_current_fs_cwd(&mut self, fs: CurrentWorkingDirectory) -> Result<(), (CurrentWorkingDirectory, FileError)> {
        self.cursor = fs;
        Ok(())
    }
}

impl<T> HotReload for AssetsOfType<T>
where
    T: Load + Save + Async,
{
    type Ok = ();
    type Error = Vec<FileError>;

    /// Reload all the loaded assets of this type, discarding their unsaved changes.
    fn try_hot_reload(&mut self) -> Result<Self::Ok, Self::Error> {
        collect_errors(self.assets().into_iter().map(|mut asset| asset.try_hot_reload()))
    }
}

impl<T> AutoSave for AssetsOfType<T>
where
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
        ASSET.get().auto_save_duration_of::<T>()
    }

    /// Set the auto save duration of this type. `None`: use the global one (see [`Assets`]).
    fn set_auto_save_duration(&mut self, duration: Option<Duration>) {
        ASSET.get_mut().manager_mut::<T>().auto_save_duration = duration;
    }
}

impl<T> GetAutoResolve for AssetsOfType<T>
where
    T: Load + Save + Async,
{
    /// Resolve the paths of this type? Its own value, otherwise the global one (see [`Assets`]).
    fn auto_resolve(&self) -> bool {
        ASSET.get().auto_resolve_of::<T>()
    }
}

impl<T> SetAutoResolve for AssetsOfType<T>
where
    T: Load + Save + Async,
{
    /// For the assets of this type without their own value. `None`: use the global one (see [`Assets`]).
    fn set_auto_resolve(&mut self, resolve: Option<bool>) {
        ASSET.get_mut().manager_mut::<T>().auto_resolve = resolve;
    }
}

/// Iterate on all the loaded assets of this type (see [`AssetsOfType::assets`]).
impl<T> IntoIterator for AssetsOfType<T>
where
    T: Load + Save + Async,
{
    type Item = Asset<T>;
    type IntoIter = std::vec::IntoIter<Asset<T>>;

    fn into_iter(self) -> Self::IntoIter {
        self.assets().into_iter()
    }
}
/// Iterate on all the loaded assets of this type (see [`AssetsOfType::assets`]).
impl<T> IntoIterator for &AssetsOfType<T>
where
    T: Load + Save + Async,
{
    type Item = Asset<T>;
    type IntoIter = std::vec::IntoIter<Asset<T>>;

    fn into_iter(self) -> Self::IntoIter {
        self.assets().into_iter()
    }
}

impl<T> Length for AssetsOfType<T>
where
    T: Load + Save + Async,
{
    /// The number of loaded assets of this type.
    fn len(&self) -> usize {
        ASSET.get().try_manager::<T>().map_or(0, |manager| manager.len())
    }
}

impl<T> Collection<Asset<T>> for AssetsOfType<T>
where
    T: Load + Save + Async,
{
    type Ref<'a>
        = Identity<Asset<T>>
    where
        Self: 'a,
        Asset<T>: 'a;
}

impl<T, P> CollectionIndex<P> for AssetsOfType<T>
where
    T: Load + Save + Async,
    P: AsRef<Path>,
{
    type Output = Asset<T>;
    type Ref<'a>
        = Identity<Asset<T>>
    where
        Self: 'a,
        Self::Output: 'a;
}

/// Access the loaded assets by path, in the file system of `self` (see [`GetFileSystem`]). It never load an asset.
impl<T, P> Get<P> for AssetsOfType<T>
where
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
            .try_manager::<T>()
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

impl<T, P> TryGet<P> for AssetsOfType<T>
where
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

singleton_zst!(
    /// Handle to all the (global) assets of all types.
    pub struct Assets;
);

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
    pub fn of<T>() -> AssetsOfType<T>
    where
        T: Load + Save + Async,
    {
        AssetsOfType::new()
    }

    /// All the assets of type `T` in all the file systems.
    /// The given one is used to find an asset by path (see [`GetFileSystem`]).
    pub const fn of_in<T>(fs: CurrentWorkingDirectory) -> AssetsOfType<T>
    where
        T: Load + Save + Async,
    {
        AssetsOfType::new_in(fs)
    }

    /// What each loaded asset of every type is: its type, its file, its size, when it was loaded... To show them, ex: in the
    /// debug menu of `hexga_engine`.
    pub fn infos(&self) -> Vec<AssetInfo> {
        // The handles are taken under the global lock, then read without it (see the lock order of `ASSET`).
        let loaded = ASSET.get().loaded_dyn();
        loaded.iter().flat_map(|(_, assets)| assets.iter().map(|asset| asset.info_dyn())).collect()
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

#[cfg(test)]
mod info_tests {
    use super::*;

    #[test]
    fn the_short_type_name_has_no_path() {
        let info = |type_name| AssetInfo { type_name, path: None, file_size: None, loaded: Time::from_secs(0.), handles: 0, lifetime: AssetLifetime::Persistent };
        assert_eq!(info("hexga_graphics::texture::Texture").short_type_name(), "Texture");
        assert_eq!(info("alloc::vec::Vec<u8>").short_type_name(), "Vec<u8>");
        assert_eq!(info("hexga_animation::Animation<hexga_graphics::texture::Texture, hexga::P>").short_type_name(), "Animation<Texture, P>");
    }
}

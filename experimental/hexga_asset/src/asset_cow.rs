/*
Todo: semantic of AssetCow ?
- still interned by the asset manager ?
Immuable (can't be edit) / COW, but when edited there will be multiple asset with different value
entry with the same path. or copy are pathless ?

Current impl is just Arc<File>, so useless ?

*/

/* AssetCow is disabled because it is currently unused.

use super::*;
use std::sync::Arc;

/// A [`File`] shared like an [`Arc`]: cloning it only increments a reference count, and editing it copies the value first
/// when it is shared (copy on write).
///
/// ```
/// use hexga_asset::prelude::*;
///
/// let a = AssetCow::from_value("hello".to_owned());
/// let mut b = a.clone();
/// // The same value: nothing was copied.
/// assert!(a.ptr_eq(&b));
///
/// // Copied when edited: the other clones don't change.
/// b.push_str(" world");
/// assert!(!a.ptr_eq(&b));
/// assert_eq!(*a, "hello");
/// assert_eq!(*b, "hello world");
/// ```
///
/// It has the logic of a [`File`]: the path of its file in a file system (the current one by default, see [`Fs`]), saved when it is
/// dropped if it was changed (the last clone dropped saves the value it shares, an edited clone saves its own).
/// Everything that changes it (what takes `&mut self`: [`DerefMut`], [`SetPath`], [`Saveable::save`]...) copies a shared value first,
/// except what has nothing to change (saving a value that is not dirty).
///
/// Unlike [`Asset`]:
/// - It is not shared by path: loading a file twice gives two independent values, and nothing is stored in the manager (see [`Assets`]).
/// - Reading it doesn't lock: it dereferences to its value.
/// - It can't be hot reloaded, because a clone can't see the change of another one: it is not [`HotReload`], and has no [`AutoSave`].
///
/// ```compile_fail,E0277
/// use hexga_asset::prelude::*;
///
/// fn hot_reload<T: HotReload>() {}
/// hot_reload::<AssetCow<String>>();
/// ```
///
/// The value has to be [`Clone`], to be copied.
pub struct AssetCow<T>
where
    T: Load + Save + Clone,
{
    inner: Arc<File<T>>,
}

/// Serialize the portable path (see [`GetPath`]) if it has one, otherwise the value (same as [`File`]).
#[cfg(feature = "serde")]
impl<T> Serialize for AssetCow<T>
where
    T: Load + Save + Clone + Serialize,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        File::serialize(&self.inner, serializer)
    }
}

/// Load the value in the current file system (see [`Fs`]) if a path was serialized, otherwise use the serialized value.
#[cfg(feature = "serde")]
impl<'de, T> Deserialize<'de> for AssetCow<T>
where
    T: Load + Save + Clone + for<'de2> Deserialize<'de2>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        File::<T>::deserialize(deserializer).map(Self::from_file)
    }
}

impl<T> AssetCow<T>
where
    T: Load + Save + Clone,
{
    /// Share this file: its value is copied when a clone is edited.
    pub fn from_file(file: File<T>) -> Self {
        Self { inner: Arc::new(file) }
    }

    /// The file. The value is copied if it is shared.
    pub fn into_file(self) -> File<T> {
        Arc::try_unwrap(self.inner).unwrap_or_else(|shared| File::clone(&shared))
    }

    /// The file to change: its value is copied first if it is shared.
    fn edit(&mut self) -> &mut File<T> {
        Arc::make_mut(&mut self.inner)
    }

    pub fn value(&self) -> &T {
        self.inner.value()
    }
    /// The value is copied first if it is shared.
    pub fn value_mut(&mut self) -> &mut T {
        self.edit().value_mut()
    }

    /// Extract the value without saving it. It is copied if it is shared.
    pub fn into_value(self) -> T {
        self.into_path_and_value().1
    }
    /// Extract the path and value without saving them. The value is copied if it is shared.
    ///
    /// The path is the one in its file system, with its extension: it can be used to create the value again in it.
    pub fn into_path_and_value(self) -> (Option<PathBuf>, T) {
        self.into_file().into_path_and_value()
    }
}

impl<T> Clone for AssetCow<T>
where
    T: Load + Save + Clone,
{
    fn clone(&self) -> Self {
        Self { inner: Arc::clone(&self.inner) }
    }
}

/// Cloning it only increment its reference count: the clones share the same value, until one of them is edited.
impl<T> CloneHandle for AssetCow<T> where T: Load + Save + Clone {}

impl<T> SharedCount for AssetCow<T>
where
    T: Load + Save + Clone,
{
    fn strong_count(&self) -> usize {
        self.inner.strong_count()
    }

    fn weak_count(&self) -> usize {
        self.inner.weak_count()
    }
}

impl<T> PtrEq for AssetCow<T>
where
    T: Load + Save + Clone,
{
    /// Return true if both share the same value.
    fn ptr_eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner)
    }
}

impl<T> From<File<T>> for AssetCow<T>
where
    T: Load + Save + Clone,
{
    fn from(file: File<T>) -> Self {
        Self::from_file(file)
    }
}

impl<T> From<T> for AssetCow<T>
where
    T: Load + Save + Clone,
{
    fn from(value: T) -> Self {
        Self::from_file(File::from(value))
    }
}

impl<T> Deref for AssetCow<T>
where
    T: Load + Save + Clone,
{
    type Target = T;
    fn deref(&self) -> &Self::Target {
        self.value()
    }
}
/// The value is copied first if it is shared, and it is marked as dirty.
impl<T> DerefMut for AssetCow<T>
where
    T: Load + Save + Clone,
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.value_mut()
    }
}

impl<T> Guarded<T> for AssetCow<T>
where
    T: Load + Save + Clone,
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

impl<T> Wrapper for AssetCow<T>
where
    T: Load + Save + Clone,
{
    type Inside = (Option<PathBuf>, T);
}
impl<T> WrapperNew for AssetCow<T>
where
    T: Load + Save + Clone,
{
    fn new_wrapper(value: Self::Inside) -> Self {
        Self::from_path_and_value(value.0, value.1)
    }
}
impl<T> WrapperTryIntoInner for AssetCow<T>
where
    T: Load + Save + Clone,
{
    /// `None` if it is shared.
    fn into_inner(self) -> Option<Self::Inside> {
        Some(Arc::into_inner(self.inner)?.into_path_and_value())
    }
}
impl<T> WrapperTryIntoInnerOrClone for AssetCow<T>
where
    T: Load + Save + Clone,
{
    fn into_inner_or_clone(self) -> Self::Inside {
        self.into_path_and_value()
    }
}

impl<T> Debug for AssetCow<T>
where
    T: Load + Save + Clone + Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("AssetCow").field("path", &self.get_path()).field("value", self.value()).field("fs", &self.current_fs_cwd()).finish()
    }
}
impl<T> Display for AssetCow<T>
where
    T: Load + Save + Clone + Display,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "AssetCow {}", self.value())?;
        if let Some(path) = self.get_path() {
            write!(f, " at {}", path.display())?;
        }
        Ok(())
    }
}

impl<T> Hash for AssetCow<T>
where
    T: Load + Save + Clone + Hash,
{
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.inner.hash(state);
    }
}
impl<T> Eq for AssetCow<T> where T: Load + Save + Clone + Eq {}
impl<T> PartialEq for AssetCow<T>
where
    T: Load + Save + Clone + PartialEq,
{
    /// The same file system, path and value.
    fn eq(&self, other: &Self) -> bool {
        self.ptr_eq(other) || self.inner == other.inner
    }
}

impl<T> std::fmt::Write for AssetCow<T>
where
    T: Load + Save + Clone + std::fmt::Write,
{
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.value_mut().write_str(s)
    }
}

impl<T> std::io::Write for AssetCow<T>
where
    T: Load + Save + Clone + std::io::Write,
{
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.value_mut().write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.value_mut().flush()
    }
}

impl<T> TimeLastChange for AssetCow<T>
where
    T: Load + Save + Clone,
{
    /// When the value was initialized (loaded) or mutated for the last time.
    fn last_change(&self) -> Time {
        self.inner.last_change()
    }
}

impl<T> IsDirty for AssetCow<T>
where
    T: Load + Save + Clone,
{
    fn is_dirty(&self) -> bool {
        self.inner.is_dirty()
    }
}
impl<T> SetDirty for AssetCow<T>
where
    T: Load + Save + Clone,
{
    /// A shared value is copied first, unless it is already like that.
    fn set_dirty(&mut self, used: bool) -> &mut Self {
        if self.is_dirty() != used {
            self.edit().set_dirty(used);
        }
        self
    }
}

impl<T> Saveable for AssetCow<T>
where
    T: Load + Save + Clone,
{
    /// Nothing is written (or copied) if the value is not dirty. A dirty value that is shared is copied first.
    fn save(&mut self) -> FileResult {
        if self.is_not_dirty() {
            return Ok(());
        }
        self.edit().save()
    }

    /// A shared value that is not dirty is not copied: there is no flag to change.
    fn save_forced(&mut self) -> FileResult {
        if self.is_not_dirty() {
            return self.inner.write();
        }
        self.edit().save_forced()
    }
}

impl<T> GetPath for AssetCow<T>
where
    T: Load + Save + Clone,
{
    /// In its file system (see [`GetFileSystem`]).
    fn get_path(&self) -> Option<PathBuf> {
        self.inner.get_path()
    }
}

/// The paths are in the file system of the value (checked by its sandbox, see [`CurrentWorkingDirectory`]).
///
/// The value is copied first if it is shared: the other clones keep their path. Like [`File`], it doesn't check if a file
/// (or another value) already use this path: when renaming, an existing file at the destination is overwritten.
impl<T> SetPath for AssetCow<T>
where
    T: Load + Save + Clone,
{
    fn set_path<P: AsRef<Path>>(&mut self, path: Option<P>) -> IoResult {
        self.edit().set_path(path)
    }

    fn rename_path<P: AsRef<Path>>(&mut self, to: P) -> IoResult {
        self.edit().rename_path(to)
    }
}

impl<T> GetFsCwd for AssetCow<T>
where
    T: Load + Save + Clone,
{
    /// The file system of the value.
    fn current_fs_cwd(&self) -> CurrentWorkingDirectory {
        self.inner.current_fs_cwd()
    }
}

/// The value is copied first if it is shared: the other clones keep their file system.
impl<T> SetFsCwd for AssetCow<T>
where
    T: Load + Save + Clone,
{
    fn set_current_fs_cwd(&mut self, fs: CurrentWorkingDirectory) -> Result<(), (CurrentWorkingDirectory, FileError)> {
        self.edit().set_current_fs_cwd(fs)
    }
}

impl<T> GetAutoResolve for AssetCow<T>
where
    T: Load + Save + Clone,
{
    /// Resolve its paths? Its own value, otherwise the global one (see [`Assets`]).
    fn auto_resolve(&self) -> bool {
        self.inner.auto_resolve()
    }
}

impl<T> SetAutoResolve for AssetCow<T>
where
    T: Load + Save + Clone,
{
    /// Only for this value, copied first if it is shared. `None`: use the global one (see [`Assets`]).
    fn set_auto_resolve(&mut self, resolve: Option<bool>) {
        self.edit().set_auto_resolve(resolve);
    }
}

impl<T> FileSystemLoadSave<T> for AssetCow<T>
where
    T: Load + Save + Clone,
{
    type Output = Self;

    fn from_path_and_fn<F>(path: Option<PathBuf>, init: F) -> FileResult<Self::Output>
    where
        F: FnOnce(IoInit<'_>) -> FileResult<T>,
    {
        <File<T> as FileSystemLoadSave<T>>::from_path_and_fn(path, init).map(Self::from_file)
    }

    fn try_from_path_and_value(path: Option<PathBuf>, value: T) -> FileResult<Self::Output> {
        <File<T> as FileSystemLoadSave<T>>::try_from_path_and_value(path, value).map(Self::from_file)
    }
}

/// Make an [`AssetCow`] from a value (see [`FileSystemLoadSave::from_path_and_value_in`]).
pub trait ToAssetCow: Load + Save + Clone {
    /// In the current file system (see [`Fs`]).
    fn to_asset_cow(self, path: impl Into<Option<PathBuf>>) -> AssetCow<Self> {
        AssetCow::from_path_and_value(path.into(), self)
    }
    /// See [`Self::to_asset_cow`], in this file system.
    fn to_asset_cow_in(self, path: impl Into<Option<PathBuf>>, fs: CurrentWorkingDirectory) -> AssetCow<Self> {
        Fs.scope_fn_with(fs, |_| self.to_asset_cow(path))
    }
}
impl<T> ToAssetCow for T where T: Load + Save + Clone {}
*/

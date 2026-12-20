use super::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::{OsStr, OsString},
    io::{Cursor, Seek, SeekFrom, Write},
    ops::Bound,
    path::Component,
    sync::{Arc, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard},
};

/// A file system in memory (RAM), saved to the file system `FS` when dropped ([`FsNone`] by default: never saved).
///
/// ```ignore
/// // Only in memory
/// let memory = FsMemory::default();
/// memory.write_bytes_at("notes.txt", b"buy milk")?;
///
/// // Written to the disk at `save/notes.txt` when dropped
/// let memory = FsMemory::new(FsCwd::with_current_dir(FsGlobal, "save"));
/// memory.write_bytes_at("notes.txt", b"buy milk")?;
/// ```
///
/// - Starts empty: it doesn't read `FS`.
/// - Saved at the same paths in `FS`. Only what it contains is written (and the files it saved, then removed, are removed):
///   the other files of `FS` are not touched. The times are not saved.
/// - [`Self::save`] saves it now, and returns the error (when dropped, the error is ignored).
/// - `a` and `/a` are the same file: the paths start at its root.
/// - Cloning it shares the same memory: it is saved when the last clone is dropped.
/// - An opened file is written to the memory when flushed or dropped: close it before the save.
/// - No symbolic link.
/// - Borrowed bytes (ex: `include_bytes!`, see [`embbed_dir!`](crate::embbed_dir)) are not copied when written,
///   and reading them gives them borrowed: never copied.
pub struct FsMemory<FS: FileSystemDyn = FsNone> {
    inner: Arc<Inner<FS>>,
}

struct Inner<FS: FileSystemDyn> {
    fs: FS,
    /// Shared with its opened files (they can't hold `FS`: it is not always [`Send`]).
    memory: Arc<Memory>,
}

/// Saved when the last clone is dropped.
impl<FS: FileSystemDyn> Drop for Inner<FS> {
    fn drop(&mut self) {
        let _ = save(&self.fs, &self.memory);
    }
}

impl<FS: FileSystemDyn> FsMemory<FS> {
    /// Empty, saved to `fs` when dropped.
    pub fn new(fs: FS) -> Self {
        Self {
            inner: Arc::new(Inner {
                fs,
                memory: Arc::new(RwLock::new(State::new())),
            }),
        }
    }

    /// The file system where it is saved.
    pub fn inner(&self) -> &FS {
        &self.inner.fs
    }

    /// Write it to the inner file system now (it is also saved when dropped). Nothing to do if it didn't change since the last save.
    ///
    /// The files removed from the memory since the last save are removed from the inner file system.
    /// On error, the other files are still saved, and the first error is returned.
    pub fn save(&self) -> IoResult {
        save(&self.inner.fs, &self.inner.memory)
    }


    fn state(&self) -> RwLockReadGuard<'_, State> {
        self.inner.memory.read().unwrap_or_else(PoisonError::into_inner)
    }
    fn state_mut(&self) -> RwLockWriteGuard<'_, State> {
        write(&self.inner.memory)
    }
}

/// Only in memory: never saved.
impl Default for FsMemory {
    fn default() -> Self {
        Self::new(FsNone)
    }
}

/// Share the same memory.
impl<FS: FileSystemDyn> Clone for FsMemory<FS> {
    fn clone(&self) -> Self {
        Self { inner: self.inner.clone_handle() }
    }
}
impl<FS: FileSystemDyn> CloneHandle for FsMemory<FS> {}

/// The same memory: see [`Arc::ptr_eq`].
impl<FS: FileSystemDyn> PartialEq for FsMemory<FS> {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner)
    }
}
impl<FS: FileSystemDyn> Eq for FsMemory<FS> {}
/// Hashed by address, like it is compared.
impl<FS: FileSystemDyn> Hash for FsMemory<FS> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (Arc::as_ptr(&self.inner) as *const ()).hash(state);
    }
}

impl<FS: FileSystemDyn> Debug for FsMemory<FS> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Without the root
        let len = self.state().nodes.len() - 1;
        f.debug_struct("FsMemory").field("fs", &self.inner.fs).field("len", &len).finish()
    }
}

impl<FS: FileSystemDyn> FileSystemDynRead for FsMemory<FS> {
    fn dyn_read_file_at(&self, path: &Path) -> IoResult<IoReadFile> {
        let bytes = self.state().file(&key(path)?)?.clone();
        Ok(Box::new(Cursor::new(bytes)))
    }
    /// Borrowed if it was written borrowed (ex: `include_bytes!`): not copied.
    fn dyn_read_bytes_at(&self, path: &Path) -> IoResult<Cow<'static, [u8]>> {
        Ok(self.state().file(&key(path)?)?.clone().into())
    }
    fn dyn_read_dir_at(&self, path: &Path) -> IoResult<IoReadDir> {
        let key = key(path)?;
        let state = self.state();
        state.check_dir(&key)?;
        let content: Vec<IoResult<PathBuf>> = state
            .descendants(&key)
            .filter(|child| child.parent() == Some(key.as_path()))
            .map(|child| Ok(rooted(child)))
            .collect();
        Ok(Box::new(content.into_iter()))
    }
    /// Fail: there is no symbolic link.
    fn dyn_read_link_at(&self, path: &Path) -> IoResult<PathBuf> {
        let key = key(path)?;
        self.state().node(&key)?;
        Err(IoError::new_with_path(IoErrorKind::InvalidInput, "Not a symbolic link", rooted(&key)))
    }
    fn dyn_metadata_at(&self, path: &Path) -> IoResult<IoMetadata> {
        let key = key(path)?;
        let state = self.state();
        let node = state.node(&key)?;
        let (file_kind, len) = match &node.content {
            Content::File(bytes) => (FileKind::File, bytes.len() as u64),
            Content::Dir => (FileKind::Dir, 0),
        };
        Ok(IoMetadata::new(Some(file_kind), len).with_created(node.created).with_modified(node.modified))
    }
    fn dyn_try_exist_at(&self, path: &Path) -> IoResult<bool> {
        Ok(self.state().nodes.contains_key(&key(path)?))
    }
    /// The root: `a` and `/a` are the same file.
    fn dyn_default_dir(&self) -> &Path {
        Path::new("/")
    }
    /// From the root, `/` separated (ex: `/dir/a.txt`).
    fn dyn_canonicalize(&self, path: &Path) -> IoResult<PathBuf> {
        Ok(rooted(&key(path)?))
    }
}

impl<FS: FileSystemDyn> FileSystemDynWrite for FsMemory<FS> {
    fn dyn_create_file_at(&self, path: &Path) -> IoResult<IoWriteFile> {
        let key = key(path)?;
        self.state_mut().set_file(&key, Bytes::from(Vec::new()))?;
        Ok(Box::new(MemoryFile::new(self.inner.memory.clone_handle(), key, Vec::new(), false)))
    }
    fn dyn_append_file_at(&self, path: &Path) -> IoResult<IoWriteFile> {
        let key = key(path)?;
        let mut state = self.state_mut();
        let bytes = match state.nodes.contains_key(&key) {
            true => state.file(&key)?.to_vec(),
            false => {
                state.set_file(&key, Bytes::from(Vec::new()))?;
                Vec::new()
            }
        };
        drop(state);
        Ok(Box::new(MemoryFile::new(self.inner.memory.clone_handle(), key, bytes, true)))
    }
    fn dyn_write_bytes_at(&self, path: &Path, value: Cow<'static, [u8]>) -> IoResult {
        let key = key(path)?;
        let mut state = self.state_mut();
        // Only if missing, like the default implementation: a file in the way is removed
        if let Some(parent) = key.parent()
            && !state.nodes.contains_key(parent)
        {
            state.create_dir(parent);
        }
        state.set_file(&key, Bytes::from(value))
    }
    fn dyn_create_dir(&self, path: &Path) -> IoResult {
        self.state_mut().create_dir(&key(path)?);
        Ok(())
    }
    /// The root stays, empty.
    fn dyn_remove_at(&self, path: &Path) -> IoResult {
        self.state_mut().remove(&key(path)?);
        Ok(())
    }
    fn dyn_move_to_at(&self, from: &Path, to: &Path) -> IoResult {
        self.state_mut().move_to(&key(from)?, &key(to)?)
    }
    fn dyn_set_creation_time_at(&self, path: &Path, time: SystemTime) -> IoResult {
        self.state_mut().node_mut(&key(path)?)?.created = Some(time);
        Ok(())
    }
    fn dyn_set_modification_time_at(&self, path: &Path, time: SystemTime) -> IoResult {
        self.state_mut().node_mut(&key(path)?)?.modified = Some(time);
        Ok(())
    }
}

/// The memory of a [`FsMemory`], shared with its opened files.
type Memory = RwLock<State>;

fn write(memory: &Memory) -> RwLockWriteGuard<'_, State> {
    memory.write().unwrap_or_else(PoisonError::into_inner)
}

/// What the memory contains.
struct State {
    /// By path relative to the root (see [`key`]). The root is the empty path: always a directory.
    /// Sorted: the content of a directory is right after it.
    nodes: BTreeMap<PathBuf, Node>,
    /// The files written by the previous saves: removed from the saved file system if they are not a file anymore.
    saved: BTreeSet<PathBuf>,
    /// Changed since the last save.
    dirty: bool,
}

#[derive(Clone)]
struct Node {
    content: Content,
    created: Option<SystemTime>,
    modified: Option<SystemTime>,
}

#[derive(Clone)]
enum Content {
    File(Bytes),
    Dir,
}

/// The content of a file in memory: cheap to clone.
#[derive(Clone)]
enum Bytes {
    /// Interned borrowed (ex: embedded in the binary): never copied.
    Static(&'static [u8]),
    Shared(Arc<[u8]>),
}

impl Deref for Bytes {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        match self {
            Bytes::Static(bytes) => bytes,
            Bytes::Shared(bytes) => bytes,
        }
    }
}
impl AsRef<[u8]> for Bytes {
    fn as_ref(&self) -> &[u8] {
        self
    }
}
impl From<&[u8]> for Bytes {
    fn from(bytes: &[u8]) -> Self {
        Bytes::Shared(Arc::from(bytes))
    }
}
impl From<Vec<u8>> for Bytes {
    fn from(bytes: Vec<u8>) -> Self {
        Bytes::Shared(Arc::from(bytes))
    }
}
/// Borrowed bytes stay borrowed.
impl From<Cow<'static, [u8]>> for Bytes {
    fn from(bytes: Cow<'static, [u8]>) -> Self {
        match bytes {
            Cow::Borrowed(bytes) => Bytes::Static(bytes),
            Cow::Owned(bytes) => bytes.into(),
        }
    }
}
/// Static bytes stay borrowed, shared ones are copied.
impl From<Bytes> for Cow<'static, [u8]> {
    fn from(bytes: Bytes) -> Self {
        match bytes {
            Bytes::Static(bytes) => Cow::Borrowed(bytes),
            Bytes::Shared(bytes) => Cow::Owned(bytes.to_vec()),
        }
    }
}

impl Node {
    /// Created now.
    fn new(content: Content) -> Self {
        let now = now();
        Self {
            content,
            created: now,
            modified: now,
        }
    }

    fn is_file(&self) -> bool {
        matches!(self.content, Content::File(_))
    }
}

impl State {
    fn new() -> Self {
        Self {
            nodes: BTreeMap::from([(PathBuf::new(), Node::new(Content::Dir))]),
            saved: BTreeSet::new(),
            dirty: false,
        }
    }

    fn node(&self, key: &Path) -> IoResult<&Node> {
        self.nodes.get(key).ok_or_else(|| not_found(key))
    }
    fn node_mut(&mut self, key: &Path) -> IoResult<&mut Node> {
        self.nodes.get_mut(key).ok_or_else(|| not_found(key))
    }

    fn file(&self, key: &Path) -> IoResult<&Bytes> {
        match &self.node(key)?.content {
            Content::File(bytes) => Ok(bytes),
            Content::Dir => Err(IoError::new_with_path(IoErrorKind::IsADirectory, "Is a directory", rooted(key))),
        }
    }

    /// Fail if it is not an existing directory.
    fn check_dir(&self, key: &Path) -> IoResult {
        match self.node(key)?.content {
            Content::Dir => Ok(()),
            Content::File(_) => Err(IoError::new_with_path(IoErrorKind::NotADirectory, "Not a directory", rooted(key))),
        }
    }

    /// Fail if its parent is not an existing directory.
    fn check_parent(&self, key: &Path) -> IoResult {
        match key.parent() {
            Some(parent) => self.check_dir(parent),
            None => Err(IoError::new_with_path(IoErrorKind::InvalidInput, "The root", rooted(key))),
        }
    }

    /// Everything inside of the directory, recursively, the parents first. Empty if it is a file.
    fn descendants<'a>(&'a self, key: &'a Path) -> impl Iterator<Item = &'a PathBuf> + 'a {
        self.nodes
            .range::<Path, _>((Bound::Excluded(key), Bound::Unbounded))
            .map(|(child, _)| child)
            .take_while(move |child| child.starts_with(key))
    }

    /// Replace the content of the file, or create it. Its parent must be a directory.
    fn set_file(&mut self, key: &Path, bytes: Bytes) -> IoResult {
        match self.nodes.get_mut(key) {
            Some(Node { content: Content::Dir, .. }) => {
                return Err(IoError::new_with_path(IoErrorKind::IsADirectory, "Is a directory", rooted(key)));
            }
            Some(node) => {
                node.content = Content::File(bytes);
                node.modified = now();
            }
            None => {
                self.check_parent(key)?;
                self.nodes.insert(key.to_path_buf(), Node::new(Content::File(bytes)));
            }
        }
        self.dirty = true;
        Ok(())
    }

    /// Create the directory and its missing parents. A file in the way is removed.
    fn create_dir(&mut self, key: &Path) {
        let ancestors: Vec<&Path> = key.ancestors().collect();
        // From the root
        for dir in ancestors.into_iter().rev() {
            if !matches!(self.nodes.get(dir), Some(Node { content: Content::Dir, .. })) {
                self.nodes.insert(dir.to_path_buf(), Node::new(Content::Dir));
                self.dirty = true;
            }
        }
    }


    /// Remove the file, or the directory and its content. The root stays, empty.
    fn remove(&mut self, key: &Path) {
        let removed: Vec<PathBuf> = self.descendants(key).cloned().collect();
        let is_root = key.as_os_str().is_empty();
        if !removed.is_empty() || (!is_root && self.nodes.contains_key(key)) {
            self.dirty = true;
        }
        for path in removed {
            self.nodes.remove(&path);
        }
        if !is_root {
            self.nodes.remove(key);
        }
    }

    /// Move the file or directory, replacing the destination. The parent of the destination must be a directory.
    fn move_to(&mut self, from: &Path, to: &Path) -> IoResult {
        self.node(from)?;
        if from == to {
            return Ok(());
        }
        if to.starts_with(from) || from.starts_with(to) {
            return Err(IoError::new_with_path(IoErrorKind::InvalidInput, "Can't move inside of itself", rooted(to)));
        }
        self.check_parent(to)?;
        self.remove(to);
        let moved: Vec<PathBuf> = std::iter::once(from.to_path_buf()).chain(self.descendants(from).cloned()).collect();
        for old in moved {
            let Some(node) = self.nodes.remove(&old) else { continue };
            let new = match old.strip_prefix(from) {
                Ok(relative) if !relative.as_os_str().is_empty() => to.join(relative),
                _ => to.to_path_buf(),
            };
            self.nodes.insert(new, node);
        }
        self.dirty = true;
        Ok(())
    }
}

/// Write the memory to `fs`, if it changed since the last save (see [`FsMemory::save`]).
fn save<FS: FileSystemDyn>(fs: &FS, memory: &Memory) -> IoResult {
    // Written without the lock: it can be used during the save
    let (nodes, saved) = {
        let mut state = write(memory);
        if !state.dirty {
            return Ok(());
        }
        state.dirty = false;
        (state.nodes.clone(), std::mem::take(&mut state.saved))
    };

    let mut result = Ok(());
    let mut now_saved = BTreeSet::new();
    // Only the files it saved before: the other files of `fs` are not touched
    for key in saved {
        if nodes.get(&key).is_some_and(Node::is_file) {
            continue;
        }
        if let Err(error) = fs.dyn_remove_at(&key) {
            now_saved.insert(key);
            result = result.and(Err(error));
        }
    }
    // Sorted: a directory is created before its content. Without the root
    for (key, node) in nodes.iter().skip(1) {
        let written = match &node.content {
            Content::Dir => fs.dyn_create_dir(key),
            Content::File(bytes) => fs.dyn_write_bytes_at(key, bytes.clone().into()),
        };
        match written {
            Ok(()) if node.is_file() => {
                now_saved.insert(key.clone());
            }
            Ok(()) => {}
            Err(error) => result = result.and(Err(error)),
        }
    }

    let mut state = write(memory);
    state.saved.extend(now_saved);
    if result.is_err() {
        state.dirty = true;
    }
    result
}

/// A file of a [`FsMemory`] opened to write it: written to the memory when flushed or dropped.
struct MemoryFile {
    memory: Arc<Memory>,
    key: PathBuf,
    bytes: Cursor<Vec<u8>>,
    /// Always write at the end.
    append: bool,
    /// Written since the last flush.
    changed: bool,
}

impl MemoryFile {
    /// At the end of `bytes`.
    fn new(memory: Arc<Memory>, key: PathBuf, bytes: Vec<u8>, append: bool) -> Self {
        let end = bytes.len() as u64;
        let mut bytes = Cursor::new(bytes);
        bytes.set_position(end);
        Self {
            memory,
            key,
            bytes,
            append,
            changed: false,
        }
    }

    /// Only if it is still a file: if it was removed (or moved) while it is open, what is written is lost.
    fn commit(&mut self) {
        if !std::mem::take(&mut self.changed) {
            return;
        }
        let mut guard = write(&self.memory);
        let state = &mut *guard;
        if let Some(node) = state.nodes.get_mut(&self.key)
            && node.is_file()
        {
            node.content = Content::File(Bytes::from(self.bytes.get_ref().as_slice()));
            node.modified = now();
            state.dirty = true;
        }
    }
}

impl Write for MemoryFile {
    fn write(&mut self, buf: &[u8]) -> IoResult<usize> {
        if self.append {
            self.bytes.seek(SeekFrom::End(0))?;
        }
        self.changed = true;
        self.bytes.write(buf)
    }
    fn flush(&mut self) -> IoResult {
        self.commit();
        Ok(())
    }
}
impl Seek for MemoryFile {
    fn seek(&mut self, pos: SeekFrom) -> IoResult<u64> {
        self.bytes.seek(pos)
    }
}
impl Drop for MemoryFile {
    fn drop(&mut self) {
        self.commit();
    }
}

/// The path relative to the root: `a`, `/a` and `./a` are the same. Fail if a `..` goes above the root.
///
/// A path of Windows is the same on every platform: `C:\a\b` is `a/b`, also on the web, where `\` is not a separator
/// (see [`embedded_path`]).
fn key(path: &Path) -> IoResult<PathBuf> {
    let mut key = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Prefix(_) | Component::RootDir | Component::CurDir => {}
            Component::ParentDir => {
                if !key.pop() {
                    return Err(NormalizeError.into());
                }
            }
            // On Windows, `components` already splits it.
            #[cfg(not(windows))]
            Component::Normal(name) if name.to_str().is_some_and(|name| name.contains('\\') || is_windows_drive(name)) => {
                push_windows_names(&mut key, name.to_str().unwrap_or_default())?
            }
            Component::Normal(name) => key.push(name),
        }
    }
    Ok(key)
}

/// Pushes the names of a path of Windows (`\` separated): a drive (`C:`) is the root.
#[cfg_attr(windows, allow(dead_code))]
fn push_windows_names(key: &mut PathBuf, path: &str) -> IoResult {
    for name in path.split('\\') {
        match name {
            "" | "." => {}
            ".." => {
                if !key.pop() {
                    return Err(NormalizeError.into());
                }
            }
            name if is_windows_drive(name) => *key = PathBuf::new(),
            name => key.push(name),
        }
    }
    Ok(())
}

/// The path from the root, `/` separated (ex: `/dir/a.txt`).
fn rooted(key: &Path) -> PathBuf {
    let mut rooted = OsString::from("/");
    for (idx, name) in key.iter().enumerate() {
        if idx != 0 {
            rooted.push("/");
        }
        rooted.push(name);
    }
    PathBuf::from(rooted)
}

fn not_found(key: &Path) -> IoError {
    IoError::new_with_path(IoErrorKind::NotFound, "No such file or directory", rooted(key))
}

/// Now (also on the web: see [`SystemTime`]).
fn now() -> Option<SystemTime> {
    Some(SystemTime::now())
}

#[cfg(test)]
mod tests {
    use super::*;
    use hexga_time::prelude::*;

    #[test]
    fn a_path_of_windows_has_its_names_on_every_platform() {
        let mut key = PathBuf::from("web");
        push_windows_names(&mut key, r"game\asset\..\larry.png").unwrap();
        assert_eq!(key, Path::new("web/game/larry.png"));
        push_windows_names(&mut key, r"D:\game\asset").unwrap();
        assert_eq!(key, Path::new("game/asset"));
        assert!(push_windows_names(&mut PathBuf::new(), r"..\a").is_err());

        let fs = FsMemory::default();
        fs.dyn_write_bytes_at(Path::new("/game/asset/larry.png"), Cow::Borrowed(b"larry")).unwrap();
        assert_eq!(&*fs.dyn_read_bytes_at(Path::new(r"D:\game\asset\larry.png")).unwrap(), b"larry");
    }

    #[test]
    fn free_path_never_replaces_a_file() {
        let memory = FsMemory::default();
        assert_eq!(memory.free_path_incremented_at("dir/export.tsv").unwrap(), Path::new("dir/export.tsv"));
        memory.write_bytes_at("dir/export.tsv", b"0").unwrap();
        assert_eq!(memory.free_path_incremented_at("dir/export.tsv").unwrap(), Path::new("dir/export_1.tsv"));
        memory.write_bytes_at("dir/export_1.tsv", b"1").unwrap();
        assert_eq!(memory.free_path_incremented_at("dir/export.tsv").unwrap(), Path::new("dir/export_2.tsv"));
        memory.write_bytes_at("dir/notes", b"").unwrap();
        assert_eq!(memory.free_path_incremented_at("dir/notes").unwrap(), Path::new("dir/notes_1"));

        // Named after the launch, then incremented.
        let launch = TimeOf::<f64>::launch_since_unix_epoch().to_utc_path_name();
        let log = memory.free_path_launch_time_at("logs", "log").unwrap();
        assert_eq!(log, Path::new("logs").join(format!("{launch}.log")));
        memory.write_bytes_at(&log, b"").unwrap();
        assert_eq!(memory.free_path_launch_time_at("logs", "log").unwrap(), Path::new("logs").join(format!("{launch}_1.log")));
        // No extension: a directory.
        assert_eq!(memory.free_path_launch_time_at("exports", "").unwrap(), Path::new("exports").join(&launch));
        assert_eq!(memory.free_path_now_at("shots", "png").unwrap().extension().unwrap(), "png");
    }

    #[test]
    fn read_and_write_in_memory() {
        let memory = FsMemory::default();
        memory.write_bytes_at("dir/a.txt", b"hello").unwrap();
        // `a`, `/a` and `./a` are the same
        assert_eq!(memory.read_bytes_at("/dir/a.txt").unwrap().as_ref(), b"hello");
        assert_eq!(memory.read_bytes("./dir/a").unwrap().as_ref(), b"hello");
        assert_eq!(memory.file_type_at("dir").unwrap(), Some(FileKind::Dir));
        assert_eq!(memory.metadata_at("dir/a.txt").unwrap().len(), 5);
        assert_eq!(memory.canonicalize_at("dir/../dir/a.txt").unwrap(), Path::new("/dir/a.txt"));
        assert!(memory.read_bytes_at("../a.txt").is_err());

        // Opened files
        let mut file = memory.append_file_at("dir/a.txt").unwrap();
        file.write_all(b" world").unwrap();
        drop(file);
        let mut text = String::new();
        std::io::Read::read_to_string(&mut memory.read_file_at("dir/a.txt").unwrap(), &mut text).unwrap();
        assert_eq!(text, "hello world");

        // The parent must exist
        assert_eq!(memory.create_file_at("missing/b.txt").err().unwrap().kind(), IoErrorKind::NotFound);
        assert_eq!(memory.read_bytes_at("dir").unwrap_err().kind(), IoErrorKind::IsADirectory);

        memory.move_to_at("dir", "moved").unwrap();
        let content: Vec<PathBuf> = memory.read_dir_at("/").unwrap().map(Result::unwrap).collect();
        assert_eq!(content, vec![PathBuf::from("/moved")]);
        assert!(memory.exist_at("moved/a.txt") && !memory.exist_at("dir/a.txt"));
        // As the file system of the thread: a clone share the same memory
        Fs.scope_fn_with(FileSystem::new(memory.clone()), |_| Fs.write_bytes_at("moved/b.txt", b"b")).unwrap();
        assert!(memory.exist_at("moved/b.txt"));
        // Nothing to save to
        assert_eq!(memory.save().unwrap_err().kind(), IoErrorKind::Unsupported);

        memory.remove_at("moved").unwrap();
        assert_eq!(memory.read_dir_at("/").unwrap().count(), 0);
    }

    #[test]
    fn saved_when_dropped() {
        let dir = PathBuf::from("_tmp").join("hexga_io_tests").join("memory");
        let _ = std::fs::remove_dir_all(&dir);
        let disk = || CurrentWorkingDirectory::<FsGlobal>::with_current_dir(FsGlobal, &dir);

        let memory = FsMemory::new(disk());
        memory.write_bytes_at("a.txt", b"a").unwrap();
        memory.write_bytes_at("sub/b.txt", b"b").unwrap();
        memory.create_dir("empty").unwrap();
        // Nothing is written before
        assert!(!dir.exists());
        memory.save().unwrap();
        assert_eq!(std::fs::read(dir.join("sub").join("b.txt")).unwrap(), b"b");

        // A file it saved, then removed: removed when saved again. The other files are not touched
        std::fs::write(dir.join("other.txt"), "other").unwrap();
        memory.remove_at("a.txt").unwrap();
        memory.write_bytes_at("sub/b.txt", b"changed").unwrap();
        drop(memory);
        assert!(!dir.join("a.txt").exists());
        assert!(dir.join("empty").is_dir());
        assert_eq!(std::fs::read(dir.join("sub").join("b.txt")).unwrap(), b"changed");
        assert_eq!(std::fs::read(dir.join("other.txt")).unwrap(), b"other");
    }
}

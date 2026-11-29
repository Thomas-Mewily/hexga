use super::*;
use hexga_core::intern::InternedPath;
use std::{
    cell::RefCell,
    marker::PhantomData,
    sync::{Arc, LazyLock},
    time::SystemTime,
};

thread_local! {
    /// The cursors begun on this thread: the last one is the current one.
    static STACK: RefCell<Vec<FsCursor>> = const { RefCell::new(Vec::new()) };
}

static GLOBAL: LazyLock<FsCursor> = LazyLock::new(|| FsCursor::new(Arc::new(Io)));

/// A file system inside a sandbox (see [`IoSandboxOf`]): it is itself a [`FileSystem`].
///
/// The root of the sandbox is invisible: all its paths are relative to the root (`a` and `/a` are the same),
/// and the paths it returns start with `/`.
/// Every operation check that its path stay inside the root, even with a symbolic link
/// (after the extension is resolved: the resolved file can be a link).
///
/// Two sandboxed file systems are equal if their file system and their sandbox are equal.
#[derive(Clone, Debug)]
pub struct SandboxedFileSystem {
    fs: FS,
    sandbox: IoSandboxInternedPath,
}

impl PartialEq for SandboxedFileSystem {
    fn eq(&self, other: &Self) -> bool {
        *self.fs == *other.fs && self.sandbox == other.sandbox
    }
}
impl Eq for SandboxedFileSystem {}
impl Hash for SandboxedFileSystem {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (*self.fs).hash(state);
        self.sandbox.hash(state);
    }
}

/// Cloning it only clone an [`Arc`] and an interned sandbox.
impl Handle for SandboxedFileSystem {}

impl SandboxedFileSystem {
    pub fn new<F: FileSystem, S: Into<IoSandboxInternedPath>>(fs: F, sandbox: S) -> Self {
        Self::from_arc(Arc::new(fs), sandbox)
    }

    pub fn from_arc<S: Into<IoSandboxInternedPath>>(fs: FS, sandbox: S) -> Self {
        Self { fs, sandbox: sandbox.into() }
    }

    /// The disk ([`Io`]), inside the folder of the exe (see [`Io::path_exe_dir`]).
    ///
    /// If the exe can't be found, every operation fail.
    pub fn exe() -> Self {
        Self::new(Io, IoSandboxPathBuf { root: or_invalid(Io::path_exe_dir()) })
    }

    /// The disk ([`Io`]), inside the `data` folder next to the exe (see [`IoSandboxPathBuf::data`]).
    pub fn data() -> Self {
        Self::new(Io, IoSandboxPathBuf::data())
    }

    pub fn sandbox(&self) -> &IoSandboxInternedPath {
        &self.sandbox
    }

    /// The file system that is sandboxed.
    pub fn inner(&self) -> &FS {
        &self.fs
    }

    fn is_unrestricted(&self) -> bool {
        self.sandbox.root.as_os_str().is_empty()
    }

    /// The path of the inner file system. Not checked.
    fn inner_path(&self, path: &Path) -> PathBuf {
        match self.is_unrestricted() {
            true => path.to_path_buf(),
            false => self.sandbox.root.join(without_anchor(path)),
        }
    }

    /// Fail with [`IoErrorKind::PermissionDenied`] if the path of the inner file system is outside of the root,
    /// even with a symbolic link.
    fn check(&self, inner: &Path) -> IoResult {
        if self.is_unrestricted() {
            return Ok(());
        }
        let path = self.fs.normalize_lexically(inner)?;
        let root = self.fs.normalize_lexically(&*self.sandbox.root)?;
        let inside = path.starts_with(&root)
            && match (self.fs.dyn_canonicalize(&path), self.fs.dyn_canonicalize(&root)) {
                (Ok(path), Ok(root)) => path.starts_with(root),
                _ => false,
            };
        match inside {
            true => Ok(()),
            false => Err(IoError::new(IoErrorKind::PermissionDenied, "The path is outside of the sandbox")),
        }
    }

    /// The path of the inner file system, canonicalized and checked (see [`Self::check`]).
    fn checked(&self, path: &Path) -> IoResult<PathBuf> {
        let inner = self.fs.normalize_lexically(self.inner_path(path))?;
        self.check(&inner)?;
        Ok(inner)
    }

    /// The path in the sandbox of a path of the inner file system: starting with `/` (the root).
    fn local(&self, inner: &Path) -> PathBuf {
        if self.is_unrestricted() {
            return inner.to_path_buf();
        }
        let (Ok(path), Ok(root)) = (self.fs.normalize_lexically(inner), self.fs.normalize_lexically(&*self.sandbox.root)) else {
            return inner.to_path_buf();
        };
        match path.strip_prefix(&root) {
            Ok(relative) => Path::new("/").join(relative),
            Err(_) => path,
        }
    }
}

impl FileSystemDynRead for SandboxedFileSystem {
    fn dyn_read_bytes_at(&self, path: &Path) -> IoResult<Cow<'static, [u8]>> {
        self.fs.dyn_read_bytes_at(&self.checked(path)?)
    }
    fn dyn_read_dir_at(&self, path: &Path) -> IoResult<Vec<IoResult<PathBuf>>> {
        let content = self.fs.dyn_read_dir_at(&self.checked(path)?)?;
        Ok(content.into_iter().map(|p| p.map(|p| self.local(&p))).collect())
    }
    /// A relative target is the same inside the sandbox. An absolute target is a path in the sandbox:
    /// fail with [`IoErrorKind::PermissionDenied`] if it is outside, instead of revealing the real path.
    fn dyn_read_link_at(&self, path: &Path) -> IoResult<PathBuf> {
        let target = self.fs.dyn_read_link_at(&self.checked(path)?)?;
        if self.is_unrestricted() || !is_anchored(&target) {
            return Ok(target);
        }
        let target = self.fs.normalize_lexically(&target)?;
        let root = self.fs.normalize_lexically(&*self.sandbox.root)?;
        match target.strip_prefix(&root) {
            Ok(relative) => Ok(Path::new("/").join(relative)),
            Err(_) => Err(IoError::new(IoErrorKind::PermissionDenied, "The link point outside of the sandbox")),
        }
    }
    fn dyn_file_type_at(&self, path: &Path) -> IoResult<FileType> {
        self.fs.dyn_file_type_at(&self.checked(path)?)
    }
    fn dyn_modified_at(&self, path: &Path) -> IoResult<SystemTime> {
        self.fs.dyn_modified_at(&self.checked(path)?)
    }
    fn dyn_resolve_paths(&self, path: &Path) -> IoResult<Vec<PathBuf>> {
        let paths = self.fs.dyn_resolve_paths(&self.checked(path)?)?;
        Ok(paths.iter().map(|p| self.local(p)).collect())
    }
    /// Relative to the root: `a` and `/a` are the same.
    /// Checked (see [`Self::check`]): fail with [`IoErrorKind::PermissionDenied`] if it is outside of the root, even with a symbolic link.
    fn dyn_absolute(&self, path: &Path) -> IoResult<PathBuf> {
        Ok(self.local(&self.checked(path)?))
    }
    fn dyn_canonicalize(&self, path: &Path) -> IoResult<PathBuf> {
        // Checked: the real path is inside the real root
        let real = self.fs.dyn_canonicalize(&self.checked(path)?)?;
        if self.is_unrestricted() {
            return Ok(real);
        }
        let root = self.fs.dyn_canonicalize(&self.sandbox.root)?;
        match real.strip_prefix(&root) {
            Ok(relative) => Ok(Path::new("/").join(relative)),
            Err(_) => Err(IoError::new(IoErrorKind::PermissionDenied, "The path is outside of the sandbox")),
        }
    }
    fn dyn_try_exist_at(&self, path: &Path) -> IoResult<bool> {
        self.fs.dyn_try_exist_at(&self.checked(path)?)
    }
}

impl FileSystemDynWrite for SandboxedFileSystem {
    fn dyn_write_bytes_at(&self, path: &Path, value: &[u8]) -> IoResult {
        self.fs.dyn_write_bytes_at(&self.checked(path)?, value)
    }
    fn dyn_create_dir(&self, path: &Path) -> IoResult {
        self.fs.dyn_create_dir(&self.checked(path)?)
    }
    fn dyn_remove_at(&self, path: &Path) -> IoResult {
        self.fs.dyn_remove_at(&self.checked(path)?)
    }
    fn dyn_rename_at(&self, from: &Path, to: &Path) -> IoResult {
        self.fs.dyn_rename_at(&self.checked(from)?, &self.checked(to)?)
    }
    fn dyn_set_modified_at(&self, path: &Path, time: SystemTime) -> IoResult {
        self.fs.dyn_set_modified_at(&self.checked(path)?, time)
    }
}

/// A position in a file system: the file system, and a current directory in it (like [`std::env::current_dir`]).
///
/// It is itself a [`FileSystem`]: the relative paths are relative to the current directory.
/// An empty current directory is the default one of the file system (for [`Io`]: the current directory of the process).
///
/// The [current](Fs::current) one of the thread is used by default.
#[derive(Clone, Debug)]
pub struct FsCursor {
    fs: FS,
    current_dir: InternedPath,
}

impl PartialEq for FsCursor {
    fn eq(&self, other: &Self) -> bool {
        *self.fs == *other.fs && self.current_dir == other.current_dir
    }
}
impl Eq for FsCursor {}
impl Hash for FsCursor {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (*self.fs).hash(state);
        self.current_dir.hash(state);
    }
}

/// Cloning it only clone an [`Arc`] and an interned path.
impl Handle for FsCursor {}

impl FsCursor {
    /// At the default current directory of the file system.
    pub fn new(fs: FS) -> Self {
        Self::with_current_dir(fs, InternedPath::default())
    }

    /// At the default current directory of the file system.
    pub fn from_fs<F: FileSystem>(fs: F) -> Self {
        Self::new(Arc::new(fs))
    }

    pub fn with_current_dir(fs: FS, current_dir: InternedPath) -> Self {
        Self { fs, current_dir }
    }

    pub fn fs(&self) -> &FS {
        &self.fs
    }

    /// A path of the file system. Empty: the default current directory of the file system.
    pub fn current_dir(&self) -> &InternedPath {
        &self.current_dir
    }

    /// The path in the file system: relative paths are relative to the current directory. Not canonicalized.
    pub fn join(&self, path: &Path) -> PathBuf {
        if self.current_dir.as_os_str().is_empty() || is_anchored(path) {
            return path.to_path_buf();
        }
        self.current_dir.join(path)
    }

    /// Change the current directory, relative to the current one. It must be an existing directory.
    pub fn set_current_dir<P: AsRef<Path>>(&mut self, path: P) -> IoResult {
        let path = self.fs.normalize_lexically(self.join(path.as_ref()))?;
        if self.fs.dyn_file_type_at(&path)? != Some(FileKind::Dir) {
            return Err(IoError::new_with_path(IoErrorKind::NotADirectory, "Not a directory", path));
        }
        self.current_dir = InternedPath::from(path);
        Ok(())
    }

    /// The same file system, sandboxed at `root` (see [`Fs::sandbox_root`]), with the current directory at the new root.
    ///
    /// `root` is relative to the current directory if it starts with `.` or `..`, otherwise to the root of the file system.
    pub fn sandboxed(&self, root: &Path) -> Self {
        let root = if is_dotted(root) { self.join(root) } else { root.to_path_buf() };
        let root = self.fs.normalize_lexically(&root).unwrap_or(root);
        Self::with_current_dir(Arc::new(SandboxedFileSystem::from_arc(self.fs.clone_handle(), IoSandboxPathBuf { root })), InternedPath::from(Path::new("/")))
    }
}

impl FileSystemDynRead for FsCursor {
    fn dyn_read_bytes_at(&self, path: &Path) -> IoResult<Cow<'static, [u8]>> {
        self.fs.dyn_read_bytes_at(&self.join(path))
    }
    fn dyn_read_dir_at(&self, path: &Path) -> IoResult<Vec<IoResult<PathBuf>>> {
        self.fs.dyn_read_dir_at(&self.join(path))
    }
    fn dyn_read_link_at(&self, path: &Path) -> IoResult<PathBuf> {
        self.fs.dyn_read_link_at(&self.join(path))
    }
    fn dyn_file_type_at(&self, path: &Path) -> IoResult<FileType> {
        self.fs.dyn_file_type_at(&self.join(path))
    }
    fn dyn_modified_at(&self, path: &Path) -> IoResult<SystemTime> {
        self.fs.dyn_modified_at(&self.join(path))
    }
    fn dyn_resolve_paths(&self, path: &Path) -> IoResult<Vec<PathBuf>> {
        self.fs.dyn_resolve_paths(&self.join(path))
    }
    fn dyn_absolute(&self, path: &Path) -> IoResult<PathBuf> {
        self.fs.dyn_absolute(&self.join(path))
    }
    fn dyn_canonicalize(&self, path: &Path) -> IoResult<PathBuf> {
        self.fs.dyn_canonicalize(&self.join(path))
    }
    fn dyn_try_exist_at(&self, path: &Path) -> IoResult<bool> {
        self.fs.dyn_try_exist_at(&self.join(path))
    }
}

impl FileSystemDynWrite for FsCursor {
    fn dyn_write_bytes_at(&self, path: &Path, value: &[u8]) -> IoResult {
        self.fs.dyn_write_bytes_at(&self.join(path), value)
    }
    fn dyn_create_dir(&self, path: &Path) -> IoResult {
        self.fs.dyn_create_dir(&self.join(path))
    }
    fn dyn_remove_at(&self, path: &Path) -> IoResult {
        self.fs.dyn_remove_at(&self.join(path))
    }
    fn dyn_rename_at(&self, from: &Path, to: &Path) -> IoResult {
        self.fs.dyn_rename_at(&self.join(from), &self.join(to))
    }
    fn dyn_set_modified_at(&self, path: &Path, time: SystemTime) -> IoResult {
        self.fs.dyn_set_modified_at(&self.join(path), time)
    }
}

/// Make it the [current](Fs::current) cursor of this thread, until [`Scoped::end`].
impl Scoped for FsCursor {
    fn begin(&mut self) {
        Fs.begin(self.clone_handle());
    }

    /// The previous cursor is restored when the scope ends, even if `f` panics.
    fn scope<F, R>(&mut self, f: F) -> R
    where
        F: FnOnce() -> R,
    {
        Fs.scope(self.clone_handle(), f)
    }

    fn end(&mut self) {
        Fs.end();
    }
}

/// The swappable file system of the current thread, **used by default** when no file system is given
/// (ex: to load and save, or to deserialize an asset). It can be sandboxed.
///
/// It is a [`FsCursor`]: a file system ([`Io`], the disk, by default) and a current directory in it.
/// Unlike [`Io`] (always the disk, without sandbox), it can be swapped for a scope (see [`Fs::scope`]).
/// It is itself a [`FileSystem`]: every operation use the [current](Fs::current) one.
///
/// Sandbox it for a scope:
///
/// ```ignore
/// Fs.sandbox_root("mods/foo", || {
///     Fs.read_bytes("level1.ron")?;                         // mods/foo/level1.ron
///     assert!(Fs.read_bytes("../bar/level1.ron").is_err()); // outside of the root
///     IoResult::Ok(())
/// })?;
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Fs;

/// A zero sized type: cloning it is free.
impl Handle for Fs {}

impl Fs {
    /// The current cursor of this thread: the last one begun (see [`Self::scope`]), otherwise the disk ([`Io`]).
    pub fn current(self) -> FsCursor {
        STACK
            .try_with(|stack| stack.try_borrow().ok().and_then(|stack| stack.last().map(Handle::clone_handle)))
            .ok()
            .flatten()
            .unwrap_or_else(|| GLOBAL.clone_handle())
    }

    /// The current file system.
    pub fn fs(self) -> FS {
        self.current().fs.clone_handle()
    }

    /// The current directory, in the [current file system](Self::fs).
    pub fn current_dir(self) -> InternedPath {
        self.current().current_dir.clone_handle()
    }

    /// Change the current directory, relative to the current one. It must be an existing directory.
    pub fn set_current_dir<P: AsRef<Path>>(self, path: P) -> IoResult {
        let mut cursor = self.current();
        cursor.set_current_dir(path)?;
        self.set(cursor);
        Ok(())
    }

    /// Change the current directory (see [`Self::set_current_dir`]).
    pub fn cd<P: AsRef<Path>>(self, path: P) -> IoResult {
        self.set_current_dir(path)
    }

    /// Replace the current cursor of this thread (until the end of the scope it was begun in, if any).
    pub fn set(self, cursor: FsCursor) {
        // Dropped after releasing the borrow
        let _previous = STACK.with_borrow_mut(|stack| match stack.last_mut() {
            Some(last) => Some(std::mem::replace(last, cursor)),
            None => {
                stack.push(cursor);
                None
            }
        });
    }

    /// Replace the current file system, at its default current directory.
    pub fn set_fs(self, fs: FS) {
        self.set(FsCursor::new(fs));
    }

    /// Use this cursor during `f`. The previous one is restored after, even if `f` panics.
    pub fn scope<R>(self, cursor: FsCursor, f: impl FnOnce() -> R) -> R {
        let _guard = self.scope_guard(cursor);
        f()
    }

    /// Use this cursor until the guard is dropped (see [`Self::scope`]).
    pub fn scope_guard(self, cursor: FsCursor) -> FsScopeGuard {
        FsScopeGuard {
            depth: self.begin(cursor),
            phantom: PhantomData,
        }
    }

    /// Use this file system (at its default current directory) during `f` (see [`Self::scope`]).
    pub fn scope_fs<R>(self, fs: FS, f: impl FnOnce() -> R) -> R {
        self.scope(FsCursor::new(fs), f)
    }

    /// Change the current directory during `f` (see [`Self::set_current_dir`] and [`Self::scope`]).
    pub fn scope_current_dir<P: AsRef<Path>, R>(self, path: P, f: impl FnOnce() -> R) -> IoResult<R> {
        let mut cursor = self.current();
        cursor.set_current_dir(path)?;
        Ok(self.scope(cursor, f))
    }

    /// Sandbox the current file system at `root` during `f`: the paths can't go outside of it,
    /// and the current directory is the new root (see [`SandboxedFileSystem`]).
    ///
    /// `root` is relative to the current directory if it starts with `.` or `..` (ex: `./mods`),
    /// otherwise to the root of the file system (ex: `mods`).
    pub fn sandbox_root<P: AsRef<Path>, R>(self, root: P, f: impl FnOnce() -> R) -> R {
        self.scope(self.sandboxed(root.as_ref()), f)
    }

    /// The current cursor, sandboxed at `root` (see [`Self::sandbox_root`]).
    pub(crate) fn sandboxed(self, root: &Path) -> FsCursor {
        self.current().sandboxed(root)
    }

    /// Push a current cursor. Return its depth in the stack.
    pub(crate) fn begin(self, cursor: FsCursor) -> usize {
        STACK.with_borrow_mut(|stack| {
            stack.push(cursor);
            stack.len() - 1
        })
    }

    /// Restore the previous current cursor.
    pub(crate) fn end(self) {
        // Dropped after releasing the borrow
        let _ended = STACK.with_borrow_mut(|stack| stack.pop());
    }
}

impl FileSystemDynRead for Fs {
    fn dyn_read_bytes_at(&self, path: &Path) -> IoResult<Cow<'static, [u8]>> {
        self.current().dyn_read_bytes_at(path)
    }
    fn dyn_read_dir_at(&self, path: &Path) -> IoResult<Vec<IoResult<PathBuf>>> {
        self.current().dyn_read_dir_at(path)
    }
    fn dyn_read_link_at(&self, path: &Path) -> IoResult<PathBuf> {
        self.current().dyn_read_link_at(path)
    }
    fn dyn_file_type_at(&self, path: &Path) -> IoResult<FileType> {
        self.current().dyn_file_type_at(path)
    }
    fn dyn_modified_at(&self, path: &Path) -> IoResult<SystemTime> {
        self.current().dyn_modified_at(path)
    }
    fn dyn_resolve_paths(&self, path: &Path) -> IoResult<Vec<PathBuf>> {
        self.current().dyn_resolve_paths(path)
    }
    fn dyn_absolute(&self, path: &Path) -> IoResult<PathBuf> {
        self.current().dyn_absolute(path)
    }
    fn dyn_canonicalize(&self, path: &Path) -> IoResult<PathBuf> {
        self.current().dyn_canonicalize(path)
    }
    fn dyn_try_exist_at(&self, path: &Path) -> IoResult<bool> {
        self.current().dyn_try_exist_at(path)
    }
}

impl FileSystemDynWrite for Fs {
    fn dyn_write_bytes_at(&self, path: &Path, value: &[u8]) -> IoResult {
        self.current().dyn_write_bytes_at(path, value)
    }
    fn dyn_create_dir(&self, path: &Path) -> IoResult {
        self.current().dyn_create_dir(path)
    }
    fn dyn_remove_at(&self, path: &Path) -> IoResult {
        self.current().dyn_remove_at(path)
    }
    fn dyn_rename_at(&self, from: &Path, to: &Path) -> IoResult {
        self.current().dyn_rename_at(from, to)
    }
    fn dyn_set_modified_at(&self, path: &Path, time: SystemTime) -> IoResult {
        self.current().dyn_set_modified_at(path, time)
    }
}

/// While it is alive, its cursor is the [current](Fs::current) one of this thread (see [`Fs::scope_guard`]).
///
/// When dropped (also when unwinding), the previous one is restored,
/// and the cursors begun after it without being ended are removed.
#[must_use = "the cursor is the current one only until the guard is dropped"]
pub struct FsScopeGuard {
    depth: usize,
    /// The stack is local to the thread
    phantom: PhantomData<*const ()>,
}

impl Drop for FsScopeGuard {
    fn drop(&mut self) {
        // `try_*`: never panic while unwinding
        let ended = STACK
            .try_with(|stack| {
                let mut stack = stack.try_borrow_mut().ok()?;
                let depth = self.depth.min(stack.len());
                Some(stack.split_off(depth))
            })
            .ok()
            .flatten();
        // Dropped after releasing the borrow
        drop(ended);
    }
}

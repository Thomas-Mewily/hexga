use super::*;
use hexga_core::{intern::InternedPath, singleton::SingletonOnceLazyRw};
use std::{
    cell::RefCell,
    marker::PhantomData,
};

thread_local! {
    /// The cursors begun on this thread: the last one is the current one.
    static STACK: RefCell<Vec<CurrentWorkingDirectory>> = const { RefCell::new(Vec::new()) };
}

/// The disk, at the current directory of the process when it is first used. On the web (`wasm32-unknown-unknown`)
/// there is no disk: in memory (RAM) instead (see [`embbed_dir!`](crate::embbed_dir) to put files in it).
static GLOBAL: SingletonOnceLazyRw<CurrentWorkingDirectory> = SingletonOnceLazyRw::new(|| match cfg!(all(target_arch = "wasm32", target_os = "unknown")) {
    true => CurrentWorkingDirectory::new(FileSystem::new(FsMemory::default())),
    false => CurrentWorkingDirectory::with_current_dir(FileSystem::new(FsGlobal), PathBuf::current()),
});

singleton_zst!(
    /// The swappable file system of the current thread. It can be sandboxed.
    ///
    /// A file system (the disk by default) + a current directory (see [`FsCwd`]).
    ///
    /// ```ignore
    /// // Sandboxed for a scope: the paths can't go outside of `mods/foo`
    /// Fs.sandbox_root_fn("mods/foo", || {
    ///     Fs.read_bytes("level1.ron")?;                         // mods/foo/level1.ron
    ///     assert!(Fs.read_bytes("../bar/level1.ron").is_err()); // outside of the root
    ///     IoResult::Ok(())
    /// })?;
    ///
    /// // Printed for a scope: every operation is printed
    /// Fs.scope_fn_with(FileSystem::new(FsPrint::new(FsGlobal)), |_| {
    ///     Fs.read_bytes("notes.txt") // will also print: fs: read_bytes "notes.txt" -> X bytes
    /// })?;
    /// ```
    pub struct Fs;
);

impl CloneHandle for Fs {}

impl Fs {
    /// The current cursor of this thread: the last one begun (see [`ScopeWith`]), otherwise the disk ([`FsGlobal`]),
    /// or the memory on the web ([`FsMemory`], on `wasm32-unknown-unknown`).
    pub fn current(self) -> CurrentWorkingDirectory {
        STACK
            .try_with(|stack| stack.try_borrow().ok().and_then(|stack| stack.last().map(CloneHandle::clone_handle)))
            .ok()
            .flatten()
            .unwrap_or_else(|| GLOBAL.clone_handle())
    }

    /// The current directory, in the [current file system](GetFileSystem::current_fs).
    pub fn current_dir(self) -> InternedPath {
        self.current().current_dir().clone_handle()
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
    pub fn set(self, cursor: CurrentWorkingDirectory) {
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
    pub fn set_fs(self, fs: FileSystem) {
        self.set(CurrentWorkingDirectory::new(fs));
    }

    /// Change the current directory (see [`Self::set_current_dir`]) until the guard is dropped.
    ///
    /// With a function instead of a guard: [`Self::scope_current_dir_fn`].
    pub fn scope_current_dir<P: AsRef<Path>>(self, path: P) -> IoResult<FsScopeGuard> {
        let mut cursor = self.current();
        cursor.set_current_dir(path)?;
        Ok(FsScopeGuard::new(cursor))
    }

    /// Change the current directory during `f` (see [`Self::set_current_dir`]). The previous one is restored after, even if `f` panics.
    ///
    /// With a guard instead of a function: [`Self::scope_current_dir`].
    pub fn scope_current_dir_fn<P: AsRef<Path>, R>(self, path: P, f: impl FnOnce() -> R) -> IoResult<R> {
        let _guard = self.scope_current_dir(path)?;
        Ok(f())
    }

    /// Sandbox the current file system at `root` until the guard is dropped: the paths can't go outside of it,
    /// and the current directory is the new root (see [`FsSandboxed`]).
    ///
    /// `root` is relative to the current directory if it starts with `.` or `..` (ex: `./mods`),
    /// otherwise to the root of the file system (ex: `mods`).
    ///
    /// With a function instead of a guard: [`Self::sandbox_root_fn`].
    pub fn sandbox_root<P: AsRef<Path>>(self, root: P) -> FsScopeGuard {
        FsScopeGuard::new(self.sandboxed(root.as_ref()))
    }

    /// Sandbox the current file system at `root` during `f` (see [`Self::sandbox_root`]).
    /// The previous one is restored after, even if `f` panics.
    pub fn sandbox_root_fn<P: AsRef<Path>, R>(self, root: P, f: impl FnOnce() -> R) -> R {
        let _guard = self.sandbox_root(root);
        f()
    }

    /// The current cursor, sandboxed at `root` (see [`Self::sandbox_root`]).
    pub(crate) fn sandboxed(self, root: &Path) -> CurrentWorkingDirectory {
        self.current().sandboxed(root)
    }

    /// Push a current cursor. Return its depth in the stack.
    pub(crate) fn begin(self, cursor: CurrentWorkingDirectory) -> usize {
        STACK.with_borrow_mut(|stack| {
            stack.push(cursor);
            stack.len() - 1
        })
    }
}

impl FileSystemDynRead for Fs {
    fn dyn_read_file_at(&self, path: &Path) -> IoResult<IoReadFile> {
        self.current().dyn_read_file_at(path)
    }
    fn dyn_read_bytes_at(&self, path: &Path) -> IoResult<Cow<'static, [u8]>> {
        self.current().dyn_read_bytes_at(path)
    }
    fn dyn_read_dir_at(&self, path: &Path) -> IoResult<IoReadDir> {
        self.current().dyn_read_dir_at(path)
    }
    fn dyn_read_link_at(&self, path: &Path) -> IoResult<PathBuf> {
        self.current().dyn_read_link_at(path)
    }
    fn dyn_metadata_at(&self, path: &Path) -> IoResult<IoMetadata> {
        self.current().dyn_metadata_at(path)
    }
    fn dyn_canonicalize(&self, path: &Path) -> IoResult<PathBuf> {
        self.current().dyn_canonicalize(path)
    }
    fn dyn_try_exist_at(&self, path: &Path) -> IoResult<bool> {
        self.current().dyn_try_exist_at(path)
    }
    fn dyn_temp_dir(&self) -> Option<PathBuf> {
        self.current().dyn_temp_dir()
    }
}

impl FileSystemDynWrite for Fs {
    fn dyn_create_file_at(&self, path: &Path) -> IoResult<IoWriteFile> {
        self.current().dyn_create_file_at(path)
    }
    fn dyn_append_file_at(&self, path: &Path) -> IoResult<IoWriteFile> {
        self.current().dyn_append_file_at(path)
    }
    fn dyn_write_bytes_at(&self, path: &Path, value: Cow<'static, [u8]>) -> IoResult {
        self.current().dyn_write_bytes_at(path, value)
    }
    fn dyn_create_dir(&self, path: &Path) -> IoResult {
        self.current().dyn_create_dir(path)
    }
    fn dyn_remove_at(&self, path: &Path) -> IoResult {
        self.current().dyn_remove_at(path)
    }
    fn dyn_move_to_at(&self, from: &Path, to: &Path) -> IoResult {
        self.current().dyn_move_to_at(from, to)
    }
    fn dyn_copy_at(&self, src: &Path, dest: &Path) -> IoResult {
        self.current().dyn_copy_at(src, dest)
    }
    fn dyn_set_creation_time_at(&self, path: &Path, time: SystemTime) -> IoResult {
        self.current().dyn_set_creation_time_at(path, time)
    }
    fn dyn_set_modification_time_at(&self, path: &Path, time: SystemTime) -> IoResult {
        self.current().dyn_set_modification_time_at(path, time)
    }
}

/// While it is alive, its cursor is the [current](Fs::current) one of this thread
/// (see [`ScopeWith`] for [`Fs`], [`Fs::sandbox_root`], [`Fs::scope_current_dir`]). It derefs to [`Fs`].
///
/// When dropped (also when unwinding), the previous one is restored,
/// and the cursors begun after it without being ended are removed.
#[must_use = "the cursor is the current one only until the guard is dropped"]
pub struct FsScopeGuard {
    fs: Fs,
    depth: usize,
    /// The stack is local to the thread
    phantom: PhantomData<*const ()>,
}

impl FsScopeGuard {
    fn new(cursor: CurrentWorkingDirectory) -> Self {
        Self { fs: Fs, depth: Fs.begin(cursor), phantom: PhantomData }
    }
}

impl std::ops::Deref for FsScopeGuard {
    type Target = Fs;
    fn deref(&self) -> &Self::Target {
        &self.fs
    }
}
impl std::ops::DerefMut for FsScopeGuard {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.fs
    }
}

/// Use this cursor during the scope: `Fs.scope_fn_with(cursor, |_| ..)`, or `let _guard = Fs.scope_with(&cursor);`.
impl ScopeWith<CurrentWorkingDirectory> for Fs {
    type Scope<'a> = FsScopeGuard;

    fn scope_with(&mut self, cursor: &CurrentWorkingDirectory) -> FsScopeGuard {
        FsScopeGuard::new(cursor.clone_handle())
    }
}

/// Use this file system (at its default current directory) during the scope: `Fs.scope_fn_with(fs, |_| ..)`, or `let _guard = Fs.scope_with(&fs);`.
impl ScopeWith<FileSystem> for Fs {
    type Scope<'a> = FsScopeGuard;

    fn scope_with(&mut self, fs: &FileSystem) -> FsScopeGuard {
        FsScopeGuard::new(CurrentWorkingDirectory::new(fs.clone_handle()))
    }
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

/// Ends the [`Scope`] of a value when dropped (see [`FsScopeGuard`]). It derefs to the value.
///
/// Changing the value during the scope doesn't change the current cursor.
#[must_use = "the scope ends when the guard is dropped"]
pub struct FsScope<'a, S> {
    value: &'a mut S,
    _guard: FsScopeGuard,
}

impl<'a, S> FsScope<'a, S> {
    pub(crate) fn new(value: &'a mut S, cursor: CurrentWorkingDirectory) -> Self {
        Self { value, _guard: FsScopeGuard::new(cursor) }
    }
}

impl<S> std::ops::Deref for FsScope<'_, S> {
    type Target = S;
    fn deref(&self) -> &Self::Target {
        self.value
    }
}
impl<S> std::ops::DerefMut for FsScope<'_, S> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.value
    }
}

use super::*;
use hexga_core::intern::InternedPath;

pub type WorkingDirectory = InternedPath;

/// A position in a file system: the file system, and a current directory in it (like [`std::env::current_dir`]).
///
/// It is itself a [`FileSystemDyn`]: the relative paths are relative to the current directory.
/// An empty current directory is the default one of the file system (for [`FsGlobal`]: the current directory of the process).
///
/// The [current](Fs::current) one of the thread is used by default.
#[derive(Clone, Debug)]
pub struct CurrentWorkingDirectory<FS: FileSystemDyn = FileSystem> {
    pub(crate) fs: FS,
    current_dir: WorkingDirectory,
}

impl<FS: FileSystemDyn + PartialEq> PartialEq for CurrentWorkingDirectory<FS> {
    fn eq(&self, other: &Self) -> bool {
        self.fs == other.fs && self.current_dir == other.current_dir
    }
}
impl<FS: FileSystemDyn + Eq> Eq for CurrentWorkingDirectory<FS> {}
impl<FS: FileSystemDyn + Hash> Hash for CurrentWorkingDirectory<FS> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.fs.hash(state);
        self.current_dir.hash(state);
    }
}

/// Cloning it only clone its file system (an [`Arc`](std::sync::Arc) by default) and an interned path.
impl<FS: FileSystemDyn + CloneHandle> CloneHandle for CurrentWorkingDirectory<FS> {}

impl<FS: FileSystemDyn> CurrentWorkingDirectory<FS> {
    /// At the default current directory of the file system (see [`FileSystemDynRead::dyn_default_dir`]): the root (`/`) for a [`FsSandboxed`]
    /// (`a` and `/a` are the same file in it: this way, they are also the same path in the cursor),
    /// otherwise empty (the relative paths are given as they are to the file system).
    pub fn new(fs: FS) -> Self {
        let current_dir = WorkingDirectory::from(fs.dyn_default_dir());
        Self::with_current_dir(fs, current_dir)
    }


    pub fn with_current_dir<P: AsRef<Path>>(fs: FS, current_dir: P) -> Self {
        Self {
            fs,
            current_dir: WorkingDirectory::from(current_dir.as_ref()),
        }
    }

    /// A path of the file system. Empty: the default current directory of the file system.
    pub fn current_dir(&self) -> &WorkingDirectory {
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
        let path = NormalizeLexically::normalize_lexically(Path::new(&self.join(path.as_ref())))?;
        if self.fs.dyn_file_type_at(&path)? != Some(FileKind::Dir) {
            return Err(IoError::new_with_path(IoErrorKind::NotADirectory, "Not a directory", path));
        }
        self.current_dir = WorkingDirectory::from(path);
        Ok(())
    }

    /// The same file system, sandboxed at `root` (see [`Fs::sandbox_root`]), with the current directory at the new root.
    ///
    /// `root` is relative to the current directory if it starts with `.` or `..`, otherwise to the root of the file system.
    pub fn sandboxed(&self, root: &Path) -> CurrentWorkingDirectory
    where
        FS: CloneHandle,
    {
        self.sandboxed_in(IoSandboxPathBuf::new(root.to_path_buf()))
    }

    /// The same file system, inside of `sandbox` (see [`Self::sandboxed`] for its root), with the current directory at the new root.
    pub fn sandboxed_in(&self, sandbox: IoSandboxPathBuf) -> CurrentWorkingDirectory
    where
        FS: CloneHandle,
    {
        let root = sandbox.root();
        let root = if is_dotted(root) { self.join(root) } else { root.to_path_buf() };
        let root = NormalizeLexically::normalize_lexically(Path::new(&root)).unwrap_or(root);
        let sandbox = sandbox.with_root(root);
        CurrentWorkingDirectory::with_current_dir(FileSystem::new(FsSandboxed::new(self.fs.clone_handle(), sandbox)), "/")
    }
}

impl CurrentWorkingDirectory {
    /// A shared file system (see [`FileSystem`]) at its default current directory (see [`Self::new`]).
    pub fn from_fs<F: FileSystemDyn>(fs: F) -> Self {
        Self::new(FileSystem::new(fs))
    }
}

impl<FS: FileSystemDyn> FileSystemDynRead for CurrentWorkingDirectory<FS> {
    fn dyn_read_file_at(&self, path: &Path) -> IoResult<IoReadFile> {
        self.fs.dyn_read_file_at(&self.join(path))
    }
    fn dyn_read_bytes_at(&self, path: &Path) -> IoResult<Cow<'static, [u8]>> {
        self.fs.dyn_read_bytes_at(&self.join(path))
    }
    fn dyn_read_dir_at(&self, path: &Path) -> IoResult<IoReadDir> {
        self.fs.dyn_read_dir_at(&self.join(path))
    }
    fn dyn_read_link_at(&self, path: &Path) -> IoResult<PathBuf> {
        self.fs.dyn_read_link_at(&self.join(path))
    }
    fn dyn_metadata_at(&self, path: &Path) -> IoResult<IoMetadata> {
        self.fs.dyn_metadata_at(&self.join(path))
    }
    fn dyn_canonicalize(&self, path: &Path) -> IoResult<PathBuf> {
        self.fs.dyn_canonicalize(&self.join(path))
    }
    fn dyn_try_exist_at(&self, path: &Path) -> IoResult<bool> {
        self.fs.dyn_try_exist_at(&self.join(path))
    }
    /// The one of the file system: absolute, or relative to its default directory.
    fn dyn_temp_dir(&self) -> Option<PathBuf> {
        self.fs.dyn_temp_dir()
    }
}

impl<FS: FileSystemDyn> FileSystemDynWrite for CurrentWorkingDirectory<FS> {
    fn dyn_create_file_at(&self, path: &Path) -> IoResult<IoWriteFile> {
        self.fs.dyn_create_file_at(&self.join(path))
    }
    fn dyn_append_file_at(&self, path: &Path) -> IoResult<IoWriteFile> {
        self.fs.dyn_append_file_at(&self.join(path))
    }
    fn dyn_write_bytes_at(&self, path: &Path, value: Cow<'static, [u8]>) -> IoResult {
        self.fs.dyn_write_bytes_at(&self.join(path), value)
    }
    fn dyn_create_dir(&self, path: &Path) -> IoResult {
        self.fs.dyn_create_dir(&self.join(path))
    }
    fn dyn_remove_at(&self, path: &Path) -> IoResult {
        self.fs.dyn_remove_at(&self.join(path))
    }
    fn dyn_move_to_at(&self, from: &Path, to: &Path) -> IoResult {
        self.fs.dyn_move_to_at(&self.join(from), &self.join(to))
    }
    fn dyn_copy_at(&self, src: &Path, dest: &Path) -> IoResult {
        self.fs.dyn_copy_at(&self.join(src), &self.join(dest))
    }
    fn dyn_set_creation_time_at(&self, path: &Path, time: SystemTime) -> IoResult {
        self.fs.dyn_set_creation_time_at(&self.join(path), time)
    }
    fn dyn_set_modification_time_at(&self, path: &Path, time: SystemTime) -> IoResult {
        self.fs.dyn_set_modification_time_at(&self.join(path), time)
    }
}

/// Make it the [current](Fs::current) cursor of this thread, until the guard is dropped (see [`FsScopeGuard`]).
impl Scope for CurrentWorkingDirectory {
    type Scope<'a> = FsScope<'a, Self>;

    fn scope(&mut self) -> Self::Scope<'_> {
        let cursor = self.clone_handle();
        FsScope::new(self, cursor)
    }
}


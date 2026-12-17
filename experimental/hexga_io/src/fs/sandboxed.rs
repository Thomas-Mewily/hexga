use super::*;
use hexga_core::intern::InternedPath;

/// A file system inside a sandbox (see [`IoSandboxOf`]): it is itself a [`FileSystemDyn`].
///
/// The root of the sandbox is invisible: all its paths are relative to the root (`a` and `/a` are the same),
/// and the paths it returns start with `/`.
/// Every operation check that its path stay inside the root, even with a symbolic link
/// (after the extension is resolved: the resolved file can be a link).
///
/// `FS` is the file system that is sandboxed: by default a shared one ([`FileSystem`]).
///
/// Two sandboxed file systems are equal if their file system and their sandbox are equal.
#[derive(Clone, Debug)]
pub struct FsSandboxed<FS: FileSystemDyn = FileSystem> {
    fs: FS,
    sandbox: IoSandboxInternedPath,
}

impl<FS: FileSystemDyn + PartialEq> PartialEq for FsSandboxed<FS> {
    fn eq(&self, other: &Self) -> bool {
        self.fs == other.fs && self.sandbox == other.sandbox
    }
}
impl<FS: FileSystemDyn + Eq> Eq for FsSandboxed<FS> {}
impl<FS: FileSystemDyn + Hash> Hash for FsSandboxed<FS> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.fs.hash(state);
        self.sandbox.hash(state);
    }
}

/// Cloning it only clone its file system (an [`Arc`](std::sync::Arc) by default) and an interned sandbox.
impl<FS: FileSystemDyn + CloneHandle> CloneHandle for FsSandboxed<FS> {}

/// Its sandbox (see [`Self::sandbox`]): changing it give the same file system, in another sandbox.
impl<FS: FileSystemDyn> FileSystemSandboxable for FsSandboxed<FS> {
    type Root = InternedPath;

    fn root(&self) -> &Path {
        self.sandbox.root()
    }
    fn can_read(&self) -> bool {
        self.sandbox.can_read()
    }
    fn can_write(&self) -> bool {
        self.sandbox.can_write()
    }

    fn with_root<R: Into<InternedPath>>(self, root: R) -> Self {
        Self {
            sandbox: self.sandbox.with_root(root),
            ..self
        }
    }
    fn with_read(self, read: bool) -> Self {
        Self {
            sandbox: self.sandbox.with_read(read),
            ..self
        }
    }
    fn with_write(self, write: bool) -> Self {
        Self {
            sandbox: self.sandbox.with_write(write),
            ..self
        }
    }
}

/// The disk ([`FsGlobal`]), inside a sandbox at this common path (see [`IoSandboxPathBuf`]).
impl PathCommon for FsSandboxed<FsGlobal> {
    fn exe() -> IoResult<Self> {
        Ok(Self::new(FsGlobal, IoSandboxPathBuf::exe()?))
    }
    fn exe_dir() -> IoResult<Self> {
        Ok(Self::new(FsGlobal, IoSandboxPathBuf::exe_dir()?))
    }
    fn data_dir() -> IoResult<Self> {
        Ok(Self::new(FsGlobal, IoSandboxPathBuf::data_dir()?))
    }
    fn current() -> Self {
        Self::new(FsGlobal, IoSandboxPathBuf::current())
    }
}

impl<FS: FileSystemDyn> FsSandboxed<FS> {
    pub fn new<S: Into<IoSandboxInternedPath>>(fs: FS, sandbox: S) -> Self {
        Self { fs, sandbox: sandbox.into() }
    }

    pub fn sandbox(&self) -> &IoSandboxInternedPath {
        &self.sandbox
    }

    /// The file system that is sandboxed.
    pub fn inner(&self) -> &FS {
        &self.fs
    }

    /// The path of the inner file system, normalized lexically.
    ///
    /// Fail with [`IoErrorKind::PermissionDenied`] if it is outside of the root, even with a symbolic link.
    fn checked(&self, path: &Path) -> IoResult<PathBuf> {
        let root = self.sandbox.root();
        if root.as_os_str().is_empty() {
            return Ok(path.to_path_buf());
        }
        let (Ok(inner), Ok(root)) = (NormalizeLexically::normalize_lexically(&*root.join(without_anchor(path))), NormalizeLexically::normalize_lexically(root)) else {
            return Err(outside());
        };
        // Inside lexically, and really (the symbolic links are followed)
        let real = |path: &Path| self.fs.dyn_canonicalize(path);
        let inside = inner.starts_with(&root)
            && matches!((real(&inner), real(&root)), (Ok(real_inner), Ok(real_root)) if real_inner.starts_with(&real_root));
        match inside {
            true => Ok(inner),
            false => Err(outside()),
        }
    }

    /// Checked (see [`Self::checked`]), and fail with [`IoErrorKind::PermissionDenied`] if the sandbox can't read.
    fn readable(&self, path: &Path) -> IoResult<PathBuf> {
        match self.sandbox.can_read() {
            true => self.checked(path),
            false => Err(IoError::new(IoErrorKind::PermissionDenied, "The sandbox can't read")),
        }
    }

    /// Checked (see [`Self::checked`]), and fail with [`IoErrorKind::PermissionDenied`] if the sandbox can't write.
    fn writable(&self, path: &Path) -> IoResult<PathBuf> {
        match self.sandbox.can_write() {
            true => self.checked(path),
            false => Err(IoError::new(IoErrorKind::PermissionDenied, "The sandbox can't write")),
        }
    }
}

fn outside() -> IoError {
    IoError::new(IoErrorKind::PermissionDenied, "The path is outside of the sandbox")
}

/// The path in the sandbox (starting with `/`) of a path of the inner file system.
/// Fail with [`IoErrorKind::PermissionDenied`] if it is outside of the root. Without root: the same path.
fn local(root: &Path, inner: &Path) -> IoResult<PathBuf> {
    if root.as_os_str().is_empty() {
        return Ok(inner.to_path_buf());
    }
    let (Ok(inner), Ok(root)) = (NormalizeLexically::normalize_lexically(inner), NormalizeLexically::normalize_lexically(root)) else {
        return Err(outside());
    };
    match inner.strip_prefix(&root) {
        Ok(relative) => Ok(Path::new("/").join(relative)),
        Err(_) => Err(outside()),
    }
}

impl<FS: FileSystemDyn> FileSystemDynRead for FsSandboxed<FS> {
    fn dyn_read_file_at(&self, path: &Path) -> IoResult<IoReadFile> {
        self.fs.dyn_read_file_at(&self.readable(path)?)
    }
    fn dyn_read_bytes_at(&self, path: &Path) -> IoResult<Cow<'static, [u8]>> {
        self.fs.dyn_read_bytes_at(&self.readable(path)?)
    }
    fn dyn_read_dir_at(&self, path: &Path) -> IoResult<IoReadDir> {
        let content = self.fs.dyn_read_dir_at(&self.readable(path)?)?;
        let root = self.sandbox.root().to_path_buf();
        Ok(Box::new(content.map(move |inner| local(&root, &inner?))))
    }
    /// A relative target is the same inside the sandbox. An absolute target is a path in the sandbox:
    /// fail with [`IoErrorKind::PermissionDenied`] if it is outside, instead of revealing the real path.
    fn dyn_read_link_at(&self, path: &Path) -> IoResult<PathBuf> {
        let target = self.fs.dyn_read_link_at(&self.readable(path)?)?;
        match is_anchored(&target) {
            true => local(self.sandbox.root(), &target),
            false => Ok(target),
        }
    }
    fn dyn_metadata_at(&self, path: &Path) -> IoResult<IoMetadata> {
        self.fs.dyn_metadata_at(&self.readable(path)?)
    }
    /// The real path is checked to be inside the real root.
    fn dyn_canonicalize(&self, path: &Path) -> IoResult<PathBuf> {
        let real = self.fs.dyn_canonicalize(&self.checked(path)?)?;
        let root = self.sandbox.root();
        match root.as_os_str().is_empty() {
            true => Ok(real),
            false => local(&self.fs.dyn_canonicalize(root)?, &real),
        }
    }
    /// The root: `a` and `/a` are the same file. Without root: the one of the inner file system (the paths are given as they are).
    fn dyn_default_dir(&self) -> &Path {
        match self.sandbox.root().as_os_str().is_empty() {
            true => self.fs.dyn_default_dir(),
            false => Path::new("/"),
        }
    }
    fn dyn_try_exist_at(&self, path: &Path) -> IoResult<bool> {
        self.fs.dyn_try_exist_at(&self.checked(path)?)
    }
    /// The one of the inner file system, as a path of the sandbox: `None` if it is outside of the root.
    fn dyn_temp_dir(&self) -> Option<PathBuf> {
        let temp = self.fs.dyn_temp_dir()?;
        let root = self.sandbox.root();
        match root.as_os_str().is_empty() {
            true => Some(temp),
            false => local(&self.fs.dyn_canonicalize(root).ok()?, &self.fs.dyn_canonicalize(&temp).ok()?).ok(),
        }
    }
}

impl<FS: FileSystemDyn> FileSystemDynWrite for FsSandboxed<FS> {
    fn dyn_create_file_at(&self, path: &Path) -> IoResult<IoWriteFile> {
        self.fs.dyn_create_file_at(&self.writable(path)?)
    }
    fn dyn_append_file_at(&self, path: &Path) -> IoResult<IoWriteFile> {
        self.fs.dyn_append_file_at(&self.writable(path)?)
    }
    fn dyn_write_bytes_at(&self, path: &Path, value: Cow<'static, [u8]>) -> IoResult {
        self.fs.dyn_write_bytes_at(&self.writable(path)?, value)
    }
    fn dyn_create_dir(&self, path: &Path) -> IoResult {
        self.fs.dyn_create_dir(&self.writable(path)?)
    }
    fn dyn_remove_at(&self, path: &Path) -> IoResult {
        self.fs.dyn_remove_at(&self.writable(path)?)
    }
    fn dyn_move_to_at(&self, from: &Path, to: &Path) -> IoResult {
        self.fs.dyn_move_to_at(&self.writable(from)?, &self.writable(to)?)
    }
    fn dyn_set_creation_time_at(&self, path: &Path, time: SystemTime) -> IoResult {
        self.fs.dyn_set_creation_time_at(&self.writable(path)?, time)
    }
    fn dyn_set_modification_time_at(&self, path: &Path, time: SystemTime) -> IoResult {
        self.fs.dyn_set_modification_time_at(&self.writable(path)?, time)
    }
}


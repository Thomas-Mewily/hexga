use super::*;
use hexga_core::intern::InternedPath;
use std::path::Component;

/// A path that can't exist (it contains a nul character): every operation inside it fail.
pub(crate) const INVALID_PATH: &str = "\0";

/// What a [`FsSandboxed`] can access, checked at runtime.
///
/// - [`root`](Self::root): the paths can't go outside of it, even with a symbolic link. A path of the sandboxed file system.
///   Empty: no restriction. Inside the sandbox, the root is invisible: the paths start at `/` (the root).
/// - [`can_read`](Self::can_read): the files can be read (their content, metadata, and the content of the directories).
/// - [`can_write`](Self::can_write): the files can be written, created, removed, moved, and their times changed.
///
/// It is just data: always valid, even if its root point to nothing (then every operation inside it fail).
///
/// Sandbox the current file system for a scope with [`Scope::scope`] or [`Scope::scope_fn`] (see [`Fs::sandbox_root`]).
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct IoSandboxOf<P>
where
    P: Deref<Target = Path>,
{
    root: P,
    read: bool,
    write: bool,
}

/// Cloning it clone its paths: only their reference count with [`InternedPath`] (see [`IoSandboxInternedPath`]).
impl<P> CloneHandle for IoSandboxOf<P> where P: Deref<Target = Path> + CloneHandle {}

/// A sandbox borrowing its paths, like [`Path`] (see [`IoSandboxOf`]).
pub type IoSandbox<'a> = IoSandboxOf<&'a Path>;
/// A sandbox owning its paths, like [`PathBuf`] (see [`IoSandboxOf`]).
pub type IoSandboxPathBuf = IoSandboxOf<PathBuf>;
/// A sandbox that is cheap to clone, compare and store (see [`IoSandboxOf`]).
pub type IoSandboxInternedPath = IoSandboxOf<InternedPath>;

impl<P> IoSandboxOf<P>
where
    P: Deref<Target = Path>,
{
    /// Inside of `root`, can read and write.
    pub fn new(root: P) -> Self {
        Self { root, read: true, write: true }
    }

    /// No restriction.
    pub fn global() -> Self
    where
        P: From<&'static Path>,
    {
        Self::new(P::from(Path::new("")))
    }

}

/// Something that restrict what can be accessed in a file system (see [`IoSandboxOf`]): its root, and if it can read / write.
pub trait FileSystemSandboxable: Sized {
    /// The type of path of the root.
    type Root;

    /// The paths can't go outside of it. Empty: no restriction.
    fn root(&self) -> &Path;
    /// The files can be read (their content, metadata, and the content of the directories).
    fn can_read(&self) -> bool;
    /// The files can be written, created, removed, moved, and their times changed.
    fn can_write(&self) -> bool;

    fn with_root<R: Into<Self::Root>>(self, root: R) -> Self;
    fn with_read(self, read: bool) -> Self;
    fn with_write(self, write: bool) -> Self;
    /// Can read, but not write.
    fn read_only(self) -> Self {
        self.with_read(true).with_write(false)
    }
}

impl<P> FileSystemSandboxable for IoSandboxOf<P>
where
    P: Deref<Target = Path>,
{
    type Root = P;

    fn root(&self) -> &Path {
        &self.root
    }
    fn can_read(&self) -> bool {
        self.read
    }
    fn can_write(&self) -> bool {
        self.write
    }

    fn with_root<R: Into<P>>(self, root: R) -> Self {
        Self { root: root.into(), ..self }
    }
    fn with_read(self, read: bool) -> Self {
        Self { read, ..self }
    }
    fn with_write(self, write: bool) -> Self {
        Self { write, ..self }
    }
}

/// No restriction (see [`Self::global`]).
impl<P> Default for IoSandboxOf<P>
where
    P: Deref<Target = Path> + Default,
{
    fn default() -> Self {
        Self::new(P::default())
    }
}

/// A sandbox with its root at this common path, that can read and write.
impl PathCommon for IoSandboxPathBuf {
    fn exe() -> IoResult<Self> {
        Ok(Self::new(PathBuf::exe()?))
    }
    fn exe_dir() -> IoResult<Self> {
        Ok(Self::new(PathBuf::exe_dir()?))
    }
    fn data_dir() -> IoResult<Self> {
        Ok(Self::new(PathBuf::data_dir()?))
    }
    /// If the current directory can't be found, every operation inside the sandbox fail
    /// (an empty root would be no restriction).
    fn current() -> Self {
        Self::new(or_invalid(std::env::current_dir()))
    }
}

impl<P> From<&IoSandboxOf<P>> for IoSandboxInternedPath
where
    P: Deref<Target = Path>,
{
    fn from(sandbox: &IoSandboxOf<P>) -> Self {
        Self {
            root: InternedPath::from(&*sandbox.root),
            read: sandbox.read,
            write: sandbox.write,
        }
    }
}
impl<P> From<&IoSandboxOf<P>> for IoSandboxPathBuf
where
    P: Deref<Target = Path>,
{
    fn from(sandbox: &IoSandboxOf<P>) -> Self {
        Self {
            root: sandbox.root.to_path_buf(),
            read: sandbox.read,
            write: sandbox.write,
        }
    }
}
impl From<IoSandboxPathBuf> for IoSandboxInternedPath {
    fn from(sandbox: IoSandboxPathBuf) -> Self {
        Self::from(&sandbox)
    }
}
impl<'a> From<IoSandbox<'a>> for IoSandboxInternedPath {
    fn from(sandbox: IoSandbox<'a>) -> Self {
        Self::from(&sandbox)
    }
}

/// Sandbox the [current file system](Fs::current) of this thread, until the guard is dropped (see [`Fs::sandbox_root`]).
impl<P> Scope for IoSandboxOf<P>
where
    P: Deref<Target = Path>,
{
    type Scope<'a>
        = FsScope<'a, Self>
    where
        Self: 'a;

    fn scope(&mut self) -> Self::Scope<'_> {
        let cursor = Fs.current().sandboxed_in(IoSandboxPathBuf::from(&*self));
        FsScope::new(self, cursor)
    }
}

/// The path, or a path that can't exist: a sandbox in it is always valid, but every operation inside it fail.
pub(crate) fn or_invalid(path: IoResult<PathBuf>) -> PathBuf {
    path.unwrap_or_else(|_| PathBuf::from(INVALID_PATH))
}

/// Start with a root or a prefix (`/a`, `C:\a`).
pub(crate) fn is_anchored(path: &Path) -> bool {
    matches!(path.components().next(), Some(Component::Prefix(_) | Component::RootDir))
}

/// Start with `.` or `..`: relative to the current directory.
pub(crate) fn is_dotted(path: &Path) -> bool {
    matches!(path.components().next(), Some(Component::CurDir | Component::ParentDir))
}

/// The path without its leading root and prefix.
pub(crate) fn without_anchor(path: &Path) -> PathBuf {
    path.components().skip_while(|c| matches!(c, Component::Prefix(_) | Component::RootDir)).collect()
}

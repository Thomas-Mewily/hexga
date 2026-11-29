use super::*;
use hexga_core::intern::InternedPath;
use std::path::Component;

/// A path that can't exist (it contains a nul character): every operation inside it fail.
pub(crate) const INVALID_PATH: &str = "\0";

/// What a [`SandboxedFileSystem`] can access, checked at runtime.
///
/// - `root`: the paths can't go outside of it, even with a symbolic link. A path of the sandboxed file system.
///   Empty: no restriction. Inside the sandbox, the root is invisible: the paths start at `/` (the root).
///
/// More permissions can be added later (ex: read only).
///
/// It is just data: always valid, even if its root point to nothing (then every operation inside it fail).
///
/// Sandbox the current file system for a scope with [`Scoped::scope`] (see [`Fs::sandbox_root`]).
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default)]
pub struct IoSandboxOf<P>
where
    P: Deref<Target = Path>,
{
    pub root: P,
}

/// Cloning it clone its paths: only their reference count with [`InternedPath`] (see [`IoSandboxInternedPath`]).
impl<P> Handle for IoSandboxOf<P> where P: Deref<Target = Path> + Handle {}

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
    /// No restriction.
    pub fn global() -> Self
    where
        P: From<&'static Path>,
    {
        Self { root: P::from(Path::new("")) }
    }
}

impl IoSandboxPathBuf {
    /// The `data` folder next to the exe (see [`Io::path_data`]).
    ///
    /// If the exe can't be found, every operation inside the sandbox fail.
    pub fn data() -> Self {
        Self { root: or_invalid(Io::path_data()) }
    }
}

impl<P> From<&IoSandboxOf<P>> for IoSandboxInternedPath
where
    P: Deref<Target = Path>,
{
    fn from(sandbox: &IoSandboxOf<P>) -> Self {
        Self {
            root: InternedPath::from(&*sandbox.root),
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

/// Sandbox the [current file system](Fs::current) of this thread at its root, until [`Scoped::end`] (see [`Fs::sandbox_root`]).
impl<P> Scoped for IoSandboxOf<P>
where
    P: Deref<Target = Path>,
{
    fn begin(&mut self) {
        Fs.begin(Fs.sandboxed(&self.root));
    }

    /// The previous file system is restored when the scope ends, even if `f` panics.
    fn scope<F, R>(&mut self, f: F) -> R
    where
        F: FnOnce() -> R,
    {
        Fs.sandbox_root(&*self.root, f)
    }

    fn end(&mut self) {
        Fs.end();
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

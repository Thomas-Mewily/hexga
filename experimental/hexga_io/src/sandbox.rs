use super::*;
use hexga_core::intern::InternedPath;
use std::{
    cell::RefCell,
    marker::PhantomData,
    path::Component,
    sync::{PoisonError, RwLock},
};

thread_local! {
    /// The sandboxes begun on this thread: the last one is the current one.
    static STACK: RefCell<Vec<IoSandboxInternedPath>> = const { RefCell::new(Vec::new()) };
}

/// The current sandbox of the threads that didn't begin one. `None`: [`IoSandboxOf::global`].
static PROCESS_DEFAULT: RwLock<Option<IoSandboxInternedPath>> = RwLock::new(None);

/// A path that can't exist (it contains a nul character): every operation inside it fail.
const INVALID_PATH: &str = "\0";

/// Where the files can be: a permission checked at runtime, independent of the file system (see [`FileSystemRead`]).
///
/// - `root`: the paths can't go outside of it, even with a symbolic link.
///   It is an unsandboxed path (see [`GetPathRootUnsandboxed`]). Empty: no restriction.
/// - `home`: the relative paths start here. It is relative to the root (see [`GetPathRoot`]). Empty: the root.
///
/// Without root, the relative paths are relative to the file system (ex: the current directory for [`Io`]).
///
/// It is just data: always valid, even if its paths point to nothing (then every operation inside it fail).
///
/// # The three kinds of path
///
/// | Kind | Relative to | Get it |
/// |---|---|---|
/// | path | the home of the sandbox. Starting with `/`: the root of the sandbox | [`GetPath::get_path`] |
/// | root path | the root of the sandbox | [`GetPathRoot::get_path_root`] |
/// | root unsandboxed path | the root of the file system, without sandbox | [`GetPathRootUnsandboxed::get_path_root_unsandboxed`] |
///
/// Without root, a root path is an root unsandboxed path. Without home, a path is a root path.
///
/// # Current sandbox
///
/// When no sandbox is given explicitly, the [current](IoSandboxOf::current) one of the thread is used.
/// Change it for a scope with [`Scoped::scope`], or until a guard is dropped with [`IoSandboxOf::enter`].
///
/// ```ignore
/// let mods = IoSandbox::new("mods/foo");
/// let _guard = mods.enter();
/// Io.read_bytes("level1.ron")?;                           // mods/foo/level1.ron
/// assert!(Io.read_bytes("../bar/level1.ron").is_err());   // outside of the root
/// ```
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default)]
pub struct IoSandboxOf<P>
where
    P: Deref<Target = Path>,
{
    root: P,
    home: P,
}

/// Cloning it clone its paths: only their reference count with [`InternedPath`] (see [`IoSandboxInternedPath`]).
impl<P> Handle for IoSandboxOf<P> where P: Deref<Target = Path> + Handle {}

/// A sandbox borrowing its paths, like [`Path`] (see [`IoSandboxOf`]).
pub type IoSandbox<'a> = IoSandboxOf<&'a Path>;
/// A sandbox owning its paths, like [`PathBuf`] (see [`IoSandboxOf`]).
pub type IoSandboxPathBuf = IoSandboxOf<PathBuf>;
/// A sandbox that is cheap to clone, compare and store (see [`IoSandboxOf`]).
pub type IoSandboxInternedPath = IoSandboxOf<InternedPath>;

impl<'a> IoSandbox<'a>
{
    /// Can't go outside of `root` (an unsandboxed path), and the relative paths start at `root`.
    pub fn new<R: AsRef<Path> + ?Sized>(root: &'a R) -> Self
    {
        Self {
            root: root.as_ref(),
            home: Path::new(""),
        }
    }

    /// Can't go outside of `root` (an unsandboxed path), and the relative paths start at `home` (relative to `root`).
    ///
    /// If `home` goes outside of `root` (ex: `..`), only the paths starting with `/` work.
    pub fn from_root_and_home<R: AsRef<Path> + ?Sized, H: AsRef<Path> + ?Sized>(root: &'a R, home: &'a H) -> Self
    {
        Self {
            root: root.as_ref(),
            home: home.as_ref(),
        }
    }
}

impl IoSandboxPathBuf
{
    /// Can't go outside of `root` (an unsandboxed path), and the relative paths start at `root`.
    pub fn new<R: Into<PathBuf>>(root: R) -> Self
    {
        Self {
            root: root.into(),
            home: PathBuf::new(),
        }
    }

    /// Can't go outside of `root` (an unsandboxed path), and the relative paths start at `home` (relative to `root`).
    ///
    /// If `home` goes outside of `root` (ex: `..`), only the paths starting with `/` work.
    pub fn from_root_and_home<R: Into<PathBuf>, H: Into<PathBuf>>(root: R, home: H) -> Self
    {
        Self {
            root: root.into(),
            home: home.into(),
        }
    }
}

impl<P> IoSandboxOf<P>
where
    P: Deref<Target = Path>,
{
    /// No restriction, and the relative paths are relative to the file system.
    pub fn global() -> Self
    where
        P: From<&'static Path>,
    {
        Self {
            root: P::from(Path::new("")),
            home: P::from(Path::new("")),
        }
    }

    /// The folder of the exe (see [`Io::path_exe_dir`]), and its relative paths start there.
    ///
    /// If the exe can't be found, every operation inside the sandbox fail.
    pub fn exe() -> IoSandboxPathBuf { IoSandboxPathBuf::new(or_invalid(Io::path_exe_dir())) }

    /// The `data` folder next to the exe (see [`Io::path_data`]), and its relative paths start there.
    ///
    /// If the exe can't be found, every operation inside the sandbox fail.
    pub fn data() -> IoSandboxPathBuf { IoSandboxPathBuf::new(or_invalid(Io::path_data())) }

    /// The sandbox used when none is given explicitly: the last one begun on this thread
    /// (see [`Scoped::scope`] and [`IoSandboxOf::enter`]), otherwise the [process default](IoSandboxOf::process_default).
    pub fn current() -> IoSandboxInternedPath
    {
        STACK
            .try_with(|stack| stack.try_borrow().ok().and_then(|stack| stack.last().map(Handle::clone_handle)))
            .ok()
            .flatten()
            .unwrap_or_else(Self::process_default)
    }

    /// The current sandbox of the threads that didn't begin one. [`IoSandboxOf::global`] by default.
    pub fn process_default() -> IoSandboxInternedPath
    {
        PROCESS_DEFAULT.read().unwrap_or_else(PoisonError::into_inner).clone_handle().unwrap_or_else(IoSandboxInternedPath::global)
    }

    /// Change the current sandbox of all the threads that didn't begin one (see [`IoSandboxOf::current`]).
    pub fn set_process_default<S>(sandbox: &IoSandboxOf<S>)
    where
        S: Deref<Target = Path>,
    {
        let sandbox = sandbox.to_interned();
        // Dropped after releasing the lock
        let _previous = PROCESS_DEFAULT.write().unwrap_or_else(PoisonError::into_inner).replace(sandbox);
    }

    /// The paths can't go outside of it. Empty: no restriction.
    ///
    /// It is an unsandboxed path: relative to the root of the file system (see [`GetPathRootUnsandboxed`]).
    pub fn root(&self) -> &Path { &self.root }

    /// The relative paths start here. Empty: the root.
    ///
    /// It is relative to the root of the sandbox (see [`GetPathRoot`]).
    /// See [`Self::home_root_unsandboxed`] for the home relative to the root of the file system.
    pub fn home(&self) -> &Path { &self.home }

    /// The home, relative to the root of the file system (see [`GetPathRootUnsandboxed`]). Not canonicalized.
    pub fn home_root_unsandboxed(&self) -> PathBuf { self.join_root(&self.home) }

    /// Without restriction.
    pub fn is_unrestricted(&self) -> bool { self.root.as_os_str().is_empty() }

    /// Change where the relative paths start: relative to the current home (starting with `/`: the root).
    ///
    /// If the home goes outside of the root (ex: `..`), only the paths starting with `/` work.
    pub fn with_home<H: AsRef<Path>>(&self, home: H) -> IoSandboxPathBuf
    {
        let home = home.as_ref();
        let home = match (is_anchored(home), self.is_unrestricted())
        {
            (false, _) => self.home.join(home),
            // Without root, the root paths are unsandboxed: keep the anchor
            (true, true) => home.to_path_buf(),
            (true, false) => without_anchor(home),
        };
        IoSandboxPathBuf::from_root_and_home(self.root.to_path_buf(), normalize(&home))
    }

    pub fn as_path(&self) -> IoSandbox<'_> { IoSandbox::from_root_and_home(&*self.root, &*self.home) }

    pub fn to_path_buf(&self) -> IoSandboxPathBuf { IoSandboxPathBuf::from_root_and_home(self.root.to_path_buf(), self.home.to_path_buf()) }

    pub fn to_interned(&self) -> IoSandboxInternedPath
    {
        IoSandboxOf {
            root: InternedPath::from(&*self.root),
            home: InternedPath::from(&*self.home),
        }
    }

    /// Make it the [current](IoSandboxOf::current) sandbox of this thread, until the guard is dropped.
    pub fn enter(&self) -> IoSandboxDropGuard { IoSandboxDropGuard::push(self.to_interned()) }

    /// The unsandboxed path of a path relative to the home (starting with `/`: the root).
    /// It is not canonicalized nor checked.
    pub fn join(&self, path: &Path) -> PathBuf
    {
        if is_anchored(path) { self.join_root(path) } else { self.home_root_unsandboxed().join(path) }
    }

    /// The unsandboxed path of a path relative to the root (a leading `/` is ignored).
    /// It is not canonicalized nor checked.
    ///
    /// Without root, it is the path itself.
    pub fn join_root(&self, path: &Path) -> PathBuf
    {
        if self.is_unrestricted()
        {
            return path.to_path_buf();
        }
        self.root.join(without_anchor(path))
    }

    /// Fail with [`IoErrorKind::PermissionDenied`] if the unsandboxed path is outside of the root,
    /// even with a symbolic link.
    pub fn check<F>(&self, fs: &mut F, unsandboxed: &Path) -> IoResult
    where
        F: FileSystemReadRootUnsandboxed + ?Sized,
    {
        if self.is_unrestricted()
        {
            return Ok(());
        }
        let path = fs.canonicalize_root_unsandboxed(unsandboxed)?;
        let root = fs.canonicalize_root_unsandboxed(&self.root)?;

        let inside = path.starts_with(&root)
            && match (fs.real_path_root_unsandboxed(&path), fs.real_path_root_unsandboxed(&root))
            {
                (Ok(path), Ok(root)) => path.starts_with(root),
                _ => false,
            };
        if inside
        {
            return Ok(());
        }
        Err(IoError::new(
            IoErrorKind::PermissionDenied,
            format!("{} is outside of the sandbox {}", path.display(), root.display()),
        ))
    }

    /// Resolve the unsandboxed path (add the missing extension, see [`FileSystemReadRootUnsandboxed::resolve_path_root_unsandboxed`]),
    /// then check it (see [`Self::check`]).
    ///
    /// Resolved before the check: the resolved file can be a symbolic link.
    pub fn resolve_and_check<F>(&self, fs: &mut F, unsandboxed: &Path) -> IoResult<PathBuf>
    where
        F: FileSystemReadRootUnsandboxed + ?Sized,
    {
        let path = fs.resolve_path_root_unsandboxed(unsandboxed)?;
        self.check(fs, &path)?;
        Ok(path)
    }

    /// Canonicalize the unsandboxed path without resolving it, then check it (see [`Self::check`]).
    pub fn canonicalize_and_check<F>(&self, fs: &mut F, unsandboxed: &Path) -> IoResult<PathBuf>
    where
        F: FileSystemReadRootUnsandboxed + ?Sized,
    {
        let path = fs.canonicalize_root_unsandboxed(unsandboxed)?;
        self.check(fs, &path)?;
        Ok(path)
    }

    /// The path relative to the home (see [`GetPath`]) of an unsandboxed path, with `..` if needed.
    ///
    /// Without home (the home is the root), it is the root path (see [`Self::path_root_from_root_unsandboxed`]).
    /// Starts with `/` if it can't be relative to the home (ex: not on the same drive).
    pub fn path_from_root_unsandboxed<F>(&self, fs: &mut F, unsandboxed: &Path) -> PathBuf
    where
        F: FileSystemReadRootUnsandboxed + ?Sized,
    {
        if self.home.as_os_str().is_empty()
        {
            return self.path_root_from_root_unsandboxed(fs, unsandboxed);
        }
        let (Ok(path), Ok(home)) = (fs.canonicalize_root_unsandboxed(unsandboxed), fs.canonicalize_root_unsandboxed(&self.home_root_unsandboxed()))
        else
        {
            return unsandboxed.to_path_buf();
        };
        if let Some(relative) = relative_path(&home, &path)
        {
            return relative;
        }
        let root = self.path_root_from_root_unsandboxed(fs, &path);
        if self.is_unrestricted() { root } else { Path::new("/").join(root) }
    }

    /// The path relative to the root (see [`GetPathRoot`]) of an unsandboxed path.
    ///
    /// Without root, or if it is outside of the root: the unsandboxed path (canonicalized).
    pub fn path_root_from_root_unsandboxed<F>(&self, fs: &mut F, unsandboxed: &Path) -> PathBuf
    where
        F: FileSystemReadRootUnsandboxed + ?Sized,
    {
        let Ok(path) = fs.canonicalize_root_unsandboxed(unsandboxed)
        else
        {
            return unsandboxed.to_path_buf();
        };
        if self.is_unrestricted()
        {
            return path;
        }
        match fs.canonicalize_root_unsandboxed(&self.root)
        {
            Ok(root) => match path.strip_prefix(&root)
            {
                Ok(relative) => relative.to_path_buf(),
                Err(_) => path,
            },
            Err(_) => path,
        }
    }
}

impl<P> Scoped for IoSandboxOf<P>
where
    P: Deref<Target = Path>,
{
    /// Make it the [current](IoSandboxOf::current) sandbox of this thread, until [`Scoped::end`].
    fn begin(&mut self)
    {
        let sandbox = self.to_interned();
        STACK.with_borrow_mut(|stack| stack.push(sandbox));
    }

    /// The previous sandbox is restored when the scope ends, even if `f` panics.
    /// The sandboxes begun inside the scope without being ended are also removed.
    fn scope<F, R>(&mut self, f: F) -> R
    where
        F: FnOnce() -> R,
    {
        let _guard = self.enter();
        f()
    }

    /// Restore the previous sandbox.
    fn end(&mut self)
    {
        // Dropped after releasing the borrow
        let _ended = STACK.with_borrow_mut(|stack| stack.pop());
    }
}

/// While it is alive, its sandbox is the [current](IoSandboxOf::current) one of this thread (see [`IoSandboxOf::enter`]).
///
/// When dropped (also when unwinding), the previous one is restored,
/// and the sandboxes begun after it without being ended are removed.
#[must_use = "the sandbox is the current one only until the guard is dropped"]
pub struct IoSandboxDropGuard
{
    depth: usize,
    /// The stack is local to the thread
    phantom: PhantomData<*const ()>,
}

impl IoSandboxDropGuard
{
    fn push(sandbox: IoSandboxInternedPath) -> Self
    {
        let depth = STACK.with_borrow_mut(|stack| {
            stack.push(sandbox);
            stack.len() - 1
        });
        Self { depth, phantom: PhantomData }
    }
}

impl Drop for IoSandboxDropGuard
{
    fn drop(&mut self)
    {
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

/// The path, or a path that can't exist: a sandbox in it is always valid, but every operation inside it fail.
fn or_invalid(path: IoResult<PathBuf>) -> PathBuf { path.unwrap_or_else(|_| PathBuf::from(INVALID_PATH)) }

/// Start with a root or a prefix (`/a`, `C:\a`): starts at the root of the sandbox.
fn is_anchored(path: &Path) -> bool { matches!(path.components().next(), Some(Component::Prefix(_) | Component::RootDir)) }

/// The path without its leading root and prefix.
fn without_anchor(path: &Path) -> PathBuf
{
    path.components()
        .skip_while(|c| matches!(c, Component::Prefix(_) | Component::RootDir))
        .collect()
}

/// Resolve `.` and `..` lexically. Can't go above the root (`/..` is `/`).
fn normalize(path: &Path) -> PathBuf
{
    let mut normalized = PathBuf::new();
    for component in path.components()
    {
        match component
        {
            Component::CurDir => {}
            Component::ParentDir => match normalized.components().next_back()
            {
                Some(Component::Normal(_)) =>
                {
                    normalized.pop();
                }
                Some(Component::Prefix(_) | Component::RootDir) => {}
                _ => normalized.push(".."),
            },
            other => normalized.push(other),
        }
    }
    normalized
}

/// `path` relative to `base`, with `..` if needed. Both are canonicalized.
///
/// `None` if they don't start the same way (ex: not on the same drive).
fn relative_path(base: &Path, path: &Path) -> Option<PathBuf>
{
    let base: Vec<Component> = base.components().collect();
    let path: Vec<Component> = path.components().collect();

    let common = base.iter().zip(&path).take_while(|(a, b)| a == b).count();
    let anchor = base.iter().take_while(|c| matches!(c, Component::Prefix(_) | Component::RootDir)).count();
    if common < anchor
    {
        return None;
    }

    let mut relative: PathBuf = std::iter::repeat_n(Component::ParentDir, base.len() - common).collect();
    relative.extend(&path[common..]);
    Some(relative)
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn join()
    {
        // The home is relative to the root
        let sandbox = IoSandbox::from_root_and_home("root", "home");
        assert_eq!(sandbox.home_root_unsandboxed(), Path::new("root/home"));
        assert_eq!(sandbox.join(Path::new("a")), Path::new("root/home/a"));
        assert_eq!(sandbox.join(Path::new("/a")), Path::new("root/a"));
        assert_eq!(sandbox.join_root(Path::new("a")), Path::new("root/a"));
        assert_eq!(sandbox.join_root(Path::new("/a")), Path::new("root/a"));

        // Without home: the root
        let sandbox = IoSandbox::new("root");
        assert_eq!(sandbox.home(), Path::new(""));
        assert_eq!(sandbox.join(Path::new("a")), Path::new("root/a"));

        // Without root: unsandboxed
        let global = IoSandbox::global();
        assert_eq!(global.join(Path::new("a")), Path::new("a"));
        assert_eq!(global.join(Path::new("/a")), Path::new("/a"));
        assert_eq!(global.with_home("assets").join(Path::new("a")), Path::new("assets/a"));
    }

    #[test]
    fn with_home()
    {
        let sandbox = IoSandbox::new("root");
        assert_eq!(sandbox.with_home("a/./b/..").home(), Path::new("a"));
        assert_eq!(sandbox.with_home("a").with_home("b").home(), Path::new("a/b"));
        assert_eq!(sandbox.with_home("a").with_home("/b").home(), Path::new("b"));
        assert_eq!(sandbox.with_home("a").home_root_unsandboxed(), Path::new("root/a"));
        // Just data: outside of the root is fine
        assert_eq!(sandbox.with_home("../..").home(), Path::new("../.."));
    }

    #[test]
    fn current_is_restored()
    {
        let mut a = IoSandbox::new("a");
        let b = IoSandbox::new("b");
        let (a_interned, b_interned) = (a.to_interned(), b.to_interned());
        assert_eq!(IoSandbox::current(), IoSandbox::global().to_interned());

        // Fully qualified: `ScopedWith` is also in scope
        Scoped::scope(&mut a, || {
            assert_eq!(IoSandbox::current(), a_interned);
            {
                let _guard = b.enter();
                assert_eq!(IoSandbox::current(), b_interned);
            }
            assert_eq!(IoSandbox::current(), a_interned);
        });
        assert_eq!(IoSandbox::current(), IoSandbox::global().to_interned());

        let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            Scoped::scope(&mut a, || {
                Scoped::begin(&mut b.clone());
                panic!("inside the sandbox")
            })
        }));
        assert!(panicked.is_err());
        assert_eq!(IoSandbox::current(), IoSandbox::global().to_interned());

        Scoped::begin(&mut a);
        assert_eq!(IoSandbox::current(), a_interned);
        Scoped::end(&mut a);
        assert_eq!(IoSandbox::current(), IoSandbox::global().to_interned());
    }

    #[test]
    fn current_of_another_thread()
    {
        let _guard = IoSandbox::new("a").enter();
        assert_eq!(std::thread::spawn(IoSandbox::current).join().unwrap(), IoSandbox::process_default());
    }
}

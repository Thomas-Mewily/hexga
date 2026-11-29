use hexga_io::{FileKind, FileType, Io, prelude::*};
use std::{
    borrow::Cow,
    fs,
    sync::{Arc, RwLock},
    time::{Duration, SystemTime},
};

/// A fresh, empty directory for one test, canonicalized.
fn test_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from("_tmp").join("hexga_io_sandbox_tests").join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    Io.normalize_lexically(&dir).unwrap()
}

fn sandbox(root: PathBuf) -> IoSandboxPathBuf {
    IoSandboxPathBuf { root }
}

#[test]
fn read_and_write_in_the_sandbox() {
    let dir = test_dir("read_and_write_in_the_sandbox");
    fs::create_dir_all(dir.join("root").join("home")).unwrap();
    fs::write(dir.join("secret.txt"), "secret").unwrap();
    let fs = SandboxedFileSystem::new(Io, sandbox(dir.join("root")));

    // Relative to the root: `a` and `/a` are the same
    fs.write_bytes_at("home/a.txt", b"a").unwrap();
    assert_eq!(fs::read(dir.join("root").join("home").join("a.txt")).unwrap(), b"a");
    assert_eq!(fs.read_bytes("/home/a").unwrap().as_ref(), b"a");

    // The root is invisible: the paths start with `/`
    assert_eq!(fs.resolve_path("home/a").unwrap(), Path::new("/home/a.txt"));
    assert_eq!(fs.normalize_lexically("home/../home/./a.txt").unwrap(), Path::new("/home/a.txt"));
    let content: Vec<PathBuf> = fs.read_dir_at("home").unwrap().into_iter().map(Result::unwrap).collect();
    assert_eq!(content, [PathBuf::from("/home/a.txt")]);

    // Outside of the root
    assert_eq!(fs.read_bytes("../secret").unwrap_err().kind(), IoErrorKind::PermissionDenied);
    assert!(fs.write_bytes_at("../created.txt", b"x").is_err());
    assert!(fs.rename_at("home/a.txt", "../moved.txt").is_err());
    assert!(!dir.join("created.txt").exists() && !dir.join("moved.txt").exists());

    // Io: the disk, without sandbox
    assert_eq!(Io.read_bytes(dir.join("secret")).unwrap().as_ref(), b"secret");
}

#[test]
fn cursor() {
    let dir = test_dir("cursor");
    fs::create_dir_all(dir.join("levels")).unwrap();
    fs::write(dir.join("levels").join("level1.txt"), "level1").unwrap();
    fs::write(dir.join("wall.txt"), "wall").unwrap();

    let mut cursor = FsCursor::new(Arc::new(SandboxedFileSystem::new(Io, sandbox(dir.clone()))));
    cursor.set_current_dir("levels").unwrap();
    assert_eq!(&**cursor.current_dir(), Path::new("/levels"));
    assert_eq!(cursor.read_bytes("level1").unwrap().as_ref(), b"level1");
    // `..` stay inside the root
    assert_eq!(cursor.read_bytes("../wall").unwrap().as_ref(), b"wall");
    assert!(cursor.read_bytes("../../wall").is_err());
    // Only existing directories
    assert!(cursor.set_current_dir("missing").is_err());
    assert!(cursor.set_current_dir("level1.txt").is_err());
}

#[test]
fn current_file_system() {
    let dir = test_dir("current_file_system");
    fs::create_dir_all(dir.join("mods").join("foo")).unwrap();
    fs::write(dir.join("mods").join("foo").join("level.txt"), "foo").unwrap();
    fs::write(dir.join("mods").join("bar.txt"), "bar").unwrap();
    let default = Fs.current();

    Fs.sandbox_root(&dir, || {
        assert_eq!(&*Fs.current_dir(), Path::new("/"));
        assert_eq!(Fs.read_bytes("mods/foo/level").unwrap().as_ref(), b"foo");

        Fs.cd("mods").unwrap();
        assert_eq!(Fs.read_bytes("foo/level").unwrap().as_ref(), b"foo");
        // Starting with a dot: relative to the current directory, otherwise to the root
        Fs.sandbox_root("./foo", || {
            assert_eq!(Fs.read_bytes("level").unwrap().as_ref(), b"foo");
            assert!(Fs.read_bytes("../bar").is_err());
        });
        Fs.sandbox_root("foo", || assert!(Fs.read_bytes("level").is_err()));

        let level = Fs.scope_current_dir("foo", || Fs.read_bytes("level").unwrap()).unwrap();
        assert_eq!(level.as_ref(), b"foo");
        assert_eq!(&*Fs.current_dir(), Path::new("/mods"));
    });
    assert_eq!(Fs.current(), default);

    // Restored even after a panic
    let panicked = std::panic::catch_unwind(|| Fs.sandbox_root(&dir, || panic!("inside the scope")));
    assert!(panicked.is_err());
    assert_eq!(Fs.current(), default);

    // A sandbox can be scoped
    Scoped::scope(&mut sandbox(dir.join("mods")), || assert_eq!(Fs.read_bytes("foo/level").unwrap().as_ref(), b"foo"));
    assert_eq!(Fs.current(), default);
}

#[test]
fn modified() {
    let dir = test_dir("modified");
    let fs = SandboxedFileSystem::new(Io, sandbox(dir.clone()));
    fs.write_bytes_at("a.txt", b"a").unwrap();

    let time = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000);
    fs.set_modified("a", time).unwrap();
    assert_eq!(fs.modified("a").unwrap(), time);
    assert_eq!(fs.modified_at("a.txt").unwrap(), Io.modified_at(dir.join("a.txt")).unwrap());
}

#[test]
fn invalid_sandbox_is_ok_but_fail() {
    let fs = SandboxedFileSystem::new(Io, sandbox(PathBuf::from("\0")));
    assert!(fs.read_bytes("a").is_err());
    assert!(fs.write_bytes_at("a.txt", b"a").is_err());
}

/// The disk, with virtual links: no platform specific code, and no privilege needed.
/// Every operation follow the links, like the platform does with the real ones.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
struct LinkFs;

impl hexga_core::prelude::Handle for LinkFs {}

/// The links of [`LinkFs`] (canonicalized): `(link, target)`.
static LINKS: RwLock<Vec<(PathBuf, PathBuf)>> = RwLock::new(Vec::new());

impl LinkFs {
    /// Make `link` a link to `target`.
    fn link(target: &Path, link: &Path) {
        LINKS.write().unwrap().push((Io.normalize_lexically(link).unwrap(), Io.normalize_lexically(target).unwrap()));
    }

    /// Where the path is on the disk: the links are followed.
    fn follow(path: &Path) -> PathBuf {
        let path = Io.normalize_lexically(path).unwrap_or_else(|_| path.to_path_buf());
        let links = LINKS.read().unwrap();
        links.iter().find_map(|(link, target)| Some(target.join(path.strip_prefix(link).ok()?))).unwrap_or(path)
    }
}

impl FileSystemDynRead for LinkFs {
    fn dyn_try_exist_at(&self, path: &Path) -> IoResult<bool> {
        Io.dyn_try_exist_at(&Self::follow(path))
    }
    fn dyn_read_bytes_at(&self, path: &Path) -> IoResult<Cow<'static, [u8]>> {
        Io.dyn_read_bytes_at(&Self::follow(path))
    }
    fn dyn_read_dir_at(&self, path: &Path) -> IoResult<Vec<IoResult<PathBuf>>> {
        // Seen in the link, not in its target
        let content = Io.dyn_read_dir_at(&Self::follow(path))?;
        Ok(content.into_iter().map(|p| p.map(|p| path.join(p.file_name().unwrap_or_default()))).collect())
    }
    fn dyn_read_link_at(&self, path: &Path) -> IoResult<PathBuf> {
        Io.dyn_read_link_at(&Self::follow(path))
    }
    fn dyn_file_type_at(&self, path: &Path) -> IoResult<FileType> {
        Io.dyn_file_type_at(&Self::follow(path))
    }
    fn dyn_modified_at(&self, path: &Path) -> IoResult<SystemTime> {
        Io.dyn_modified_at(&Self::follow(path))
    }
    fn dyn_resolve_paths(&self, path: &Path) -> IoResult<Vec<PathBuf>> {
        // Seen in the link, not in its target
        let path = self.normalize_lexically(path)?;
        let resolved = Io.dyn_resolve_paths(&Self::follow(&path))?;
        Ok(resolved.iter().filter_map(|p| p.file_name()).map(|name| path.with_file_name(name)).collect())
    }
    fn dyn_absolute(&self, path: &Path) -> IoResult<PathBuf> {
        Io.dyn_absolute(path)
    }
    /// Used by the sandbox to check where the path really is.
    fn dyn_canonicalize(&self, path: &Path) -> IoResult<PathBuf> {
        Io.dyn_canonicalize(&Self::follow(path))
    }
}

impl FileSystemDynWrite for LinkFs {
    fn dyn_write_bytes_at(&self, path: &Path, value: &[u8]) -> IoResult {
        Io.dyn_write_bytes_at(&Self::follow(path), value)
    }
    fn dyn_create_dir(&self, path: &Path) -> IoResult {
        Io.dyn_create_dir(&Self::follow(path))
    }
    fn dyn_remove_at(&self, path: &Path) -> IoResult {
        Io.dyn_remove_at(&Self::follow(path))
    }
    fn dyn_rename_at(&self, from: &Path, to: &Path) -> IoResult {
        Io.dyn_rename_at(&Self::follow(from), &Self::follow(to))
    }
    fn dyn_set_modified_at(&self, path: &Path, time: SystemTime) -> IoResult {
        Io.dyn_set_modified_at(&Self::follow(path), time)
    }
}

/// Inside of the root, but through a link that point outside: denied.
#[test]
fn link_outside_of_the_root() {
    let dir = test_dir("link_outside_of_the_root");
    fs::create_dir_all(dir.join("root")).unwrap();
    fs::create_dir_all(dir.join("outside")).unwrap();
    fs::write(dir.join("outside").join("secret.txt"), "secret").unwrap();
    let linked = dir.join("root").join("linked");
    LinkFs::link(&dir.join("outside"), &linked);

    // Without sandbox: the link is followed
    assert_eq!(LinkFs.read_bytes_at(linked.join("secret.txt")).unwrap().as_ref(), b"secret");

    let fs = SandboxedFileSystem::new(LinkFs, sandbox(dir.join("root")));
    let denied = IoErrorKind::PermissionDenied;
    assert_eq!(fs.read_bytes_at("linked/secret.txt").unwrap_err().kind(), denied);
    assert_eq!(fs.read_bytes("linked/secret").unwrap_err().kind(), denied);
    assert_eq!(fs.write_bytes_at("linked/created.txt", b"x").unwrap_err().kind(), denied);
    assert_eq!(fs.rename_at("linked/secret.txt", "moved.txt").unwrap_err().kind(), denied);
    assert_eq!(fs.remove_at("linked/secret.txt").unwrap_err().kind(), denied);

    assert!(!dir.join("outside").join("created.txt").exists());
    assert!(!dir.join("root").join("moved.txt").exists());
    assert_eq!(fs::read_to_string(dir.join("outside").join("secret.txt")).unwrap(), "secret");
}

/// A real symbolic link to a directory. `false` if the platform refuse to create it (ex: Windows without the privilege).
fn symlink_dir(target: &Path, link: &Path) -> bool {
    #[cfg(unix)]
    let created = std::os::unix::fs::symlink(target, link);
    #[cfg(windows)]
    let created = std::os::windows::fs::symlink_dir(target, link);
    match created {
        Ok(()) => true,
        Err(e) => {
            eprintln!("skipped: can't create a symbolic link: {e}");
            false
        }
    }
}

/// The real links are seen as links, and their target is a path of the sandbox.
#[test]
fn read_link_in_the_sandbox() {
    let dir = test_dir("read_link_in_the_sandbox");
    fs::create_dir_all(dir.join("root").join("inside")).unwrap();
    fs::create_dir_all(dir.join("outside")).unwrap();
    let root = dir.join("root");
    if !symlink_dir(&root.join("inside"), &root.join("absolute")) {
        return;
    }
    assert!(symlink_dir(&dir.join("outside"), &root.join("escape")));
    assert!(symlink_dir(Path::new("inside"), &root.join("relative")));

    assert_eq!(Io.file_type_at(root.join("absolute")).unwrap(), Some(FileKind::Symlink));
    assert_eq!(Io.file_type_at(root.join("inside")).unwrap(), Some(FileKind::Dir));

    let fs = SandboxedFileSystem::new(Io, sandbox(root.clone()));
    // The real path of the target is not revealed
    assert_eq!(fs.read_link_at("absolute").unwrap(), Path::new("/inside"));
    assert_eq!(fs.read_link_at("relative").unwrap(), Path::new("inside"));
    assert_eq!(fs.read_link_at("escape").unwrap_err().kind(), IoErrorKind::PermissionDenied);
}

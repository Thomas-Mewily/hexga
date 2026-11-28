use hexga_io::prelude::*;
use hexga_io::{FileSystemReadRoot, FileSystemReadRootUnsandboxed, FileSystemWriteRoot, FileSystemWriteRootUnsandboxed, FileType};
use std::{
    borrow::Cow,
    fs,
    sync::RwLock,
    time::{Duration, SystemTime},
};

/// A fresh, empty directory for one test, canonicalized.
fn test_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from("_tmp").join("hexga_io_sandbox_tests").join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    Io.canonicalize_root_unsandboxed(&dir).unwrap()
}

#[test]
fn read_and_write_in_the_sandbox() {
    let dir = test_dir("read_and_write_in_the_sandbox");
    fs::create_dir_all(dir.join("root").join("home")).unwrap();
    fs::write(dir.join("secret.txt"), "secret").unwrap();
    let sandbox = IoSandboxPathBuf::from_root_and_home(dir.join("root"), "home");
    let _guard = sandbox.enter();

    // Relative to the home
    Io.write_bytes_at("a.txt", b"a").unwrap();
    assert_eq!(fs::read(dir.join("root").join("home").join("a.txt")).unwrap(), b"a");
    assert_eq!(Io.read_bytes("a").unwrap().as_ref(), b"a");
    assert_eq!(Io.resolve_path("a").unwrap(), Path::new("a.txt"));

    // Starting with `/`, or the `_root` functions: relative to the root
    assert_eq!(Io.read_bytes("/home/a").unwrap().as_ref(), b"a");
    assert_eq!(Io.read_bytes_root("home/a.txt").unwrap().as_ref(), b"a");
    assert_eq!(Io.resolve_path_root("home/a").unwrap(), Path::new("home").join("a.txt"));
    assert_eq!(Io.canonicalize("../home/./a.txt").unwrap(), Path::new("a.txt"));

    // The content of a directory is in the same kind of path
    let content: Vec<PathBuf> = Io.read_dir_at(".").unwrap().into_iter().map(Result::unwrap).collect();
    assert_eq!(content, [PathBuf::from("a.txt")]);
    let content: Vec<PathBuf> = Io.read_dir_root_at("home").unwrap().into_iter().map(Result::unwrap).collect();
    assert_eq!(content, [Path::new("home").join("a.txt")]);

    // Outside of the root
    let error = Io.read_bytes("../../secret").unwrap_err();
    assert_eq!(error.kind(), IoErrorKind::PermissionDenied);
    assert!(Io.read_bytes_root("../secret.txt").is_err());
    assert!(Io.write_bytes_at("../../created.txt", b"x").is_err());
    assert!(Io.rename_at("a.txt", "../../moved.txt").is_err());
    assert!(!dir.join("created.txt").exists() && !dir.join("moved.txt").exists());

    // Unsandboxed: nothing is checked
    assert_eq!(Io.read_bytes_root_unsandboxed(&dir.join("secret")).unwrap().as_ref(), b"secret");
}

#[test]
fn modified() {
    let dir = test_dir("modified");
    let sandbox = IoSandbox::new(&dir);
    let _guard = sandbox.enter();
    Io.write_bytes_at("a.txt", b"a").unwrap();

    let time = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000);
    Io.set_modified("a", time).unwrap();
    assert_eq!(Io.modified("a").unwrap(), time);
    assert_eq!(Io.modified_at("a.txt").unwrap(), time);
    assert_eq!(Io.modified_root("/a").unwrap(), time);
    assert_eq!(Io.modified_root_unsandboxed_at(&dir.join("a.txt")).unwrap(), time);

    let later = time + Duration::from_secs(60);
    Io.set_modified_root_at("a.txt", later).unwrap();
    assert_eq!(Io.modified_root_at("a.txt").unwrap(), later);
    Io.set_modified_root_unsandboxed(&dir.join("a"), time).unwrap();
    assert_eq!(Io.modified_root_unsandboxed(&dir.join("a")).unwrap(), time);

    assert!(Io.modified("missing").is_err());
    assert_eq!(Io.set_modified("../a", time).unwrap_err().kind(), IoErrorKind::PermissionDenied);
}

#[test]
fn invalid_sandbox_is_ok_but_fail() {
    // Just data: no error when created, every operation fail
    let sandbox = IoSandbox::new("\0");
    let _guard = sandbox.enter();
    assert!(Io.read_bytes("a").is_err());
    assert!(Io.write_bytes_at("a.txt", b"a").is_err());
    assert!(!Io.exist("a"));
}

#[test]
fn process_default() {
    let dir = test_dir("process_default");
    fs::write(dir.join("a.txt"), "a").unwrap();
    let sandbox = IoSandbox::new(&dir);

    IoSandbox::set_process_default(&sandbox);
    // Used by the threads that didn't begin a sandbox
    let read = std::thread::spawn(|| Io.read_bytes("a").map(|bytes| bytes.to_vec())).join().unwrap();
    assert_eq!(read.unwrap(), b"a");
    {
        let _guard = IoSandbox::global().enter();
        assert_eq!(IoSandbox::current(), IoSandbox::global().to_interned());
    }
    assert_eq!(IoSandbox::current(), sandbox.to_interned());

    IoSandbox::set_process_default(&IoSandbox::global());
    assert_eq!(IoSandbox::current(), IoSandbox::global().to_interned());
}

/// The disk, with virtual links: no platform specific code, and no privilege needed.
/// Every operation follow the links, like the platform does with the real ones.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
struct LinkFs;

impl hexga_core::prelude::Handle for LinkFs {}

/// The links of [`LinkFs`] (unsandboxed and canonicalized): `(link, target)`.
static LINKS: RwLock<Vec<(PathBuf, PathBuf)>> = RwLock::new(Vec::new());

impl LinkFs {
    /// Make `link` a link to `target` (unsandboxed paths).
    fn link(target: &Path, link: &Path) {
        let canonical = |path: &Path| Io.canonicalize_root_unsandboxed(path).unwrap();
        LINKS.write().unwrap().push((canonical(link), canonical(target)));
    }

    /// Where the path is on the disk: the links are followed.
    fn follow(path: &Path) -> PathBuf {
        let path = Io.canonicalize_root_unsandboxed(path).unwrap_or_else(|_| path.to_path_buf());
        let links = LINKS.read().unwrap();
        links.iter().find_map(|(link, target)| Some(target.join(path.strip_prefix(link).ok()?))).unwrap_or(path)
    }
}

impl FileSystemReadRootUnsandboxed for LinkFs {
    fn try_exist_root_unsandboxed_at(&mut self, path: &Path) -> IoResult<bool> {
        Io.try_exist_root_unsandboxed_at(&Self::follow(path))
    }
    fn read_bytes_root_unsandboxed_at(&mut self, path: &Path) -> IoResult<Cow<'static, [u8]>> {
        Io.read_bytes_root_unsandboxed_at(&Self::follow(path))
    }
    fn read_dir_root_unsandboxed_at(&mut self, path: &Path) -> IoResult<Vec<IoResult<PathBuf>>> {
        // Seen in the link, not in its target
        let content = Io.read_dir_root_unsandboxed_at(&Self::follow(path))?;
        Ok(content.into_iter().map(|p| p.map(|p| path.join(p.file_name().unwrap_or_default()))).collect())
    }
    fn read_link_root_unsandboxed_at(&mut self, path: &Path) -> IoResult<PathBuf> {
        Io.read_link_root_unsandboxed_at(&Self::follow(path))
    }
    fn file_type_root_unsandboxed_at(&mut self, path: &Path) -> IoResult<FileType> {
        Io.file_type_root_unsandboxed_at(&Self::follow(path))
    }
    fn modified_root_unsandboxed_at(&mut self, path: &Path) -> IoResult<SystemTime> {
        Io.modified_root_unsandboxed_at(&Self::follow(path))
    }
    fn resolve_paths_root_unsandboxed(&mut self, path: &Path) -> IoResult<Vec<PathBuf>> {
        // Seen in the link, not in its target
        let path = self.canonicalize_root_unsandboxed(path)?;
        let resolved = Io.resolve_paths_root_unsandboxed(&Self::follow(&path))?;
        Ok(resolved.iter().filter_map(|p| p.file_name()).map(|name| path.with_file_name(name)).collect())
    }
    fn canonicalize_root_unsandboxed(&mut self, path: &Path) -> IoResult<PathBuf> {
        Io.canonicalize_root_unsandboxed(path)
    }
    /// Used by the sandbox to check where the path really is.
    fn real_path_root_unsandboxed(&mut self, path: &Path) -> IoResult<PathBuf> {
        Io.real_path_root_unsandboxed(&Self::follow(path))
    }
}

impl FileSystemWriteRootUnsandboxed for LinkFs {
    fn write_bytes_root_unsandboxed_at(&mut self, path: &Path, value: &[u8]) -> IoResult {
        Io.write_bytes_root_unsandboxed_at(&Self::follow(path), value)
    }
    fn create_dir_root_unsandboxed(&mut self, path: &Path) -> IoResult {
        Io.create_dir_root_unsandboxed(&Self::follow(path))
    }
    fn remove_root_unsandboxed_at(&mut self, path: &Path) -> IoResult {
        Io.remove_root_unsandboxed_at(&Self::follow(path))
    }
    fn rename_root_unsandboxed_at(&mut self, from: &Path, to: &Path) -> IoResult {
        Io.rename_root_unsandboxed_at(&Self::follow(from), &Self::follow(to))
    }
    fn set_modified_root_unsandboxed_at(&mut self, path: &Path, time: SystemTime) -> IoResult {
        Io.set_modified_root_unsandboxed_at(&Self::follow(path), time)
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

    // Unsandboxed: the link is followed
    assert_eq!(LinkFs.read_bytes_root_unsandboxed_at(&linked.join("secret.txt")).unwrap().as_ref(), b"secret");

    let sandbox = IoSandboxPathBuf::new(dir.join("root"));
    let _guard = sandbox.enter();
    let denied = IoErrorKind::PermissionDenied;
    assert_eq!(LinkFs.read_bytes_at("linked/secret.txt").unwrap_err().kind(), denied);
    assert_eq!(LinkFs.read_bytes("linked/secret").unwrap_err().kind(), denied);
    assert_eq!(LinkFs.resolve_path("linked/secret").unwrap_err().kind(), denied);
    assert_eq!(LinkFs.write_bytes_at("linked/created.txt", b"x").unwrap_err().kind(), denied);
    assert_eq!(LinkFs.rename_at("linked/secret.txt", "moved.txt").unwrap_err().kind(), denied);
    assert_eq!(LinkFs.remove_at("linked/secret.txt").unwrap_err().kind(), denied);

    assert!(!dir.join("outside").join("created.txt").exists());
    assert!(!dir.join("root").join("moved.txt").exists());
    assert_eq!(fs::read_to_string(dir.join("outside").join("secret.txt")).unwrap(), "secret");
}

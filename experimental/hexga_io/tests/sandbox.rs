use hexga_io::{FileKind, FsGlobal, IoMetadata, IoReadDir, IoReadFile, IoWriteFile, SystemTime, prelude::*};
use std::{
    fs,
    sync::RwLock,
    time::Duration,
};

/// A fresh, empty directory for one test, canonicalized.
fn test_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from("_tmp").join("hexga_io_sandbox_tests").join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    std::path::absolute(&dir).unwrap()
}

fn sandbox(root: PathBuf) -> IoSandboxPathBuf {
    IoSandboxPathBuf::new(root)
}

#[test]
fn read_and_write_in_the_sandbox() {
    let dir = test_dir("read_and_write_in_the_sandbox");
    fs::create_dir_all(dir.join("root").join("home")).unwrap();
    fs::write(dir.join("secret.txt"), "secret").unwrap();
    let fs = FsSandboxed::new(FsGlobal, sandbox(dir.join("root")));

    // Relative to the root: `a` and `/a` are the same
    fs.write_bytes_at("home/a.txt", b"a").unwrap();
    assert_eq!(fs::read(dir.join("root").join("home").join("a.txt")).unwrap(), b"a");
    assert_eq!(fs.read_bytes("/home/a").unwrap().as_ref(), b"a");

    // The root is invisible: the paths start with `/`
    assert_eq!(fs.resolve_path("home/a").unwrap(), Path::new("home/a.txt"));
    assert_eq!(NormalizeLexically::normalize_lexically(Path::new("/home/../home/./a.txt")).unwrap(), Path::new("/home/a.txt"));
    let content: Vec<PathBuf> = fs.read_dir_at("home").unwrap().into_iter().map(Result::unwrap).collect();
    assert_eq!(content, [PathBuf::from("/home/a.txt")]);

    // Outside of the root
    assert_eq!(fs.read_bytes("../secret").unwrap_err().kind(), IoErrorKind::PermissionDenied);
    assert!(fs.write_bytes_at("../created.txt", b"x").is_err());
    assert!(fs.move_to_at("home/a.txt", "../moved.txt").is_err());
    assert!(!dir.join("created.txt").exists() && !dir.join("moved.txt").exists());

    // Io: the disk, without sandbox
    assert_eq!(FsGlobal.read_bytes(dir.join("secret")).unwrap().as_ref(), b"secret");
}

#[test]
fn current_fs_cwd() {
    let dir = test_dir("cursor");
    fs::create_dir_all(dir.join("levels")).unwrap();
    fs::write(dir.join("levels").join("level1.txt"), "level1").unwrap();
    fs::write(dir.join("wall.txt"), "wall").unwrap();

    let mut cursor = CurrentWorkingDirectory::new(FileSystem::new(FsSandboxed::new(FsGlobal, sandbox(dir.clone()))));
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

    Fs.sandbox_root_fn(&dir, || {
        assert_eq!(&*Fs.current_dir(), Path::new("/"));
        assert_eq!(Fs.read_bytes("mods/foo/level").unwrap().as_ref(), b"foo");

        Fs.cd("mods").unwrap();
        assert_eq!(Fs.read_bytes("foo/level").unwrap().as_ref(), b"foo");
        // Starting with a dot: relative to the current directory, otherwise to the root
        Fs.sandbox_root_fn("./foo", || {
            assert_eq!(Fs.read_bytes("level").unwrap().as_ref(), b"foo");
            assert!(Fs.read_bytes("../bar").is_err());
        });
        Fs.sandbox_root_fn("foo", || assert!(Fs.read_bytes("level").is_err()));

        let level = Fs.scope_current_dir_fn("foo", || Fs.read_bytes("level").unwrap()).unwrap();
        assert_eq!(level.as_ref(), b"foo");
        assert_eq!(&*Fs.current_dir(), Path::new("/mods"));
    });
    assert_eq!(Fs.current(), default);

    // Restored even after a panic
    let panicked = std::panic::catch_unwind(|| Fs.sandbox_root_fn(&dir, || panic!("inside the scope")));
    assert!(panicked.is_err());
    assert_eq!(Fs.current(), default);

    // A sandbox can be scoped
    Scope::scope_fn(&mut sandbox(dir.join("mods")), |_| assert_eq!(Fs.read_bytes("foo/level").unwrap().as_ref(), b"foo"));
    assert_eq!(Fs.current(), default);
}

#[test]
fn modified() {
    let dir = test_dir("modified");
    let fs = FsSandboxed::new(FsGlobal, sandbox(dir.clone()));
    fs.write_bytes_at("a.txt", b"a").unwrap();

    let time = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000);
    fs.set_modification_time("a", time).unwrap();
    assert_eq!(fs.modified("a").unwrap(), time);
    assert_eq!(fs.modified_at("a.txt").unwrap(), FsGlobal.modified_at(dir.join("a.txt")).unwrap());

    let metadata: IoMetadata = fs.metadata("a").unwrap();
    assert_eq!(metadata.file_type(), Some(FileKind::File));
    assert_eq!(metadata.len(), 1);
    assert_eq!(metadata.modified(), Some(time));
    assert_eq!(fs.file_type("/").unwrap(), Some(FileKind::Dir));

    // Only some platforms can change it
    match fs.set_creation_time("a", time) {
        Ok(()) => assert_eq!(fs.metadata("a").unwrap().created(), Some(time)),
        Err(e) => assert_eq!(e.kind(), IoErrorKind::Unsupported),
    }
}

#[test]
fn invalid_sandbox_is_ok_but_fail() {
    let fs = FsSandboxed::new(FsGlobal, sandbox(PathBuf::from("\0")));
    assert!(fs.read_bytes("a").is_err());
    assert!(fs.write_bytes_at("a.txt", b"a").is_err());
}

/// The disk, with virtual links: no platform specific code, and no privilege needed.
/// Every operation follow the links, like the platform does with the real ones.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
struct LinkFs;

impl hexga_core::prelude::CloneHandle for LinkFs {}

/// The links of [`LinkFs`] (canonicalized): `(link, target)`.
static LINKS: RwLock<Vec<(PathBuf, PathBuf)>> = RwLock::new(Vec::new());

impl LinkFs {
    /// Make `link` a link to `target`.
    fn link(target: &Path, link: &Path) {
        LINKS.write().unwrap().push((NormalizeLexically::normalize_lexically(Path::new(link)).unwrap(), NormalizeLexically::normalize_lexically(Path::new(target)).unwrap()));
    }

    /// Where the path is on the disk: the links are followed.
    fn follow(path: &Path) -> PathBuf {
        let path = NormalizeLexically::normalize_lexically(Path::new(path)).unwrap_or_else(|_| path.to_path_buf());
        let links = LINKS.read().unwrap();
        links.iter().find_map(|(link, target)| Some(target.join(path.strip_prefix(link).ok()?))).unwrap_or(path)
    }
}

impl FileSystemDynRead for LinkFs {
    fn dyn_try_exist_at(&self, path: &Path) -> IoResult<bool> {
        FsGlobal.dyn_try_exist_at(&Self::follow(path))
    }
    fn dyn_read_file_at(&self, path: &Path) -> IoResult<IoReadFile> {
        FsGlobal.dyn_read_file_at(&Self::follow(path))
    }
    fn dyn_read_dir_at(&self, path: &Path) -> IoResult<IoReadDir> {
        // Seen in the link, not in its target
        let content = FsGlobal.dyn_read_dir_at(&Self::follow(path))?;
        let path = path.to_path_buf();
        Ok(Box::new(content.map(move |p| p.map(|p| path.join(p.file_name().unwrap_or_default())))))
    }
    fn dyn_read_link_at(&self, path: &Path) -> IoResult<PathBuf> {
        FsGlobal.dyn_read_link_at(&Self::follow(path))
    }
    fn dyn_metadata_at(&self, path: &Path) -> IoResult<IoMetadata> {
        FsGlobal.dyn_metadata_at(&Self::follow(path))
    }
    /// Used by the sandbox to check where the path really is.
    fn dyn_canonicalize(&self, path: &Path) -> IoResult<PathBuf> {
        FsGlobal.dyn_canonicalize(&Self::follow(path))
    }
}

impl FileSystemDynWrite for LinkFs {
    fn dyn_create_file_at(&self, path: &Path) -> IoResult<IoWriteFile> {
        FsGlobal.dyn_create_file_at(&Self::follow(path))
    }
    fn dyn_append_file_at(&self, path: &Path) -> IoResult<IoWriteFile> {
        FsGlobal.dyn_append_file_at(&Self::follow(path))
    }
    fn dyn_create_dir(&self, path: &Path) -> IoResult {
        FsGlobal.dyn_create_dir(&Self::follow(path))
    }
    fn dyn_remove_at(&self, path: &Path) -> IoResult {
        FsGlobal.dyn_remove_at(&Self::follow(path))
    }
    fn dyn_move_to_at(&self, from: &Path, to: &Path) -> IoResult {
        FsGlobal.dyn_move_to_at(&Self::follow(from), &Self::follow(to))
    }
    fn dyn_set_creation_time_at(&self, path: &Path, time: SystemTime) -> IoResult {
        FsGlobal.dyn_set_creation_time_at(&Self::follow(path), time)
    }
    fn dyn_set_modification_time_at(&self, path: &Path, time: SystemTime) -> IoResult {
        FsGlobal.dyn_set_modification_time_at(&Self::follow(path), time)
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

    let fs = FsSandboxed::new(LinkFs, sandbox(dir.join("root")));
    let denied = IoErrorKind::PermissionDenied;
    assert_eq!(fs.read_bytes_at("linked/secret.txt").unwrap_err().kind(), denied);
    assert_eq!(fs.read_bytes("linked/secret").unwrap_err().kind(), denied);
    assert_eq!(fs.write_bytes_at("linked/created.txt", b"x").unwrap_err().kind(), denied);
    assert_eq!(fs.move_to_at("linked/secret.txt", "moved.txt").unwrap_err().kind(), denied);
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

    assert_eq!(FsGlobal.file_type_at(root.join("absolute")).unwrap(), Some(FileKind::Symlink));
    assert_eq!(FsGlobal.file_type_at(root.join("inside")).unwrap(), Some(FileKind::Dir));

    let fs = FsSandboxed::new(FsGlobal, sandbox(root.clone()));
    // The real path of the target is not revealed
    assert_eq!(fs.read_link_at("absolute").unwrap(), Path::new("/inside"));
    assert_eq!(fs.read_link_at("relative").unwrap(), Path::new("inside"));
    assert_eq!(fs.read_link_at("escape").unwrap_err().kind(), IoErrorKind::PermissionDenied);
}

#[test]
fn rename_only_change_the_name() {
    let dir = test_dir("rename_only_change_the_name");
    let fs = FsSandboxed::new(FsGlobal, sandbox(dir.clone()));
    fs.write_bytes_at("dir/notes.txt", b"notes").unwrap();

    // Resolved: the extension is kept
    assert_eq!(fs.rename("dir/notes", "todo").unwrap(), Path::new("dir/todo.txt"));
    assert_eq!(fs::read(dir.join("dir").join("todo.txt")).unwrap(), b"notes");
    // Not resolved: the extension is part of the name
    assert_eq!(fs.rename_at("dir/todo.txt", "todo.md").unwrap(), Path::new("dir/todo.md"));
    assert!(dir.join("dir").join("todo.md").exists() && !dir.join("dir").join("todo.txt").exists());

    // Only a name: it can't move the file
    for name in ["a/b", "..", ".", "", "b/"] {
        assert_eq!(fs.rename_at("dir/todo.md", name).unwrap_err().kind(), IoErrorKind::InvalidInput, "{name}");
    }

    // Move it elsewhere: the destination is used as it is
    fs.move_to("dir/todo", "moved.md").unwrap();
    assert!(dir.join("moved.md").exists());
}

#[test]
fn copy() {
    let dir = test_dir("copy");
    let fs = FsSandboxed::new(FsGlobal, sandbox(dir.clone()));
    fs.write_bytes_at("src/a.txt", b"a").unwrap();
    fs.write_bytes_at("src/sub/b.txt", b"b").unwrap();

    // A file, resolved
    assert_eq!(fs.copy("src/a", "copy/a.txt").unwrap(), Path::new("copy/a.txt"));
    assert_eq!(fs::read(dir.join("copy").join("a.txt")).unwrap(), b"a");
    // A directory and its content
    fs.copy_at("src", "tree").unwrap();
    assert_eq!(fs::read(dir.join("tree").join("sub").join("b.txt")).unwrap(), b"b");
    assert_eq!(fs::read(dir.join("src").join("a.txt")).unwrap(), b"a");

    // The same path: nothing to do
    fs.copy_at("src/a.txt", "src/a.txt").unwrap();
    assert_eq!(fs::read(dir.join("src").join("a.txt")).unwrap(), b"a");

    // `dest` inside of `src`: copied once, as it was before the copy (even deeper than its parent)
    fs.copy_at("src", "src/sub/inner").unwrap();
    let inner = dir.join("src").join("sub").join("inner");
    assert_eq!(fs::read(inner.join("a.txt")).unwrap(), b"a");
    assert_eq!(fs::read(inner.join("sub").join("b.txt")).unwrap(), b"b");
    assert!(!inner.join("sub").join("inner").exists());

    // An existing directory is replaced, not merged
    fs.write_bytes_at("tree/old.txt", b"old").unwrap();
    fs.copy_at("src/sub/inner/sub", "tree").unwrap();
    assert!(dir.join("tree").join("b.txt").exists() && !dir.join("tree").join("old.txt").exists());

    // `src` inside of `dest`: `dest` is replaced by it
    fs.write_bytes_at("outer/keep/c.txt", b"c").unwrap();
    fs.write_bytes_at("outer/other.txt", b"other").unwrap();
    fs.copy_at("outer/keep", "outer").unwrap();
    assert_eq!(fs::read(dir.join("outer").join("c.txt")).unwrap(), b"c");
    assert!(!dir.join("outer").join("other.txt").exists() && !dir.join("outer").join("keep").exists());
    assert_eq!(fs::read_dir(&dir).unwrap().filter(|e| e.as_ref().unwrap().file_name().to_string_lossy().contains(".copy")).count(), 0);
    // Outside of the root
    assert_eq!(fs.copy_at("src/a.txt", "../a.txt").unwrap_err().kind(), IoErrorKind::PermissionDenied);
    // Without sandbox: the platform copy
    FsGlobal.copy_at(dir.join("src"), dir.join("global")).unwrap();
    assert_eq!(fs::read(dir.join("global").join("sub").join("b.txt")).unwrap(), b"b");
    let global = dir.join("global");
    FsGlobal.copy_at(&global, global.join("inner")).unwrap();
    assert!(global.join("inner").join("sub").join("b.txt").exists() && !global.join("inner").join("inner").exists());
    FsGlobal.copy_at(global.join("inner"), &global).unwrap();
    assert!(global.join("sub").join("b.txt").exists() && !global.join("inner").exists());
}

/// A directory copied inside the sandbox can't bring a file from outside through a link.
#[test]
fn copy_a_link_outside_of_the_root() {
    let dir = test_dir("copy_a_link_outside_of_the_root");
    fs::create_dir_all(dir.join("root").join("src")).unwrap();
    fs::create_dir_all(dir.join("outside")).unwrap();
    fs::write(dir.join("outside").join("secret.txt"), "secret").unwrap();
    LinkFs::link(&dir.join("outside"), &dir.join("root").join("src").join("linked"));

    let fs = FsSandboxed::new(LinkFs, sandbox(dir.join("root")));
    assert_eq!(fs.copy_at("src/linked", "copy").unwrap_err().kind(), IoErrorKind::PermissionDenied);
    assert_eq!(fs.copy_at("src/linked/secret.txt", "copy/secret.txt").unwrap_err().kind(), IoErrorKind::PermissionDenied);
    assert!(!dir.join("root").join("copy").exists());
}

#[test]
fn permissions() {
    let dir = test_dir("permissions");
    fs::write(dir.join("a.txt"), "a").unwrap();
    let denied = IoErrorKind::PermissionDenied;

    let read_only = FsSandboxed::new(FsGlobal, sandbox(dir.clone()).read_only());
    assert_eq!(read_only.read_bytes("a").unwrap().as_ref(), b"a");
    assert_eq!(read_only.read_dir_at("/").unwrap().count(), 1);
    assert_eq!(read_only.write_bytes_at("b.txt", b"b").unwrap_err().kind(), denied);
    assert_eq!(read_only.remove_at("a.txt").unwrap_err().kind(), denied);
    assert_eq!(read_only.move_to_at("a.txt", "c.txt").unwrap_err().kind(), denied);
    assert_eq!(read_only.copy_at("a.txt", "c.txt").unwrap_err().kind(), denied);
    assert!(dir.join("a.txt").exists() && !dir.join("b.txt").exists() && !dir.join("c.txt").exists());

    let write_only = FsSandboxed::new(FsGlobal, sandbox(dir.clone()).with_read(false));
    write_only.write_bytes_at("b.txt", b"b").unwrap();
    assert_eq!(fs::read(dir.join("b.txt")).unwrap(), b"b");
    assert_eq!(write_only.read_bytes_at("b.txt").unwrap_err().kind(), denied);
    assert_eq!(write_only.metadata_at("b.txt").unwrap_err().kind(), denied);
    // Only the root is checked to know if it exist
    assert!(write_only.exist_at("b.txt"));

    // Kept when scoped, and when sandboxed again inside of it
    Scope::scope_fn(&mut sandbox(dir.clone()).read_only(), |_| {
        assert_eq!(Fs.read_bytes("a").unwrap().as_ref(), b"a");
        assert_eq!(Fs.write_bytes_at("d.txt", b"d").unwrap_err().kind(), denied);
        Fs.sandbox_root_fn("/", || assert_eq!(Fs.write_bytes_at("d.txt", b"d").unwrap_err().kind(), denied));
    });
    assert!(!dir.join("d.txt").exists());
}

#[test]
fn change_the_sandbox_of_a_sandboxed_file_system() {
    let dir = test_dir("change_the_sandbox_of_a_sandboxed_file_system");
    fs::create_dir_all(dir.join("inner")).unwrap();
    fs::write(dir.join("inner").join("a.txt"), "a").unwrap();

    let fs = FsSandboxed::new(FsGlobal, sandbox(dir.clone()));
    assert!(fs.can_read() && fs.can_write());
    let fs = fs.read_only();
    assert!(fs.can_read() && !fs.can_write());
    assert_eq!(fs.write_bytes_at("b.txt", b"b").unwrap_err().kind(), IoErrorKind::PermissionDenied);

    let fs = fs.with_root(dir.join("inner"));
    assert_eq!(fs.root(), dir.join("inner"));
    assert_eq!(fs.read_bytes("a").unwrap().as_ref(), b"a");
}

/// The scope ends when the guard is dropped, also when unwinding.
#[test]
fn scoped_guard() {
    let dir = test_dir("scoped_guard");
    fs::write(dir.join("a.txt"), "a").unwrap();
    let default = Fs.current();

    let mut sandboxed = sandbox(dir.clone());
    let guard = sandboxed.scope();
    assert_eq!(&*Fs.current_dir(), Path::new("/"));
    assert_eq!(Fs.read_bytes("a").unwrap().as_ref(), b"a");
    drop(guard);
    assert_eq!(Fs.current(), default);

    let panicked = std::panic::catch_unwind(|| {
        let mut sandboxed = sandbox(dir.clone());
        let _guard = sandboxed.scope();
        panic!("inside the scope");
    });
    assert!(panicked.is_err());
    assert_eq!(Fs.current(), default);
}

#[test]
fn open_files() {
    use std::io::{Read, Seek, SeekFrom, Write};
    let dir = test_dir("open_files");
    let fs = FsSandboxed::new(FsGlobal, sandbox(dir.clone()));

    let mut file = fs.create_file_at("a.txt").unwrap();
    file.write_all(b"hello").unwrap();
    drop(file);
    fs.append_file_at("a.txt").unwrap().write_all(b" world").unwrap();
    assert_eq!(fs::read(dir.join("a.txt")).unwrap(), b"hello world");

    // Only a part of it
    let mut file = fs.read_file("a").unwrap();
    file.seek(SeekFrom::Start(6)).unwrap();
    let mut end = String::new();
    file.read_to_string(&mut end).unwrap();
    assert_eq!(end, "world");

    // Checked by the sandbox
    assert_eq!(fs.read_file_at("../a.txt").err().unwrap().kind(), IoErrorKind::PermissionDenied);
    let read_only = FsSandboxed::new(FsGlobal, sandbox(dir.clone()).read_only());
    assert_eq!(read_only.create_file_at("b.txt").err().unwrap().kind(), IoErrorKind::PermissionDenied);
    assert_eq!(read_only.append_file_at("a.txt").err().unwrap().kind(), IoErrorKind::PermissionDenied);

    // The default `dyn_read_bytes_at` / `dyn_write_bytes_at` (`LinkFs` only open files): the parents are created
    LinkFs.write_bytes_at(dir.join("sub").join("c.txt"), b"c").unwrap();
    assert_eq!(LinkFs.read_bytes_at(dir.join("sub").join("c.txt")).unwrap().as_ref(), b"c");
}

/// Every scope of [`Fs`] also has a guard, usable as [`Fs`].
#[test]
fn scope_guards() {
    let dir = test_dir("scope_guards");
    fs::create_dir(dir.join("foo")).unwrap();
    fs::write(dir.join("foo/a.txt"), "a").unwrap();
    let default = Fs.current();
    {
        let root = Fs.sandbox_root(&dir);
        assert_eq!(root.read_bytes("foo/a").unwrap().as_ref(), b"a");
        {
            let foo = Fs.scope_current_dir("foo").unwrap();
            assert_eq!(foo.read_bytes("a").unwrap().as_ref(), b"a");
        }
        assert!(Fs.scope_current_dir("missing").is_err());
        assert_eq!(&*Fs.current_dir(), Path::new("/"));

        let memory = Fs.scope_with(&FileSystem::new(hexga_io::FsMemory::default()));
        assert!(memory.read_bytes("foo/a").is_err());
        drop(memory);

        let _cursor = Fs.scope_with(&default);
        assert_eq!(Fs.current(), default);
    }
    assert_eq!(Fs.current(), default);
}

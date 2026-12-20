use hexga_asset::prelude::*;
use hexga_core::prelude::CloneHandle;
use hexga_encoding::{FileErrorKind, prelude::*};
use hexga_io::{FsGlobal, IoMetadata, IoReadDir, IoReadFile, IoWriteFile, prelude::*};
use hexga_io::SystemTime;
use std::{fs, sync::RwLock};

/// A fresh, empty directory for one test (in the global file system), canonicalized.
fn test_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from("_tmp").join("hexga_sandbox_tests").join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    std::path::absolute(dir).unwrap()
}

/// A cursor at the root of the file system `fs` sandboxed at `root`.
fn sandboxed<F: FileSystemDyn>(fs: F, root: PathBuf) -> CurrentWorkingDirectory {
    CurrentWorkingDirectory::from_fs(FsSandboxed::new(fs, IoSandboxPathBuf::new(root)))
}

fn is_permission_denied(error: &FileError) -> bool {
    matches!(&error.kind, FileErrorKind::Io(e) if e.kind() == IoErrorKind::PermissionDenied)
}

#[test]
fn load_in_a_sandbox() {
    let dir = test_dir("load_in_a_sandbox");
    fs::write(dir.join("a.txt"), "a").unwrap();
    let cursor = sandboxed(FsGlobal, dir.clone());

    let a = Asset::<String>::load_in("a", cursor.clone()).unwrap();
    assert_eq!(*a.value(), "a");
    assert_eq!(a.get_path(), Some(PathBuf::from("a")));
    assert_eq!(a.current_fs_cwd(), cursor);

    // The current cursor is used by default
    assert!(Fs.scope_fn_with(cursor.clone(), |_| Asset::<String>::load("a")).unwrap().ptr_eq(&a));
    // The sandbox is part of the identity: another file system is another asset
    let global = Asset::<String>::load(dir.join("a.txt")).unwrap();
    assert!(!global.ptr_eq(&a));
}

#[test]
fn outside_of_the_root() {
    let dir = test_dir("outside_of_the_root");
    fs::create_dir_all(dir.join("root")).unwrap();
    fs::write(dir.join("outside.txt"), "outside").unwrap();
    fs::write(dir.join("root").join("inside.txt"), "inside").unwrap();
    let cursor = sandboxed(FsGlobal, dir.join("root"));

    let error = Asset::<String>::load_in("../outside", cursor.clone()).unwrap_err();
    assert!(is_permission_denied(&error), "{error:?}");
    let error = File::<String>::load_in("../outside", cursor.clone()).unwrap_err();
    assert!(is_permission_denied(&error), "{error:?}");

    let mut inside = Asset::<String>::load_in("/inside", cursor.clone()).unwrap();
    assert_eq!(*inside.value(), "inside");

    // Can't be moved outside
    assert!(inside.set_path(Some("../moved")).is_err());
    assert!(inside.rename_path("../moved.txt").is_err());
    assert_eq!(inside.get_path(), Some(PathBuf::from("/inside")));
    assert!(!dir.join("moved.txt").exists());
}

#[test]
fn relative_to_the_current_dir() {
    let dir = test_dir("relative_to_the_current_dir");
    fs::create_dir_all(dir.join("levels")).unwrap();
    fs::create_dir_all(dir.join("textures")).unwrap();
    fs::write(dir.join("textures").join("wall.txt"), "wall").unwrap();
    let root = sandboxed(FsGlobal, dir.clone());
    let mut levels = root.clone();
    levels.set_current_dir("levels").unwrap();

    // The path stays relative to the current directory of the cursor
    let mut wall = Asset::<String>::load_in("../textures/wall", levels.clone()).unwrap();
    assert_eq!(wall.get_path(), Some(PathBuf::from("../textures/wall")));
    assert_eq!(&**wall.current_fs_cwd().current_dir(), Path::new("/levels"));

    // The same file from another current directory is the same asset
    assert!(Asset::<String>::load_in("textures/wall", root).unwrap().ptr_eq(&wall));
    assert!(Asset::<String>::load_in("/textures/wall", levels.clone()).unwrap().ptr_eq(&wall));

    // Hot reload with the relative path
    fs::write(dir.join("textures").join("wall.txt"), "edited").unwrap();
    wall.try_hot_reload().unwrap();
    assert_eq!(*wall.value(), "edited");

    let error = Asset::<String>::load_in("../../wall", levels).unwrap_err();
    assert!(is_permission_denied(&error), "{error:?}");
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Level {
    wall: Asset<String>,
}
impl Save for Level {}
impl Load for Level {}

#[test]
fn nested_assets_use_the_same_cursor() {
    let dir = test_dir("nested_assets_use_the_same_cursor");
    fs::write(dir.join("wall.txt"), "wall").unwrap();
    let cursor = sandboxed(FsGlobal, dir.clone());

    // The nested asset is saved with its path relative to its cursor
    let wall = Asset::<String>::load_in("wall", cursor.clone()).unwrap();
    let mut level = File::<Level>::from_path_and_value_in(Some("level.ron".into()), Level { wall: wall.clone_handle() }, cursor.clone());
    level.save_forced().unwrap();
    drop(level);
    let content = fs::read_to_string(dir.join("level.ron")).unwrap();
    assert!(content.contains("\"wall\""), "{content}");
    assert!(!content.contains("nested_assets_use_the_same_cursor"), "{content}");

    // And loaded with the cursor of the level
    let level = File::<Level>::load_in("level", cursor.clone()).unwrap();
    assert!(level.wall.ptr_eq(&wall));
    assert_eq!(level.wall.current_fs_cwd(), cursor);

    // With another cursor, `wall` is relative to the current directory of the process
    assert!(File::<Level>::load(dir.join("level")).is_err());
}

#[test]
fn cursor_of_asset_and_file() {
    fn cursor_of<A: GetFsCwd>(value: &A) -> CurrentWorkingDirectory {
        value.current_fs_cwd()
    }

    let dir = test_dir("cursor_of_asset_and_file");
    fs::write(dir.join("a.txt"), "a").unwrap();
    let cursor = sandboxed(FsGlobal, dir);
    assert_eq!(cursor_of(&Asset::<String>::load_in("a", cursor.clone()).unwrap()), cursor);
    assert_eq!(cursor_of(&File::<String>::load_in("a", cursor.clone()).unwrap()), cursor);
}

/// The disk, with virtual links: no platform specific code, and no privilege needed.
/// Every operation follow the links, like the platform does with the real ones.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
struct LinkFs;

impl CloneHandle for LinkFs {}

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

/// Loaded / created through a link that point outside of the root: denied.
#[test]
fn link_outside_of_the_root() {
    let dir = test_dir("link_outside_of_the_root");
    fs::create_dir_all(dir.join("root")).unwrap();
    fs::create_dir_all(dir.join("outside")).unwrap();
    fs::write(dir.join("outside").join("secret.txt"), "secret").unwrap();
    LinkFs::link(&dir.join("outside"), &dir.join("root").join("linked"));
    LinkFs::link(&dir.join("missing"), &dir.join("root").join("broken"));
    let fs = sandboxed(LinkFs, dir.join("root"));

    let error = Asset::<String>::load_in("linked/secret", fs.clone()).unwrap_err();
    assert!(is_permission_denied(&error), "{error:?}");
    let error = File::<String>::load_in("linked/secret", fs.clone()).unwrap_err();
    assert!(is_permission_denied(&error), "{error:?}");

    // A link to a missing directory: outside of the root too
    let error = File::<String>::try_from_path_and_value_in(Some("broken/created.txt".into()), "x".to_owned(), fs).unwrap_err();
    assert!(is_permission_denied(&error), "{error:?}");
    assert!(!dir.join("missing").exists());
}

/// The file is checked again before each read / write / rename: it can have been replaced by a link since.
#[test]
fn replaced_by_a_link_outside_of_the_root() {
    let dir = test_dir("replaced_by_a_link_outside_of_the_root");
    let sub = dir.join("root").join("sub");
    fs::create_dir_all(&sub).unwrap();
    fs::create_dir_all(dir.join("outside")).unwrap();
    for name in ["a.txt", "b.txt"] {
        fs::write(sub.join(name), "inside").unwrap();
        fs::write(dir.join("outside").join(name), "secret").unwrap();
    }
    let fs = sandboxed(LinkFs, dir.join("root"));
    let mut asset = Asset::<String>::load_in("sub/a", fs.clone()).unwrap();
    let mut file = File::<String>::load_in("sub/b", fs).unwrap();

    // `sub` is replaced by a link to `outside`
    LinkFs::link(&dir.join("outside"), &sub);

    // Not read
    let error = asset.try_hot_reload().unwrap_err();
    assert!(is_permission_denied(&error), "{error:?}");
    assert_eq!(*asset.value(), "inside");
    let error = file.try_hot_reload().unwrap_err();
    assert!(is_permission_denied(&error), "{error:?}");
    assert_eq!(*file.value(), "inside");

    // Not written
    *asset.value_mut() = "edited".to_owned();
    let error = asset.save().unwrap_err();
    assert!(is_permission_denied(&error), "{error:?}");
    *file.value_mut() = "edited".to_owned();
    let error = file.save().unwrap_err();
    assert!(is_permission_denied(&error), "{error:?}");

    // Not moved: they keep their path
    assert_eq!(asset.rename_path("moved_a.txt").unwrap_err().kind(), IoErrorKind::PermissionDenied);
    assert_eq!(file.rename_path("moved_b.txt").unwrap_err().kind(), IoErrorKind::PermissionDenied);
    assert_eq!(asset.get_path(), Some(PathBuf::from("sub/a")));
    assert_eq!(file.get_path(), Some(PathBuf::from("sub/b")));

    // Not saved when dropped either
    drop((asset, file));
    for name in ["a.txt", "b.txt"] {
        assert_eq!(fs::read_to_string(dir.join("outside").join(name)).unwrap(), "secret");
    }
    assert!(!dir.join("root").join("moved_a.txt").exists());
    assert!(!dir.join("root").join("moved_b.txt").exists());
}

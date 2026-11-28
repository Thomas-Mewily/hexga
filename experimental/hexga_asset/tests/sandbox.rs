use hexga_asset::prelude::*;
use hexga_core::prelude::Handle;
use hexga_encoding::{FileErrorKind, prelude::*};
use hexga_io::{FileSystemReadRootUnsandboxed, FileSystemWriteRootUnsandboxed, FileType, prelude::*};
use std::{borrow::Cow, fs, sync::RwLock, time::SystemTime};

/// A fresh, empty directory for one test (in the global file system).
fn test_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from("_tmp").join("hexga_sandbox_tests").join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn is_permission_denied(error: &FileError) -> bool {
    matches!(&error.kind, FileErrorKind::Io(e) if e.kind() == IoErrorKind::PermissionDenied)
}

#[test]
fn load_in_the_home() {
    use hexga_core::prelude::Get;

    let dir = test_dir("load_in_the_home");
    fs::write(dir.join("a.txt"), "a").unwrap();
    let sandbox = IoSandbox::new(&dir);

    let a = Asset::<String>::load_in_sandbox("a", &sandbox).unwrap();
    assert_eq!(*a.value(), "a");
    assert_eq!(a.sandbox(), sandbox.to_interned());
    // Relative to the home / root of its sandbox
    assert_eq!(a.get_path(), Some(PathBuf::from("a")));
    assert_eq!(a.get_path_root(), Some(PathBuf::from("a")));
    let unsandboxed = Io.canonicalize(dir.join("a.txt")).unwrap();
    assert_eq!(a.get_path_root_unsandboxed(), Some(unsandboxed.clone()));

    // The current sandbox is only changed during the load
    assert_eq!(IoSandbox::current(), IoSandbox::global().to_interned());
    {
        let _guard = sandbox.enter();
        assert!(Assets::of::<String>().contains("a"));
        assert!(Assets::of::<String>().get("a").unwrap().ptr_eq(&a));
    }

    // The same file from another sandbox is the same asset: it keep its sandbox
    let global = Asset::<String>::load(dir.join("a")).unwrap();
    assert!(global.ptr_eq(&a));
    assert_eq!(global.get_path(), Some(PathBuf::from("a")));
    assert_eq!(global.get_path_in(&IoSandbox::global()), Some(unsandboxed.to_portable_path()));
}

#[test]
fn outside_of_the_root() {
    use hexga_core::prelude::Get;

    let dir = test_dir("outside_of_the_root");
    fs::create_dir_all(dir.join("root")).unwrap();
    fs::write(dir.join("outside.txt"), "outside").unwrap();
    fs::write(dir.join("root").join("inside.txt"), "inside").unwrap();
    let sandbox = IoSandboxPathBuf::new(dir.join("root"));

    let error = Asset::<String>::load_in_sandbox("../outside", &sandbox).unwrap_err();
    assert!(is_permission_denied(&error), "{error:?}");

    // `/` is the root of the sandbox
    let inside = Asset::<String>::load_in_sandbox("/inside", &sandbox).unwrap();
    assert_eq!(*inside.value(), "inside");
    let unsandboxed = Io.canonicalize(dir.join("outside.txt")).unwrap();
    assert!(Asset::<String>::load_in_sandbox(&unsandboxed, &sandbox).is_err());

    // Nothing is created outside of the root
    let error = {
        let _guard = sandbox.enter();
        File::<String>::try_from_path_and_value(Some("../created".into()), "created".to_owned()).unwrap_err()
    };
    assert!(is_permission_denied(&error), "{error:?}");
    assert!(Asset::<String>::try_load_or_default_in_sandbox("../created", &sandbox).is_err());
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);

    // A loaded asset is not visible outside of the root
    let outside = Asset::<String>::load(&unsandboxed).unwrap();
    assert!(Assets::of::<String>().contains(&unsandboxed));
    {
        let _guard = sandbox.enter();
        assert!(!Assets::of::<String>().contains("../outside"));
        assert!(Assets::of::<String>().get(&unsandboxed).is_none());
    }
    drop(outside);
}

#[test]
fn set_path_stay_in_the_root() {
    let dir = test_dir("set_path_stay_in_the_root");
    fs::create_dir_all(dir.join("root")).unwrap();
    fs::write(dir.join("root").join("a.txt"), "a").unwrap();
    let sandbox = IoSandboxPathBuf::new(dir.join("root"));

    // Resolved in the sandbox of the asset, not the current one
    let mut a = Asset::<String>::load_in_sandbox("a", &sandbox).unwrap();
    a.rename_path("b").unwrap();
    assert_eq!(a.get_path(), Some(PathBuf::from("b")));
    assert!(dir.join("root").join("b.txt").exists());

    let error = a.set_path(Some("../escaped")).unwrap_err();
    assert_eq!(error.kind(), IoErrorKind::PermissionDenied);
    assert!(a.rename_path("../escaped").is_err());
    assert!(a.set_path_root_unsandboxed(Some(dir.join("escaped.txt"))).is_err());
    assert_eq!(a.get_path(), Some(PathBuf::from("b")));
    assert!(dir.join("root").join("b.txt").exists());

    // The root and unsandboxed variants
    a.set_path_root(Some("c")).unwrap();
    assert_eq!(a.get_path_root(), Some(PathBuf::from("c")));
    let d = Io.canonicalize(dir.join("root").join("d.txt")).unwrap();
    a.set_path_root_unsandboxed(Some(&d)).unwrap();
    assert_eq!(a.get_path_root_unsandboxed(), Some(d));

    // Same for the files
    let mut file = File::<String>::load_in_sandbox("b", &sandbox).unwrap();
    assert_eq!(file.get_path(), Some(PathBuf::from("b")));
    assert!(file.set_path(Some("../escaped")).is_err());
    file.set_path(Some("e")).unwrap();
    assert_eq!(file.get_path(), Some(PathBuf::from("e")));
}

#[test]
fn with_home() {
    let dir = test_dir("with_home");
    fs::create_dir_all(dir.join("levels")).unwrap();
    fs::create_dir_all(dir.join("textures")).unwrap();
    fs::write(dir.join("textures").join("wall.txt"), "wall").unwrap();
    let sandbox = IoSandbox::new(&dir);

    let levels = sandbox.with_home("levels");
    assert_eq!(levels.root(), sandbox.root());
    assert_eq!(levels.home(), Path::new("levels"));
    assert_eq!(levels.home_root_unsandboxed(), sandbox.root().join("levels"));

    // Can go outside of the home, but not outside of the root
    let wall = Asset::<String>::load_in_sandbox("../textures/wall", &levels).unwrap();
    assert_eq!(*wall.value(), "wall");
    assert_eq!(wall.get_path(), Some(PathBuf::from("../textures/wall")));
    assert_eq!(wall.get_path_root(), Some(PathBuf::from("textures/wall")));
    assert_eq!(wall.get_path_in(&sandbox), Some(PathBuf::from("textures/wall")));
    let error = Asset::<String>::load_in_sandbox("../../wall", &levels).unwrap_err();
    assert!(is_permission_denied(&error), "{error:?}");

    // Going above the root and back inside is fine
    let same = Asset::<String>::load_in_sandbox("../../with_home/textures/wall", &levels).unwrap();
    assert!(same.ptr_eq(&wall));

    // A home outside of the root is just data: the paths are still checked
    let above = sandbox.with_home("..");
    assert!(Asset::<String>::load_in_sandbox("wall", &above).is_err());
    assert!(Asset::<String>::load_in_sandbox("/textures/wall", &above).unwrap().ptr_eq(&wall));
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Level {
    wall: Asset<String>,
}
impl Save for Level {}
impl Load for Level {}

#[test]
fn nested_assets_use_the_same_sandbox() {
    let dir = test_dir("nested_assets_use_the_same_sandbox");
    let mod_dir = dir.join("mod");
    fs::create_dir_all(&mod_dir).unwrap();
    fs::write(mod_dir.join("wall.txt"), "wall").unwrap();
    let sandbox = IoSandbox::new(&mod_dir);

    // The nested asset is saved relative to the home of its sandbox
    let wall = Asset::<String>::load_in_sandbox("wall", &sandbox).unwrap();
    let mut level = File::<Level>::from_path_and_value(Some(mod_dir.join("level.ron")), Level { wall: wall.clone_handle() });
    level.save_forced().unwrap();
    drop(level);
    let content = fs::read_to_string(mod_dir.join("level.ron")).unwrap();
    assert!(content.contains("wall"), "{content}");
    assert!(!content.contains("nested_assets_use_the_same_sandbox"), "{content}");

    // And loaded in the sandbox of the level
    let level = File::<Level>::load_in_sandbox("level", &sandbox).unwrap();
    assert!(level.wall.ptr_eq(&wall));
    assert_eq!(*level.wall.value(), "wall");

    // Without the sandbox, `wall` is relative to the current directory
    assert!(File::<Level>::load(mod_dir.join("level")).is_err());
}

#[test]
fn data_sandbox() {
    let data = IoSandbox::data();
    let home = Io.canonicalize(data.root().join("hexga_sandbox_tests")).unwrap();
    let _ = fs::remove_dir_all(&home);
    let sandbox = data.with_home("hexga_sandbox_tests");
    assert_eq!(sandbox.home(), Path::new("hexga_sandbox_tests"));
    assert_eq!(sandbox.home_root_unsandboxed(), data.root().join("hexga_sandbox_tests"));

    let mut a = {
        let _guard = sandbox.enter();
        File::<String>::from_path_and_value(Some("a.txt".into()), "a".to_owned())
    };
    a.save_forced().unwrap();
    assert!(home.join("a.txt").exists());
    assert_eq!(a.get_path(), Some(PathBuf::from("a")));
    assert_eq!(a.get_path_root(), Some(PathBuf::from("hexga_sandbox_tests/a")));
    assert_eq!(a.get_path_root_unsandboxed(), Some(home.join("a.txt")));

    // The extracted path is relative to the home of its sandbox
    let (path, value) = a.into_path_and_value();
    assert_eq!(path, Some(PathBuf::from("a.txt")));
    let b = {
        let _guard = sandbox.enter();
        File::<String>::from_path_and_value(path, value)
    };
    assert_eq!(b.get_path_root_unsandboxed(), Some(home.join("a.txt")));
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

/// Loaded / created through a link that point outside of the root: denied.
#[test]
fn link_outside_of_the_root() {
    let dir = Io.canonicalize(test_dir("link_outside_of_the_root")).unwrap();
    fs::create_dir_all(dir.join("root")).unwrap();
    fs::create_dir_all(dir.join("outside")).unwrap();
    fs::write(dir.join("outside").join("secret.txt"), "secret").unwrap();
    LinkFs::link(&dir.join("outside"), &dir.join("root").join("linked"));
    LinkFs::link(&dir.join("missing"), &dir.join("root").join("broken"));
    let sandbox = IoSandboxPathBuf::new(dir.join("root"));

    let error = Asset::<String, LinkFs>::load_in_fs_and_sandbox("linked/secret", LinkFs, &sandbox).unwrap_err();
    assert!(is_permission_denied(&error), "{error:?}");
    let error = File::<String, LinkFs>::load_in_fs_and_sandbox("linked/secret", LinkFs, &sandbox).unwrap_err();
    assert!(is_permission_denied(&error), "{error:?}");

    // A link to a missing directory: outside of the root too
    let error = {
        let _guard = sandbox.enter();
        File::<String, LinkFs>::try_from_path_and_value_in_fs(Some("broken/created.txt".into()), "x".to_owned(), LinkFs).unwrap_err()
    };
    assert!(is_permission_denied(&error), "{error:?}");
    assert!(!dir.join("missing").exists());
}

/// The file is checked again before each read / write / rename: it can have been replaced by a link since.
#[test]
fn replaced_by_a_link_outside_of_the_root() {
    let dir = Io.canonicalize(test_dir("replaced_by_a_link_outside_of_the_root")).unwrap();
    let sub = dir.join("root").join("sub");
    fs::create_dir_all(&sub).unwrap();
    fs::create_dir_all(dir.join("outside")).unwrap();
    for name in ["a.txt", "b.txt"] {
        fs::write(sub.join(name), "inside").unwrap();
        fs::write(dir.join("outside").join(name), "secret").unwrap();
    }
    let sandbox = IoSandboxPathBuf::new(dir.join("root"));
    let mut asset = Asset::<String, LinkFs>::load_in_fs_and_sandbox("sub/a", LinkFs, &sandbox).unwrap();
    let mut file = File::<String, LinkFs>::load_in_fs_and_sandbox("sub/b", LinkFs, &sandbox).unwrap();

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

    // Not moved (the asset / file use the destination anyway, inside of the root)
    assert_eq!(asset.rename_path("moved_a.txt").unwrap_err().kind(), IoErrorKind::PermissionDenied);
    assert_eq!(file.rename_path("moved_b.txt").unwrap_err().kind(), IoErrorKind::PermissionDenied);

    // Saved when dropped: inside of the root
    drop((asset, file));
    for name in ["a.txt", "b.txt"] {
        assert_eq!(fs::read_to_string(dir.join("outside").join(name)).unwrap(), "secret");
    }
    assert_eq!(fs::read_to_string(dir.join("root").join("moved_a.txt")).unwrap(), "edited");
    assert_eq!(fs::read_to_string(dir.join("root").join("moved_b.txt")).unwrap(), "edited");
}

#[test]
fn get_sandbox_of_asset_and_file() {
    fn sandbox_of<A: GetSandbox>(value: &A) -> IoSandboxInternedPath {
        value.sandbox()
    }

    let dir = Io.canonicalize(test_dir("get_sandbox_of_asset_and_file")).unwrap();
    fs::write(dir.join("a.txt"), "a").unwrap();
    let sandbox = IoSandboxPathBuf::new(dir.clone());
    let asset = Asset::<String>::load_in_sandbox("a", &sandbox).unwrap();
    let file = File::<String>::load_in_sandbox("a", &sandbox).unwrap();
    assert_eq!(sandbox_of(&asset), sandbox.to_interned());
    assert_eq!(sandbox_of(&file), sandbox.to_interned());
}

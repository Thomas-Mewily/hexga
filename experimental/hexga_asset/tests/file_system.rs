//! The file system is stored inside the assets and files, like an allocator:
//! the same path in two file systems are two assets.
use hexga_asset::prelude::*;
use hexga_core::prelude::{Get, Handle, Length};
use hexga_io::{FileType, Io, prelude::*};
use std::{borrow::Cow, fs, time::SystemTime};

/// A file system inside a folder of the disk: two folders are two different file systems.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct FolderFs(std::sync::Arc<Path>);

impl Handle for FolderFs {}

impl FolderFs {
    /// The path on the disk.
    fn disk(&self, path: &Path) -> PathBuf {
        self.0.join(path)
    }

    /// The path in this file system.
    fn local(&self, disk: PathBuf) -> IoResult<PathBuf> {
        let root = Io.normalize_lexically(&*self.0)?;
        disk.strip_prefix(&root)
            .map(Path::to_path_buf)
            .map_err(|_| IoError::new(IoErrorKind::InvalidInput, "outside of the folder"))
    }
}

impl FileSystemDynRead for FolderFs {
    fn dyn_read_bytes_at(&self, path: &Path) -> IoResult<Cow<'static, [u8]>> {
        Io.dyn_read_bytes_at(&self.disk(path))
    }
    fn dyn_read_dir_at(&self, path: &Path) -> IoResult<Vec<IoResult<PathBuf>>> {
        Ok(Io.dyn_read_dir_at(&self.disk(path))?.into_iter().map(|p| self.local(p?)).collect())
    }
    fn dyn_read_link_at(&self, path: &Path) -> IoResult<PathBuf> {
        Io.dyn_read_link_at(&self.disk(path))
    }
    fn dyn_file_type_at(&self, path: &Path) -> IoResult<FileType> {
        Io.dyn_file_type_at(&self.disk(path))
    }
    fn dyn_modified_at(&self, path: &Path) -> IoResult<SystemTime> {
        Io.dyn_modified_at(&self.disk(path))
    }
    fn dyn_resolve_paths(&self, path: &Path) -> IoResult<Vec<PathBuf>> {
        Io.dyn_resolve_paths(&self.disk(path))?.into_iter().map(|p| self.local(p)).collect()
    }
    fn dyn_absolute(&self, path: &Path) -> IoResult<PathBuf> {
        self.local(Io.normalize_lexically(self.disk(path))?)
    }
}

impl FileSystemDynWrite for FolderFs {
    fn dyn_write_bytes_at(&self, path: &Path, value: &[u8]) -> IoResult {
        Io.dyn_write_bytes_at(&self.disk(path), value)
    }
    fn dyn_create_dir(&self, path: &Path) -> IoResult {
        Io.dyn_create_dir(&self.disk(path))
    }
    fn dyn_remove_at(&self, path: &Path) -> IoResult {
        Io.dyn_remove_at(&self.disk(path))
    }
    fn dyn_rename_at(&self, from: &Path, to: &Path) -> IoResult {
        Io.dyn_rename_at(&self.disk(from), &self.disk(to))
    }
    fn dyn_set_modified_at(&self, path: &Path, time: SystemTime) -> IoResult {
        Io.dyn_set_modified_at(&self.disk(path), time)
    }
}

/// The tests share the global manager (`len` count all the assets of the type).
static MANAGER: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn two_file_systems() {
    let _lock = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
    let dir = PathBuf::from("_tmp").join("hexga_file_system_tests").join("two_file_systems");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("a")).unwrap();
    fs::create_dir_all(dir.join("b")).unwrap();
    fs::write(dir.join("a").join("x.txt"), "in a").unwrap();
    fs::write(dir.join("b").join("x.txt"), "in b").unwrap();
    let a = FsCursor::from_fs(FolderFs(dir.join("a").into()));
    let b = FsCursor::from_fs(FolderFs(dir.join("b").into()));

    // The same path in two file systems: two assets
    let in_a = Asset::<String>::load_in("x", a.clone_handle()).unwrap();
    let mut in_b = Asset::<String>::load_in("x", b.clone_handle()).unwrap();
    assert_eq!(*in_a.value(), "in a");
    assert_eq!(*in_b.value(), "in b");
    assert!(!in_a.ptr_eq(&in_b));
    assert_eq!(in_a.get_path(), Some(PathBuf::from("x")));

    // The same path in the same file system: the same asset
    assert!(Asset::<String>::load_in("x.txt", a.clone_handle()).unwrap().ptr_eq(&in_a));

    // Saved in its own file system
    *in_b.value_mut() = "edited".to_owned();
    in_b.save().unwrap();
    assert_eq!(fs::read_to_string(dir.join("b").join("x.txt")).unwrap(), "edited");
    assert_eq!(fs::read_to_string(dir.join("a").join("x.txt")).unwrap(), "in a");

    // Found by path in the file system of the handle
    let assets_in_a = Assets::of_in::<String>(a.clone_handle());
    assert!(assets_in_a.get("x").unwrap().ptr_eq(&in_a));
    assert_eq!(assets_in_a.len(), 2);

    // Same for the files
    let file = File::<String>::load_in("x", b.clone_handle()).unwrap();
    assert_eq!(*file.value(), "edited");
    assert_eq!(file.cursor(), b);
}

#[test]
fn set_file_system() {
    let _lock = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
    let dir = PathBuf::from("_tmp").join("hexga_file_system_tests").join("set_file_system");
    let _ = fs::remove_dir_all(&dir);
    for folder in ["a", "b", "c"] {
        fs::create_dir_all(dir.join(folder)).unwrap();
    }
    fs::write(dir.join("a").join("x.txt"), "in a").unwrap();
    fs::write(dir.join("b").join("x.txt"), "in b").unwrap();
    let a = FsCursor::from_fs(FolderFs(dir.join("a").into()));
    let b = FsCursor::from_fs(FolderFs(dir.join("b").into()));
    let c = FsCursor::from_fs(FolderFs(dir.join("c").into()));

    // Comparisons use the file system
    let file_a = File::<String>::load_in("x", a.clone_handle()).unwrap();
    let in_b = File::<String>::from_path_and_value_in(Some("x".into()), "in a".to_owned(), b.clone_handle());
    assert_eq!(file_a.value(), in_b.value());
    assert_ne!(file_a, in_b);
    drop(in_b.into_value());

    // File: not found in `c`, nothing changed
    let mut file = file_a.clone();
    assert_eq!(file.set_cursor(c.clone_handle()).unwrap_err().0, c);
    assert_eq!(file.cursor(), a);
    // Found in `b`: loaded from it, the unsaved changes saved in `a`
    *file.value_mut() = "edited in a".to_owned();
    file.set_cursor(b.clone_handle()).unwrap();
    assert_eq!(file.cursor(), b);
    assert_eq!(*file.value(), "in b");
    assert_eq!(fs::read_to_string(dir.join("a").join("x.txt")).unwrap(), "edited in a");
    drop(file_a);

    // Asset: same, and moved in the manager
    let mut asset = Asset::<String>::load_in("x", a.clone_handle()).unwrap();
    assert!(asset.set_cursor(c.clone_handle()).is_err());
    assert_eq!(asset.cursor(), a);
    asset.set_cursor(b.clone_handle()).unwrap();
    assert_eq!(asset.cursor(), b);
    assert_eq!(*asset.value(), "in b");
    assert!(Assets::of_in::<String>(b.clone_handle()).get("x").unwrap().ptr_eq(&asset));
    assert!(Assets::of_in::<String>(a.clone_handle()).get("x").is_none());

    // Already loaded in `a` by another asset: nothing changed
    let other = Asset::<String>::load_in("x", a.clone_handle()).unwrap();
    assert!(!other.ptr_eq(&asset));
    assert!(asset.set_cursor(a.clone_handle()).is_err());
    assert_eq!(asset.cursor(), b);
}

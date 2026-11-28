//! The file system is stored inside the assets and files, like an allocator:
//! the same path in two file systems are two assets.
use hexga_asset::prelude::*;
use hexga_core::prelude::{Get, Handle, Length};
use hexga_io::{FileSystemReadRootUnsandboxed, FileSystemWriteRootUnsandboxed, FileType, prelude::*};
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
        let root = Io.canonicalize_root_unsandboxed(&self.0)?;
        disk.strip_prefix(&root)
            .map(Path::to_path_buf)
            .map_err(|_| IoError::new(IoErrorKind::InvalidInput, "outside of the folder"))
    }
}

impl FileSystemReadRootUnsandboxed for FolderFs {
    fn read_bytes_root_unsandboxed_at(&mut self, path: &Path) -> IoResult<Cow<'static, [u8]>> {
        Io.read_bytes_root_unsandboxed_at(&self.disk(path))
    }
    fn read_dir_root_unsandboxed_at(&mut self, path: &Path) -> IoResult<Vec<IoResult<PathBuf>>> {
        Ok(Io.read_dir_root_unsandboxed_at(&self.disk(path))?.into_iter().map(|p| self.local(p?)).collect())
    }
    fn read_link_root_unsandboxed_at(&mut self, path: &Path) -> IoResult<PathBuf> {
        Io.read_link_root_unsandboxed_at(&self.disk(path))
    }
    fn file_type_root_unsandboxed_at(&mut self, path: &Path) -> IoResult<FileType> {
        Io.file_type_root_unsandboxed_at(&self.disk(path))
    }
    fn modified_root_unsandboxed_at(&mut self, path: &Path) -> IoResult<SystemTime> {
        Io.modified_root_unsandboxed_at(&self.disk(path))
    }
    fn resolve_paths_root_unsandboxed(&mut self, path: &Path) -> IoResult<Vec<PathBuf>> {
        Io.resolve_paths_root_unsandboxed(&self.disk(path))?.into_iter().map(|p| self.local(p)).collect()
    }
    fn canonicalize_root_unsandboxed(&mut self, path: &Path) -> IoResult<PathBuf> {
        self.local(Io.canonicalize_root_unsandboxed(&self.disk(path))?)
    }
}

impl FileSystemWriteRootUnsandboxed for FolderFs {
    fn write_bytes_root_unsandboxed_at(&mut self, path: &Path, value: &[u8]) -> IoResult {
        Io.write_bytes_root_unsandboxed_at(&self.disk(path), value)
    }
    fn create_dir_root_unsandboxed(&mut self, path: &Path) -> IoResult {
        Io.create_dir_root_unsandboxed(&self.disk(path))
    }
    fn remove_root_unsandboxed_at(&mut self, path: &Path) -> IoResult {
        Io.remove_root_unsandboxed_at(&self.disk(path))
    }
    fn rename_root_unsandboxed_at(&mut self, from: &Path, to: &Path) -> IoResult {
        Io.rename_root_unsandboxed_at(&self.disk(from), &self.disk(to))
    }
    fn set_modified_root_unsandboxed_at(&mut self, path: &Path, time: SystemTime) -> IoResult {
        Io.set_modified_root_unsandboxed_at(&self.disk(path), time)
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
    let a = FolderFs(dir.join("a").into());
    let b = FolderFs(dir.join("b").into());

    // The same path in two file systems: two assets
    let in_a = Asset::<String, FolderFs>::load_in_fs("x", a.clone_handle()).unwrap();
    let mut in_b = Asset::<String, FolderFs>::load_in_fs("x", b.clone_handle()).unwrap();
    assert_eq!(*in_a.value(), "in a");
    assert_eq!(*in_b.value(), "in b");
    assert!(!in_a.ptr_eq(&in_b));
    assert_eq!(in_a.get_path(), Some(PathBuf::from("x")));

    // The same path in the same file system: the same asset
    assert!(Asset::<String, FolderFs>::load_in_fs("x.txt", a.clone_handle()).unwrap().ptr_eq(&in_a));

    // Saved in its own file system
    *in_b.value_mut() = "edited".to_owned();
    in_b.save().unwrap();
    assert_eq!(fs::read_to_string(dir.join("b").join("x.txt")).unwrap(), "edited");
    assert_eq!(fs::read_to_string(dir.join("a").join("x.txt")).unwrap(), "in a");

    // Found by path in the file system of the handle
    let assets_in_a = Assets::of_in_fs::<String, FolderFs>(a.clone_handle());
    assert!(assets_in_a.get("x").unwrap().ptr_eq(&in_a));
    assert_eq!(assets_in_a.len(), 2);

    // Same for the files
    let file = File::<String, FolderFs>::load_in_fs("x", b.clone_handle()).unwrap();
    assert_eq!(*file.value(), "edited");
    assert_eq!(file.fs(), b);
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
    let a = FolderFs(dir.join("a").into());
    let b = FolderFs(dir.join("b").into());
    let c = FolderFs(dir.join("c").into());

    // Comparisons use the file system
    let file_a = File::<String, FolderFs>::load_in_fs("x", a.clone_handle()).unwrap();
    let in_b = File::<String, FolderFs>::from_path_and_value_in_fs(Some("x".into()), "in a".to_owned(), b.clone_handle());
    assert_eq!(file_a.value(), in_b.value());
    assert_ne!(file_a, in_b);
    drop(in_b.into_value());

    // File: not found in `c`, nothing changed
    let mut file = file_a.clone();
    assert_eq!(file.set_fs(c.clone_handle()), Err(c.clone_handle()));
    assert_eq!(file.fs(), a);
    // Found in `b`: loaded from it, the unsaved changes saved in `a`
    *file.value_mut() = "edited in a".to_owned();
    file.set_fs(b.clone_handle()).unwrap();
    assert_eq!(file.fs(), b);
    assert_eq!(*file.value(), "in b");
    assert_eq!(fs::read_to_string(dir.join("a").join("x.txt")).unwrap(), "edited in a");
    drop(file_a);

    // Asset: same, and moved in the manager
    let mut asset = Asset::<String, FolderFs>::load_in_fs("x", a.clone_handle()).unwrap();
    assert!(asset.set_fs(c.clone_handle()).is_err());
    assert_eq!(asset.fs(), a);
    asset.set_fs(b.clone_handle()).unwrap();
    assert_eq!(asset.fs(), b);
    assert_eq!(*asset.value(), "in b");
    assert!(Assets::of_in_fs::<String, FolderFs>(b.clone_handle()).get("x").unwrap().ptr_eq(&asset));
    assert!(Assets::of_in_fs::<String, FolderFs>(a.clone_handle()).get("x").is_none());

    // Already loaded in `a` by another asset: nothing changed
    let other = Asset::<String, FolderFs>::load_in_fs("x", a.clone_handle()).unwrap();
    assert!(!other.ptr_eq(&asset));
    assert!(asset.set_fs(a.clone_handle()).is_err());
    assert_eq!(asset.fs(), b);
}

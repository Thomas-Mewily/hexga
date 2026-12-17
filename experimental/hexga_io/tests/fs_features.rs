//! The behaviors of the file system features (enabled by default):
//! - `fs_crossplatform` (`fs_crossplatform_name`, `fs_crossplatform_len`): the written paths are valid on every platform,
//! - `fs_atomic_create`: writing a file on the disk is atomic (through a `.tmp` directory),
//! - the `.tmp` / `.corrupted` directories, only removed if they are managed by hexga (marked by [`RESERVED_DIR_MARKER_NAME`]).
use hexga_io::{FsGlobal, FsMemory, prelude::*};
use std::{borrow::Cow, fs, io::Write};

/// A fresh, empty directory for one test, relative to the current directory (short: see `CROSSPLATFORM_PATH_MAX_LEN`).
fn test_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from("_tmp").join("hexga_io_fs_tests").join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// The disk (in a fresh directory) and the memory, with the directory to use in it.
fn each_fs(name: &str) -> [(FileSystem, PathBuf); 2] {
    [(FileSystem::new(FsGlobal), test_dir(name)), (FileSystem::new(FsMemory::default()), PathBuf::from("dir"))]
}

fn is_marked(fs: &FileSystem, dir: &Path) -> bool {
    fs.exist_at(dir.join(RESERVED_DIR_MARKER_NAME))
}

/// A `.tmp` or `.corrupted` directory with a file, marked or not.
fn reserved_dir(fs: &FileSystem, dir: &Path, marked: bool) {
    fs.write_bytes_at(dir.join("file"), b"data".as_slice()).unwrap();
    if marked {
        fs.write_bytes_at(dir.join(RESERVED_DIR_MARKER_NAME), b"".as_slice()).unwrap();
    }
}

// ---------- fs_crossplatform ----------

#[test]
fn the_constants() {
    assert_eq!(TMP_DIR_NAME, ".tmp");
    assert_eq!(CORRUPTED_DIR_NAME, ".corrupted");
    assert_eq!(RESERVED_DIR_MARKER_NAME, ".hexga");
    for name in [TMP_DIR_NAME, CORRUPTED_DIR_NAME, RESERVED_DIR_MARKER_NAME] {
        assert!(name.is_crossplatform_name(), "{name}");
    }
    for reserved in hexga_io::CROSSPLATFORM_RESERVED_NAMES {
        assert!(!reserved.is_crossplatform_name(), "{reserved}");
        assert!(!format!("{}.txt", reserved.to_lowercase()).is_crossplatform_name(), "{reserved}");
    }
    for invalid in hexga_io::CROSSPLATFORM_INVALID_CHARS {
        assert!(!format!("a{invalid}b").is_crossplatform_name(), "{invalid}");
    }
}

#[track_caller]
fn refused(result: IoResult) {
    assert_eq!(result.unwrap_err().kind(), IoErrorKind::InvalidFilename);
}

#[cfg(feature = "fs_crossplatform_name")]
#[test]
fn every_write_refuses_a_name_invalid_on_a_platform() {
    for (fs, dir) in each_fs("refuse_invalid_names") {
        let src = dir.join("src.txt");
        fs.write_bytes_at(&src, b"src".as_slice()).unwrap();
        let invalid = |name: &str| dir.join(name);

        for name in ["aux.txt", "Con", "com1.tar.gz", "ab:c.txt", "a?.txt", "a*.txt", "a|b", "a<b>", "a\"b", "end.", "end ", "a\0b", "a\tb"] {
            refused(fs.write_bytes_at(invalid(name), b"x".as_slice()));
            refused(fs.write_bytes(invalid(name), b"x".as_slice()).map(drop));
            refused(fs.create_file_at(invalid(name)).map(drop));
            refused(fs.append_file_at(invalid(name)).map(drop));
            refused(fs.create_dir(invalid(name)));
            refused(fs.move_to_at(&src, invalid(name)));
            refused(fs.copy_at(&src, invalid(name)));
            // In the path, not only the file name
            refused(fs.write_bytes_at(invalid(name).join("ok.txt"), b"x".as_slice()));
            assert!(!fs.exist_at(invalid(name)), "{name:?}");
        }
        refused(fs.rename_at(&src, "nul.txt").map(drop));
        refused(fs.rename(&src, "prn").map(drop));
        // Nothing moved
        assert_eq!(&*fs.read_bytes_at(&src).unwrap(), b"src");
    }
}

#[cfg(feature = "fs_crossplatform_name")]
#[test]
fn only_the_writes_are_checked() {
    let fs = FsMemory::default();
    // Written without the check (a `dyn_` function): the file exists, and can be read
    fs.dyn_write_bytes_at(Path::new("aux.txt"), Cow::Borrowed(b"x")).unwrap();
    assert!(fs.exist_at("aux.txt"));
    assert_eq!(&*fs.read_bytes_at("aux.txt").unwrap(), b"x");
    // But not written again
    assert_eq!(fs.write_bytes_at("aux.txt", b"y".as_slice()).unwrap_err().kind(), IoErrorKind::InvalidFilename);
    // It can still be moved to a valid name, and removed
    fs.move_to_at("aux.txt", "valid.txt").unwrap();
    fs.remove_at("valid.txt").unwrap();
}

#[test]
fn valid_names_are_written() {
    for (fs, dir) in each_fs("valid_names") {
        for name in ["console.txt", "com10", "a b.txt", "été.ron", ".hidden", "with.many.dots.txt", TMP_DIR_NAME] {
            fs.write_bytes_at(dir.join(name).join("f.txt"), b"x".as_slice()).unwrap();
            assert!(fs.exist_at(dir.join(name).join("f.txt")), "{name}");
        }
    }
}

#[cfg(feature = "fs_crossplatform_len")]
#[test]
fn a_path_too_long_is_refused() {
    let fs = FsMemory::default();
    let max = hexga_io::CROSSPLATFORM_PATH_MAX_LEN;
    // 2 bytes for `a/`
    let longest = format!("a/{}", "b".repeat(max - 2));
    fs.write_bytes_at(&longest, b"x".as_slice()).unwrap();
    let too_long = format!("a/{}", "b".repeat(max - 1));
    assert_eq!(fs.write_bytes_at(&too_long, b"x".as_slice()).unwrap_err().kind(), IoErrorKind::InvalidFilename);
    assert_eq!(fs.create_dir(&too_long).unwrap_err().kind(), IoErrorKind::InvalidFilename);
    assert!(!fs.exist_at(&too_long));
    // In bytes, not in chars
    let multi_bytes = format!("a/{}", "é".repeat(max / 2));
    assert!(multi_bytes.chars().count() < max && multi_bytes.len() > max);
    assert!(fs.write_bytes_at(&multi_bytes, b"x".as_slice()).is_err());
}

#[test]
fn the_crossplatform_path_trait() {
    assert!("save/slot 1.ron".is_crossplatform());
    assert!(!"save/aux/slot.ron".is_crossplatform());
    assert!(!"save/slot.ron".is_crossplatform_name(), "a path is not a name");
    assert!("save/aux/slot.ron".has_crossplatform_len());
    assert!(!"save/aux/slot.ron".has_crossplatform_names());
    assert!(Path::new("slot.ron").is_crossplatform_name());
    assert!(PathBuf::from("slot.ron").check_crossplatform().is_ok());
    #[cfg(feature = "fs_crossplatform_name")]
    assert!("con".check_crossplatform().is_err());
}

// ---------- fs_atomic_create ----------

#[test]
fn a_write_replaces_the_file_and_leaves_no_tmp_dir() {
    for (fs, dir) in each_fs("atomic_write") {
        let file = dir.join("save.txt");
        fs.write_bytes_at(&file, b"old".as_slice()).unwrap();
        fs.write_bytes_at(&file, b"new".as_slice()).unwrap();
        assert_eq!(&*fs.read_bytes_at(&file).unwrap(), b"new");
        let mut created = fs.create_file_at(&file).unwrap();
        created.write_all(b"created").unwrap();
        drop(created);
        assert_eq!(&*fs.read_bytes_at(&file).unwrap(), b"created");
        assert!(!fs.exist_at(dir.join(TMP_DIR_NAME)));
    }
}

#[cfg(feature = "fs_atomic_create")]
#[test]
fn a_file_is_not_replaced_until_it_is_written() {
    let dir = test_dir("atomic_not_replaced_until_written");
    let file = dir.join("save.txt");
    FsGlobal.write_bytes_at(&file, b"old".as_slice()).unwrap();

    let mut created = FsGlobal.create_file_at(&file).unwrap();
    created.write_all(b"new").unwrap();
    assert_eq!(fs::read(&file).unwrap(), b"old");
    // Written in a marked `.tmp` directory
    let tmp = dir.join(TMP_DIR_NAME);
    assert!(tmp.join(RESERVED_DIR_MARKER_NAME).exists());
    assert_eq!(fs::read_dir(&tmp).unwrap().count(), 2, "the marker and the temporary file");

    drop(created);
    assert_eq!(fs::read(&file).unwrap(), b"new");
    assert!(!tmp.exists());
}

#[cfg(feature = "fs_atomic_create")]
#[test]
fn a_tmp_dir_that_is_not_hexga_s_is_kept() {
    let dir = test_dir("atomic_tmp_dir_not_hexga_s");
    let tmp = dir.join(TMP_DIR_NAME);
    fs::create_dir_all(&tmp).unwrap();
    fs::write(tmp.join("mine.txt"), "mine").unwrap();

    FsGlobal.write_bytes_at(dir.join("save.txt"), b"save".as_slice()).unwrap();
    // Not marked, not removed, only its file
    assert_eq!(fs::read_to_string(tmp.join("mine.txt")).unwrap(), "mine");
    assert!(!tmp.join(RESERVED_DIR_MARKER_NAME).exists());
    assert_eq!(fs::read_dir(&tmp).unwrap().count(), 1);

    // Even if it is empty
    fs::remove_file(tmp.join("mine.txt")).unwrap();
    FsGlobal.write_bytes_at(dir.join("save.txt"), b"save".as_slice()).unwrap();
    assert!(tmp.exists());
    assert_eq!(fs::read_to_string(dir.join("save.txt")).unwrap(), "save");
}

#[cfg(feature = "fs_atomic_create")]
#[test]
fn a_tmp_dir_used_by_another_write_is_kept() {
    let dir = test_dir("atomic_tmp_dir_used");
    let tmp = dir.join(TMP_DIR_NAME);
    let other = FsGlobal.create_file_at(dir.join("other.txt")).unwrap();

    FsGlobal.write_bytes_at(dir.join("save.txt"), b"save".as_slice()).unwrap();
    assert!(tmp.join(RESERVED_DIR_MARKER_NAME).exists(), "still used: kept, and still marked");

    drop(other);
    assert!(dir.join("other.txt").exists());
    assert!(!tmp.exists(), "the last write removes it");
}

#[cfg(feature = "fs_atomic_create")]
#[test]
fn many_threads_write_in_the_same_dir() {
    let dir = test_dir("atomic_many_threads");
    std::thread::scope(|scope| {
        for thread in 0..8 {
            let dir = &dir;
            scope.spawn(move || {
                for i in 0..20 {
                    FsGlobal.write_bytes_at(dir.join(format!("{thread}.txt")), format!("{i}").into_bytes()).unwrap();
                }
            });
        }
    });
    for thread in 0..8 {
        assert_eq!(fs::read_to_string(dir.join(format!("{thread}.txt"))).unwrap(), "19");
    }
    assert!(!dir.join(TMP_DIR_NAME).exists());
}

// ---------- .corrupted ----------

#[test]
fn a_corrupted_file_is_moved_to_a_marked_dir_each_time() {
    for (fs, dir) in each_fs("corrupted_moved") {
        let file = dir.join("slot.ron");
        let corrupted_dir = dir.join(CORRUPTED_DIR_NAME);
        let mut kept = Vec::new();
        for content in ["first", "second", "third"] {
            fs.write_bytes_at(&file, content.as_bytes().to_vec()).unwrap();
            // Resolved: the extension is added
            kept.push((fs.move_to_corrupted(dir.join("slot")).unwrap(), content));
            assert!(!fs.exist_at(&file));
        }
        assert!(is_marked(&fs, &corrupted_dir));
        for (path, content) in &kept {
            // dir/.corrupted/slot.ron/<now>/slot.ron
            let relative = path.strip_prefix(&corrupted_dir).unwrap();
            assert_eq!(relative.components().count(), 3, "{}", path.display());
            assert!(relative.starts_with("slot.ron"));
            assert_eq!(path.file_name().unwrap(), "slot.ron");
            assert_eq!(&*fs.read_bytes_at(path).unwrap(), content.as_bytes());
        }
        kept.dedup_by(|a, b| a.0 == b.0);
        assert_eq!(kept.len(), 3, "each one in its own directory");
    }
}

#[test]
fn a_corrupted_dir_that_is_not_hexga_s_is_used_but_not_marked() {
    for (fs, dir) in each_fs("corrupted_not_hexga_s") {
        let corrupted_dir = dir.join(CORRUPTED_DIR_NAME);
        reserved_dir(&fs, &corrupted_dir, false);
        fs.write_bytes_at(dir.join("slot.ron"), b"bad".as_slice()).unwrap();
        let kept = fs.move_to_corrupted_at(dir.join("slot.ron")).unwrap();
        assert!(kept.starts_with(&corrupted_dir));
        assert!(!is_marked(&fs, &corrupted_dir));
        // So it is never removed
        assert!(fs.delete_corrupted_file(&dir).unwrap().is_empty());
        assert!(fs.exist_at(&kept));
        assert!(fs.exist_at(corrupted_dir.join("file")));
    }
}

#[test]
fn moving_a_missing_file_to_corrupted_fails() {
    for (fs, dir) in each_fs("corrupted_missing") {
        assert!(fs.move_to_corrupted_at(dir.join("missing.ron")).is_err());
        assert!(!fs.exist_at(dir.join(CORRUPTED_DIR_NAME).join("missing.ron")));
    }
}

// ---------- .tmp ----------

#[test]
fn a_tmp_file_is_in_a_marked_tmp_dir() {
    for (fs, dir) in each_fs("tmp_file") {
        let (path, mut file) = fs.create_tmp_file(&dir, "bin").unwrap();
        file.write_all(b"data").unwrap();
        drop(file);
        let tmp_dir = dir.join(TMP_DIR_NAME);
        assert_eq!(path.parent().unwrap(), tmp_dir);
        assert_eq!(path.extension().unwrap(), "bin");
        assert_eq!(&*fs.read_bytes_at(&path).unwrap(), b"data");
        assert!(is_marked(&fs, &tmp_dir));

        // Another one: a different name
        let (other, _) = fs.create_tmp_file(&dir, "").unwrap();
        assert_ne!(other, path);
        assert!(other.extension().is_none());

        assert_eq!(fs.delete_tmp_file(&dir).unwrap(), [tmp_dir.clone()]);
        assert!(!fs.exist_at(&tmp_dir));
    }
}

#[test]
fn a_tmp_file_in_a_tmp_dir_that_is_not_hexga_s() {
    for (fs, dir) in each_fs("tmp_file_not_hexga_s") {
        let tmp_dir = dir.join(TMP_DIR_NAME);
        reserved_dir(&fs, &tmp_dir, false);
        let (path, file) = fs.create_tmp_file(&dir, "bin").unwrap();
        drop(file);
        assert!(path.starts_with(&tmp_dir));
        assert!(!is_marked(&fs, &tmp_dir));
        assert!(fs.delete_tmp_file(&dir).unwrap().is_empty());
        assert!(fs.exist_at(&path));
    }
}

#[test]
fn a_tmp_file_is_in_the_temp_dir_of_the_platform_if_it_is_inside() {
    let temp = std::env::temp_dir();
    let Some(parent) = temp.parent() else { return };
    let (path, file) = FsGlobal.create_tmp_file(parent, "txt").unwrap();
    drop(file);
    assert_eq!(fs::canonicalize(path.parent().unwrap()).unwrap(), fs::canonicalize(&temp).unwrap());
    assert!(!temp.join(RESERVED_DIR_MARKER_NAME).exists(), "not hexga's: not marked");
    fs::remove_file(path).unwrap();
}

#[test]
fn a_tmp_file_stays_in_its_sandbox() {
    let dir = std::path::absolute(test_dir("tmp_file_sandbox")).unwrap();
    let sandboxed = FsSandboxed::new(FsGlobal, IoSandboxPathBuf::new(dir.clone()));
    let (path, file) = sandboxed.create_tmp_file("/", "txt").unwrap();
    drop(file);
    assert!(path.starts_with(Path::new("/").join(TMP_DIR_NAME)), "{}", path.display());
    assert!(dir.join(TMP_DIR_NAME).join(RESERVED_DIR_MARKER_NAME).exists());
}

#[test]
fn free_random_paths() {
    let fs = FsMemory::default();
    let mut paths = Vec::new();
    for _ in 0..100 {
        let path = fs.free_path_random_at("cache", "bin").unwrap();
        assert_eq!(path.parent().unwrap(), Path::new("cache"));
        assert_eq!(path.extension().unwrap(), "bin");
        assert_eq!(path.file_stem().unwrap().len(), 16);
        fs.write_bytes_at(&path, b"".as_slice()).unwrap();
        paths.push(path);
    }
    paths.sort();
    paths.dedup();
    assert_eq!(paths.len(), 100);
}

// ---------- delete ----------

#[test]
fn only_the_marked_reserved_dirs_are_deleted() {
    for (fs, dir) in each_fs("delete_only_marked") {
        reserved_dir(&fs, &dir.join(TMP_DIR_NAME), true);
        reserved_dir(&fs, &dir.join("a").join(TMP_DIR_NAME), true);
        reserved_dir(&fs, &dir.join("a").join("b").join(TMP_DIR_NAME), false);
        // Inside an unmarked one: found
        reserved_dir(&fs, &dir.join("a").join("b").join(TMP_DIR_NAME).join("c").join(TMP_DIR_NAME), true);
        reserved_dir(&fs, &dir.join(CORRUPTED_DIR_NAME), true);
        reserved_dir(&fs, &dir.join("a").join(CORRUPTED_DIR_NAME), false);
        // Named like the marker, but a directory: not a marker
        let not_a_marker = dir.join("d").join(TMP_DIR_NAME).join(RESERVED_DIR_MARKER_NAME);
        fs.create_dir(&not_a_marker).unwrap();
        fs.write_bytes_at(dir.join("a").join("keep.txt"), b"keep".as_slice()).unwrap();

        let mut removed = fs.delete_tmp_file(&dir).unwrap();
        removed.sort();
        let mut expected = vec![
            dir.join(TMP_DIR_NAME),
            dir.join("a").join(TMP_DIR_NAME),
            dir.join("a").join("b").join(TMP_DIR_NAME).join("c").join(TMP_DIR_NAME),
        ];
        expected.sort();
        assert_eq!(removed, expected);
        assert!(fs.exist_at(&not_a_marker));
        for path in &expected {
            assert!(!fs.exist_at(path), "{}", path.display());
        }
        assert!(fs.exist_at(dir.join("a").join("b").join(TMP_DIR_NAME).join("file")));
        assert!(fs.exist_at(dir.join(CORRUPTED_DIR_NAME).join("file")), "not a `.tmp`");

        assert_eq!(fs.delete_corrupted_file(&dir).unwrap(), [dir.join(CORRUPTED_DIR_NAME)]);
        assert!(fs.exist_at(dir.join("a").join(CORRUPTED_DIR_NAME).join("file")));
        assert!(fs.exist_at(dir.join("a").join("keep.txt")));
    }
}

#[test]
fn deleting_in_a_missing_dir_fails() {
    for (fs, dir) in each_fs("delete_missing") {
        assert!(fs.delete_tmp_file(dir.join("missing")).is_err());
        assert!(fs.delete_corrupted_file(dir.join("missing")).is_err());
    }
}

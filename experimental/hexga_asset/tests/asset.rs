use hexga_asset::{AssetWeak, prelude::*};
use hexga_core::prelude::SharedUpgrade;
use hexga_io::prelude::*;
use hexga_utils::dirty::prelude::*;
use std::fs;

type Text = Asset<String>;

/// A fresh, empty directory for one test.
fn test_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from("_tmp").join("hexga_asset_tests").join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn reload_is_not_dirty() {
    let dir = test_dir("reload_is_not_dirty");
    let file = dir.join("a.txt");
    fs::write(&file, "v1").unwrap();

    let mut a = Text::load(&file).unwrap();
    assert_eq!(*a.value(), "v1");

    fs::write(&file, "v2").unwrap();
    a.try_hot_reload().unwrap();
    assert_eq!(*a.value(), "v2");
    assert!(!a.is_dirty());

    // If the reloaded asset was dirty, dropping it would write "v2" back.
    fs::write(&file, "v3").unwrap();
    drop(a);
    assert_eq!(fs::read_to_string(&file).unwrap(), "v3");
}

#[test]
fn same_file_is_same_asset() {
    let dir = test_dir("same_file_is_same_asset");
    fs::create_dir_all(dir.join("sub")).unwrap();
    let file = dir.join("a.txt");
    fs::write(&file, "hello").unwrap();

    // Relative to the current dir
    let mut a = Text::load(&file).unwrap();
    let others = vec![
        // `.` and `..`
        Text::load(dir.join("sub").join("..").join(".").join("a.txt")).unwrap(),
        // Missing extension
        Text::load(dir.join("a")).unwrap(),
        // The already resolved path (canonicalize must be idempotent)
        Text::load(a.get_path().unwrap()).unwrap(),
        // Absolute
        Text::load(std::env::current_dir().unwrap().join(&file)).unwrap(),
    ];

    a.value_mut().push_str(" world");
    for other in &others {
        assert_eq!(*other.value(), "hello world");
        assert_eq!(other.get_path(), a.get_path());
    }
}

#[test]
fn path_already_used_by_another_asset() {
    let dir = test_dir("path_already_used_by_another_asset");
    let a_path = dir.join("a.txt");
    let b_path = dir.join("b.txt");

    let a = Text::load_or_create(&a_path, || "a".to_owned());
    let mut b = Text::load_or_create(&b_path, || "b".to_owned());

    assert!(b.set_path(Some(&a_path)).is_err());
    assert!(b.rename_path(&a_path).is_err());

    // Nothing changed: the file of `a` wasn't overwritten, and both assets are still registered at their path.
    assert_eq!(fs::read_to_string(&a_path).unwrap(), "a");
    assert_eq!(*Text::load(&a_path).unwrap().value(), "a");
    assert_eq!(*Text::load(&b_path).unwrap().value(), "b");
    assert_eq!(b.get_path().unwrap().file_name().unwrap(), "b");

    // `a` is unloaded, but its file still exist.
    drop(a);
    assert!(b.rename_path(&a_path).is_err());

    fs::remove_file(&a_path).unwrap();
    b.rename_path(&a_path).unwrap();
    assert_eq!(b.get_path().unwrap().file_name().unwrap(), "a");
    assert_eq!(*Text::load(&a_path).unwrap().value(), "b");
}

#[test]
fn path_already_used_by_a_file() {
    let dir = test_dir("path_already_used_by_a_file");
    let file = dir.join("file.txt");
    fs::write(&file, "file").unwrap();

    let mut value = Text::from_value("value".to_owned());
    assert!(value.set_path(Some(&file)).is_err());
    // Extension included once resolved
    assert!(value.set_path(Some(dir.join("file"))).is_err());
    assert!(value.rename_path(dir.join("file")).is_err());
    assert_eq!(value.get_path(), None);
    assert_eq!(fs::read_to_string(&file).unwrap(), "file");

    // Same path as before
    let mut asset = Text::load(&file).unwrap();
    let path = asset.get_path();
    assert!(asset.set_path(path.as_ref()).is_ok());
    assert!(asset.rename_path(dir.join("file")).is_ok());
    assert_eq!(asset.get_path(), path);
}

#[test]
fn lifetime_per_asset() {
    let dir = test_dir("lifetime_per_asset");
    let file = dir.join("a.txt");
    fs::write(&file, "a").unwrap();
    let is_loaded = || AssetWeak::<String>::from_path(&file).upgrade().is_some();

    // The default lifetime is given when loaded
    let mut a = Text::load(&file).unwrap();
    assert_eq!(a.lifetime(), Assets::of::<String>().default_lifetime());

    a.set_lifetime(AssetLifetime::Persistent);
    assert_eq!(a.lifetime(), AssetLifetime::Persistent);
    drop(a);
    assert!(is_loaded());

    let mut a = Text::load(&file).unwrap();
    a.set_lifetime(AssetLifetime::ReferenceCounted);
    drop(a);
    assert!(!is_loaded());

    // An asset without path is not stored by the manager
    let mut value = Text::from_value("value".to_owned());
    value.set_lifetime(AssetLifetime::Persistent);
    assert_eq!(value.lifetime(), AssetLifetime::ReferenceCounted);
}

#[test]
fn eq_is_the_identity_and_the_order_and_hash_use_the_value() {
    use std::cmp::Ordering;
    use std::collections::{BTreeSet, HashSet};

    let a = Text::from_value("a".to_string());
    let a_clone = a.clone();
    let a_other = Text::from_value("a".to_string());
    let b = Text::from_value("b".to_string());

    // The same asset, not the same value.
    assert_eq!(a, a_clone);
    assert_ne!(a, a_other);
    assert_ne!(a, b);

    // The value, so that two assets with equal values are `Equal` but not `==`.
    assert_eq!(a.cmp(&a_other), Ordering::Equal);
    assert_eq!(a.partial_cmp(&b), Some(Ordering::Less));
    assert_eq!(b.cmp(&a), Ordering::Greater);

    // The same asset is compared without reading it twice.
    assert_eq!(a.cmp(&a_clone), Ordering::Equal);

    let hash = |asset: &Text| {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        asset.hash(&mut hasher);
        hasher.finish()
    };
    assert_eq!(hash(&a), hash(&a_other));
    assert_ne!(hash(&a), hash(&b));

    // Sorted by value.
    let sorted: Vec<_> = BTreeSet::from([b.clone(), a.clone()]).into_iter().map(|asset| asset.value().clone()).collect();
    assert_eq!(sorted, ["a", "b"]);

    // Kept apart by identity.
    assert_eq!(HashSet::from([a.clone(), a_clone, a_other, b]).len(), 3);
}

#[cfg(feature = "fs_backup_corrupted")]
#[test]
fn a_corrupted_file_is_backed_up_and_not_overwritten() {
    let dir = test_dir("a_corrupted_file_is_backed_up_and_not_overwritten");
    let file = dir.join("a.txt");
    let corrupted = dir.join(CORRUPTED_DIR_NAME).join("a.txt");

    for _ in 0..2 {
        // Not UTF-8: can't be decoded
        fs::write(&file, [0xFF, 0xFE]).unwrap();
        assert!(Text::try_load_or_create(&file, || "new".to_owned()).unwrap_err().is_encode());
        assert_eq!(fs::read(&file).unwrap(), [0xFF, 0xFE], "try_: not moved, not overwritten");
        let created = Text::load_or_create(&file, || "new".to_owned());
        assert_eq!(*created.value(), "new");
        assert_eq!(fs::read_to_string(&file).unwrap(), "new", "created, then saved");
    }

    // Each one kept in its own directory: `.corrupted/a.txt/<now>/a.txt`
    let kept: Vec<PathBuf> = fs::read_dir(&corrupted).unwrap().map(|entry| entry.unwrap().path().join("a.txt")).collect();
    assert_eq!(kept.len(), 2);
    assert!(dir.join(CORRUPTED_DIR_NAME).join(RESERVED_DIR_MARKER_NAME).is_file(), "managed by hexga");
    for kept in kept {
        assert_eq!(fs::read(&kept).unwrap(), [0xFF, 0xFE]);
    }

    assert_eq!(Fs.delete_corrupted_file(&dir).unwrap(), [dir.join(CORRUPTED_DIR_NAME)]);
    assert!(!corrupted.exists());
    assert_eq!(fs::read_to_string(&file).unwrap(), "new");
}

#[cfg(feature = "fs_backup_corrupted")]
#[test]
fn a_missing_or_valid_file_is_not_backed_up() {
    let dir = test_dir("a_missing_or_valid_file_is_not_backed_up");
    let file = dir.join("a.txt");
    // Missing: created
    drop(Text::load_or_create(&file, || "new".to_owned()));
    // Valid: loaded
    assert_eq!(*Text::load_or_create(&file, || "other".to_owned()).value(), "new");
    assert!(!dir.join(CORRUPTED_DIR_NAME).exists());
}

#[cfg(feature = "fs_backup_corrupted")]
#[test]
fn a_corrupted_dir_that_is_not_hexga_s_is_used_and_kept() {
    let dir = test_dir("a_corrupted_dir_that_is_not_hexga_s_is_used_and_kept");
    let corrupted = dir.join(CORRUPTED_DIR_NAME);
    fs::create_dir_all(&corrupted).unwrap();
    fs::write(corrupted.join("mine.txt"), "mine").unwrap();

    let file = dir.join("a.txt");
    fs::write(&file, [0xFF]).unwrap();
    drop(Text::load_or_create(&file, || "new".to_owned()));
    assert_eq!(fs::read_to_string(&file).unwrap(), "new");
    assert!(corrupted.join("a.txt").is_dir(), "backed up in it");
    assert!(!corrupted.join(RESERVED_DIR_MARKER_NAME).exists(), "not marked: not hexga's");

    assert!(Fs.delete_corrupted_file(&dir).unwrap().is_empty());
    assert_eq!(fs::read_to_string(corrupted.join("mine.txt")).unwrap(), "mine");
}

#[cfg(feature = "fs_atomic_create")]
#[test]
fn saving_an_asset_leaves_no_tmp_dir() {
    let dir = test_dir("saving_an_asset_leaves_no_tmp_dir");
    let file = dir.join("a.txt");
    let mut a = Text::load_or_create(&file, || "a".to_owned());
    a.value_mut().push_str("b");
    a.save().unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "ab");
    assert!(!dir.join(TMP_DIR_NAME).exists());
}

#[cfg(feature = "fs_crossplatform_name")]
#[test]
fn an_asset_is_not_saved_at_a_name_invalid_on_a_platform() {
    let dir = test_dir("an_asset_is_not_saved_at_a_name_invalid_on_a_platform");
    let mut a = Text::from_path_and_value(Some(dir.join("aux.txt")), "a".to_owned());
    assert!(a.save_forced().is_err());
    assert!(!dir.join("aux.txt").exists());
}

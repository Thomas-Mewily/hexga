use hexga_asset::{AssetWeakIn, prelude::*};
use hexga_core::prelude::SharedUpgrade;
use hexga_io::prelude::*;
use hexga_utils::dirty::prelude::*;
use std::fs;

type Text = AssetGlobal<String>;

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
    let is_loaded = || AssetWeakIn::<String, IoGlobal>::from_path(&file).upgrade().is_some();

    // The default lifetime is given when loaded
    let a = Text::load(&file).unwrap();
    assert_eq!(a.lifetime(), Assets::of::<String>().default_lifetime());

    a.set_lifetime(AssetLifetime::Persistant);
    assert_eq!(a.lifetime(), AssetLifetime::Persistant);
    drop(a);
    assert!(is_loaded());

    let a = Text::load(&file).unwrap();
    a.set_lifetime(AssetLifetime::ReferenceCounted);
    drop(a);
    assert!(!is_loaded());

    // An asset without path is not stored by the manager
    let value = Text::from_value("value".to_owned());
    value.set_lifetime(AssetLifetime::Persistant);
    assert_eq!(value.lifetime(), AssetLifetime::ReferenceCounted);
}

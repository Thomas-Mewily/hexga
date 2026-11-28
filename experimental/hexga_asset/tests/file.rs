use hexga_asset::prelude::*;
use hexga_encoding::prelude::*;
use hexga_io::prelude::*;
use hexga_time::prelude::*;
use hexga_utils::dirty::prelude::*;
use std::fs;

type Text = FileGlobal<String>;

/// A fresh, empty directory for one test.
fn test_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from("_tmp").join("hexga_file_tests").join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn path_is_canonical() {
    let dir = test_dir("path_is_canonical");
    fs::create_dir_all(dir.join("sub")).unwrap();
    fs::write(dir.join("a.txt"), "a").unwrap();

    let a = Text::load(dir.join("a.txt")).unwrap();
    let b = Text::load(dir.join("sub").join("..").join("a")).unwrap();
    assert_eq!(a.get_path(), b.get_path());
    assert_eq!(a.get_path().unwrap().file_name().unwrap(), "a");
}

#[test]
fn set_path_same_path_is_not_dirty() {
    let dir = test_dir("set_path_same_path_is_not_dirty");
    fs::write(dir.join("a.txt"), "a").unwrap();

    let mut a = Text::load(dir.join("a.txt")).unwrap();
    a.set_path(Some(dir.join("a"))).unwrap();
    assert!(!a.is_dirty());

    a.rename_path(dir.join("b")).unwrap();
    assert!(a.is_dirty());
    assert_eq!(a.get_path().unwrap().file_name().unwrap(), "b");
    assert!(dir.join("b.txt").exists());
    assert!(!dir.join("a.txt").exists());
}

#[test]
fn hot_reload() {
    let dir = test_dir("hot_reload");
    let file = dir.join("a.txt");
    fs::write(&file, "v1").unwrap();

    let mut a = Text::load(&file).unwrap();
    fs::write(&file, "v2").unwrap();
    a.try_hot_reload().unwrap();
    assert_eq!(*a.value(), "v2");
    assert!(!a.is_dirty());

    // A failed reload change nothing
    let path = a.get_path();
    fs::remove_file(&file).unwrap();
    assert!(a.try_hot_reload().is_err());
    assert_eq!(*a.value(), "v2");
    assert_eq!(a.get_path(), path);
}

#[test]
fn save_if_unchanged_for() {
    let dir = test_dir("save_if_unchanged_for");
    let file = dir.join("a.txt");
    fs::write(&file, "v1").unwrap();

    let mut a = Text::load(&file).unwrap();
    let before = a.last_time_change();
    a.push_str("!");
    assert!(a.last_time_change() >= before);

    a.save_if_unchanged_for(1.hours()).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "v1", "mutated recently");

    a.save_if_unchanged_for(0.secs()).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "v1!");
    assert!(!a.is_dirty());
}

#[test]
fn serialize_path_or_value() {
    let dir = test_dir("serialize_path_or_value");
    let file = dir.join("a.txt");
    fs::write(&file, "the content").unwrap();

    // With a path: only the path is serialized, and the file is loaded back
    let a = Text::load(&file).unwrap();
    let ron = a.to_ron().unwrap();
    assert!(!ron.contains("the content"));

    let b = Text::from_ron(&ron).unwrap();
    assert_eq!(b.get_path(), a.get_path());
    assert_eq!(*b.value(), "the content");

    // Without a path: the value is serialized
    let value = Text::from_value("no path".to_owned());
    let ron = value.to_ron().unwrap();
    assert!(ron.contains("no path"));

    let value = Text::from_ron(&ron).unwrap();
    assert_eq!(value.get_path(), None);
    assert_eq!(*value.value(), "no path");
}

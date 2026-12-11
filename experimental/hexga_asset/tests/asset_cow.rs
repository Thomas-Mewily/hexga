/* AssetCow tests are disabled because AssetCow is currently unused.

//! `AssetCow`: a file shared like an `Arc`, copied when edited.
//!
//! In its own test binary: it checks that nothing of it is stored in the (global) manager of the assets.
use hexga_asset::prelude::*;
use hexga_core::prelude::{Length, SharedCount, WrapperTryIntoInner, WrapperTryIntoInnerOrClone};
use hexga_encoding::prelude::*;
use hexga_io::prelude::*;
use hexga_time::prelude::*;
use hexga_utils::dirty::prelude::*;
use std::fs;

type Text = AssetCow<String>;

/// A fresh, empty directory for one test.
fn test_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from("_tmp").join("hexga_asset_cow_tests").join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_clone_shares_the_value_until_it_is_edited() {
    let dir = test_dir("a_clone_shares_the_value_until_it_is_edited");
    let file = dir.join("a.txt");
    fs::write(&file, "hello").unwrap();

    let a = Text::load(&file).unwrap();
    let mut b = a.clone();
    // The same value: nothing was copied.
    assert!(a.ptr_eq(&b));
    assert!(std::ptr::eq(&*a, &*b));
    assert_eq!((a.strong_count(), b.strong_count()), (2, 2));
    assert!(a.is_not_dirty());

    // Copied when edited: the other clone doesn't change.
    b.push_str(" world");
    assert!(!a.ptr_eq(&b));
    assert_eq!((a.strong_count(), b.strong_count()), (1, 1));
    assert_eq!(*a, "hello");
    assert_eq!(*b, "hello world");
    assert!(a.is_not_dirty() && b.is_dirty());
    assert_eq!(fs::read_to_string(&file).unwrap(), "hello", "not saved yet");
}

#[test]
fn editing_a_value_that_is_not_shared_does_not_copy_it() {
    let mut a = Text::from_value("a".to_owned());
    let before: *const String = &*a;
    a.push_str("b");
    assert!(std::ptr::eq(before, &*a));
    assert_eq!(*a, "ab");
    assert!(a.is_dirty());

    // Cloned then dropped: not shared anymore.
    drop(a.clone());
    a.push_str("c");
    assert!(std::ptr::eq(before, &*a));
}

#[test]
fn an_edited_clone_saves_alone() {
    let dir = test_dir("an_edited_clone_saves_alone");
    let file = dir.join("a.txt");
    fs::write(&file, "v1").unwrap();

    let a = Text::load(&file).unwrap();
    let mut b = a.clone();
    b.push_str("!");
    drop(b);
    assert_eq!(fs::read_to_string(&file).unwrap(), "v1!");

    // The other one was not edited: dropping it doesn't write its value back.
    fs::write(&file, "other").unwrap();
    assert_eq!(*a, "v1");
    drop(a);
    assert_eq!(fs::read_to_string(&file).unwrap(), "other");
}

#[test]
fn the_last_clone_saves_what_is_shared() {
    let dir = test_dir("the_last_clone_saves_what_is_shared");
    let file = dir.join("a.txt");
    fs::write(&file, "v1").unwrap();

    let mut a = Text::load(&file).unwrap();
    a.push_str("!");
    let b = a.clone();
    assert!(b.is_dirty());
    drop(a);
    assert_eq!(fs::read_to_string(&file).unwrap(), "v1", "the value is still used");
    drop(b);
    assert_eq!(fs::read_to_string(&file).unwrap(), "v1!");
}

#[test]
fn saving_does_not_copy_a_shared_value_that_has_nothing_to_change() {
    let dir = test_dir("saving_does_not_copy_a_shared_value_that_has_nothing_to_change");
    let file = dir.join("a.txt");
    fs::write(&file, "v1").unwrap();

    let mut a = Text::load(&file).unwrap();
    let b = a.clone();
    // Not dirty: nothing to write.
    fs::write(&file, "changed on the disk").unwrap();
    a.save().unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "changed on the disk");
    assert!(a.ptr_eq(&b));

    // Forced: written, and no flag to change.
    a.save_forced().unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "v1");
    assert!(a.ptr_eq(&b));
}

#[test]
fn saving_a_shared_dirty_value_copies_it() {
    let dir = test_dir("saving_a_shared_dirty_value_copies_it");
    let file = dir.join("a.txt");
    fs::write(&file, "v1").unwrap();

    let mut a = Text::load(&file).unwrap();
    a.push_str("!");
    let b = a.clone();
    // The flag of `a` is cleared, not the one of the value that `b` still shares: a copy is saved.
    a.save().unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "v1!");
    assert!(a.is_not_dirty() && b.is_dirty());
    assert!(!a.ptr_eq(&b));
    assert_eq!((*a).clone(), *b);
}

#[test]
fn the_path_of_a_clone_changes_alone() {
    let dir = test_dir("the_path_of_a_clone_changes_alone");
    fs::write(dir.join("a.txt"), "v1").unwrap();

    let mut a = Text::load(dir.join("a")).unwrap();
    let b = a.clone();
    a.rename_path(dir.join("b")).unwrap();
    assert!(!a.ptr_eq(&b));
    assert_eq!(a.get_path().unwrap().file_name().unwrap(), "b");
    assert_eq!(b.get_path().unwrap().file_name().unwrap(), "a");
    assert!(dir.join("b.txt").exists() && !dir.join("a.txt").exists());

    // Only the clone that was moved is saved.
    assert!(a.is_dirty() && b.is_not_dirty());
    drop(b);
    assert!(!dir.join("a.txt").exists());
    drop(a);
    assert_eq!(fs::read_to_string(dir.join("b.txt")).unwrap(), "v1");
}

#[test]
fn it_is_not_shared_by_path_and_not_stored_by_the_manager() {
    let dir = test_dir("it_is_not_shared_by_path_and_not_stored_by_the_manager");
    let file = dir.join("a.txt");
    fs::write(&file, "v1").unwrap();

    // Unlike an asset: the same file gives another value, and nothing is loaded in the manager.
    let a = Text::load(&file).unwrap();
    let mut b = Text::load(&file).unwrap();
    assert!(!a.ptr_eq(&b));
    assert_eq!(a, b, "same file system, path and value");
    assert_eq!(Assets.len(), 0);

    b.push_str("!");
    assert_eq!(*a, "v1");
    assert_ne!(a, b);
    assert_eq!(a.clone(), a);
}

#[test]
fn load_create_and_extract() {
    let dir = test_dir("load_create_and_extract");
    let file = dir.join("a.txt");

    let created = Text::load_or_create(&file, || "new".to_owned());
    assert_eq!(fs::read_to_string(&file).unwrap(), "new", "created, then saved");
    assert_eq!(*Text::load(&file).unwrap(), "new");
    assert!(Text::from_value("value".to_owned()).get_path().is_none());
    assert_eq!(Text::from_path_and_value(Some(dir.join("b")), "b".to_owned()).get_path().unwrap().file_name().unwrap(), "b");

    // Only the one that is alone gives its value.
    let shared = created.clone();
    assert!(WrapperTryIntoInner::into_inner(created).is_none());
    let (path, value) = WrapperTryIntoInner::into_inner(shared).unwrap();
    assert_eq!((path.is_some(), value.as_str()), (true, "new"));

    let a = Text::from_value("a".to_owned());
    let b = a.clone();
    let (path, value) = WrapperTryIntoInnerOrClone::into_inner_or_clone(a);
    assert_eq!((path, value.as_str()), (None, "a"));
    assert_eq!(*b, "a");
    assert_eq!(b.into_value(), "a");

    // From a value, or a file.
    assert_eq!(*Text::from("x".to_owned()), "x");
    assert_eq!(*Text::from(File::from_value("y".to_owned())), "y");
    assert_eq!(Text::from_value("z".to_owned()).into_file().into_value(), "z");
}

#[test]
fn save_if_unchanged_for() {
    let dir = test_dir("save_if_unchanged_for");
    let file = dir.join("a.txt");
    fs::write(&file, "v1").unwrap();

    let mut a = Text::load(&file).unwrap();
    let before = a.last_change();
    a.push_str("!");
    assert!(a.last_change() >= before);

    a.save_if_unchanged_for(1.hours()).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "v1", "mutated recently");

    a.save_if_unchanged_for(0.secs()).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "v1!");
    assert!(a.is_not_dirty());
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
    assert_eq!(*b, "the content");

    // Without a path: the value is serialized
    let value = Text::from_value("no path".to_owned());
    let ron = value.to_ron().unwrap();
    assert!(ron.contains("no path"));
    let value = Text::from_ron(&ron).unwrap();
    assert_eq!(value.get_path(), None);
    assert_eq!(*value, "no path");
}

#[test]
fn formatting_and_writing() {
    use std::fmt::Write;

    let mut a = Text::from_value("a".to_owned());
    let b = a.clone();
    write!(a, "b").unwrap();
    assert_eq!((&*a as &str, &*b as &str), ("ab", "a"));
    assert!(format!("{a}").starts_with("AssetCow ab"));
    assert!(format!("{b:?}").starts_with("AssetCow"));
}
*/

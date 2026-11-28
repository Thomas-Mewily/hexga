//! Reload / auto save all the assets of a type, or of all types.
//!
//! Separated from the other tests: it acts on all the loaded `String` assets.
use hexga_asset::prelude::*;
use hexga_time::prelude::*;
use hexga_utils::dirty::prelude::*;
use std::{fs, path::PathBuf};

type Text = AssetGlobal<String>;

fn test_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from("_tmp").join("hexga_asset_tests").join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn hot_reload_and_auto_save() {
    let dir = test_dir("hot_reload_and_auto_save");
    let a_path = dir.join("a.txt");
    let b_path = dir.join("b.txt");
    fs::write(&a_path, "a1").unwrap();
    fs::write(&b_path, "b1").unwrap();

    let mut a = Text::load(&a_path).unwrap();
    let b = Text::load(&b_path).unwrap();

    // Hot reload all the assets of the same type
    fs::write(&a_path, "a2").unwrap();
    fs::write(&b_path, "b2").unwrap();
    Assets::of::<String>().try_hot_reload().unwrap();
    assert_eq!(*a.value(), "a2");
    assert_eq!(*b.value(), "b2");

    // Hot reload all the assets of all types
    fs::write(&a_path, "a3").unwrap();
    Assets.try_hot_reload().unwrap();
    assert_eq!(*a.value(), "a3");

    // Auto save
    let mut assets = Assets;
    let mut manager = Assets::of::<String>();
    assert_eq!(assets.auto_save_duration(), None);

    let before = a.last_time_change();
    a.value_mut().push_str("!");
    assert!(a.last_time_change() >= before);

    assets.try_update_auto_save().unwrap();
    assert_eq!(fs::read_to_string(&a_path).unwrap(), "a3", "no auto save duration");

    assets.set_auto_save_duration(Some(1.hours()));
    assert_eq!(a.auto_save_duration(), Some(1.hours()));
    assets.try_update_auto_save().unwrap();
    assert_eq!(fs::read_to_string(&a_path).unwrap(), "a3", "mutated recently");

    // Per type duration
    manager.set_auto_save_duration(Some(0.secs()));
    assert_eq!(a.auto_save_duration(), Some(0.secs()));
    assets.try_update_auto_save().unwrap();
    assert_eq!(fs::read_to_string(&a_path).unwrap(), "a3!");
    assert!(!a.is_dirty());

    manager.set_auto_save_duration(None);
    assert_eq!(a.auto_save_duration(), Some(1.hours()));
}

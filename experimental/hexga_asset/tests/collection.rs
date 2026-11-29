//! The collection traits of `AssetsOfType` / `Assets`.
//!
//! Separated from the other tests: it counts all the loaded assets.
use hexga_asset::prelude::*;
use hexga_core::prelude::{Get, Length, TryGet};
use std::{fs, path::PathBuf};

type Text = Asset<String>;

fn test_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from("_tmp").join("hexga_asset_tests").join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn assets_of_type_collection() {
    let dir = test_dir("assets_of_type_collection");
    fs::write(dir.join("a.txt"), "a").unwrap();
    fs::write(dir.join("b.txt"), "b").unwrap();

    let texts = Assets::of::<String>();
    assert!(texts.is_empty());
    assert_eq!(Assets.len(), 0);

    let a = Text::load(dir.join("a.txt")).unwrap();
    let _b = Text::load(dir.join("b")).unwrap();
    assert_eq!(texts.len(), 2);
    assert_eq!(Assets.len(), 2);

    // Get: the loaded asset at this path (the path is resolved)
    assert!(texts.get(dir.join("a")).unwrap().ptr_eq(&a));
    assert!(texts.contains(dir.join("b.txt")));

    // Get never load an asset
    fs::write(dir.join("c.txt"), "c").unwrap();
    assert!(!texts.contains(dir.join("c")));
    assert!(texts.get(dir.join("c")).is_none());
    assert!(texts.try_get(dir.join("c")).is_err());
    assert_eq!(texts.len(), 2);

    // Iterate on the loaded assets
    let mut values: Vec<String> = texts.clone().into_iter().map(|asset| asset.value().clone()).collect();
    values.sort();
    assert_eq!(values, ["a", "b"]);
    assert_eq!((&texts).into_iter().count(), 2);

    drop(a);
    assert_eq!(texts.len(), 1);
    assert!(!texts.contains(dir.join("a")));
}

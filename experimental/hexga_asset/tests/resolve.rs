//! Resolving the paths (see `GetAutoResolve`).
//!
//! Only one test: it changes the global values.
use hexga_asset::prelude::*;
use hexga_encoding::prelude::*;
use hexga_io::prelude::*;
use std::fs;

/// A fresh, empty directory for one test.
fn test_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from("_tmp").join("hexga_resolve_tests").join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn auto_resolve() {
    use hexga_core::prelude::Get;

    let dir = test_dir("auto_resolve");

    // 1) By default: resolved, unless the feature `io_no_resolve`
    assert_eq!(Assets.auto_resolve(), hexga_asset::RESOLVE);
    #[cfg(not(feature = "io_no_resolve"))]
    {
        fs::write(dir.join("b.txt"), "b").unwrap();
        let mut b = Asset::<String>::load(dir.join("b")).unwrap();
        assert_eq!(*b.value(), "b");
        assert_eq!(b.get_path().unwrap().extension(), None);
        // Only for this asset
        b.set_auto_resolve(Some(false));
        assert_eq!(b.get_path().unwrap().extension().unwrap(), "txt");
    }

    // 2) Not resolving the strings
    fs::write(dir.join("a.txt"), "txt").unwrap();
    fs::write(dir.join("a.ron"), "\"ron\"").unwrap();
    let mut strings = Assets::of::<String>();
    strings.set_auto_resolve(Some(false));
    assert!(!strings.auto_resolve());

    // The path is used as it is
    assert!(Asset::<String>::load(dir.join("a")).is_err());
    let txt = Asset::<String>::load(dir.join("a.txt")).unwrap();
    let ron = Asset::<String>::load(dir.join("a.ron")).unwrap();
    assert_eq!(*txt.value(), "txt");
    assert_eq!(*ron.value(), "ron");

    // Not the same file: not the same asset. The portable path keeps its extension.
    assert!(!txt.ptr_eq(&ron));
    assert_eq!(txt.get_path().unwrap().extension().unwrap(), "txt");
    assert!(strings.contains(dir.join("a.txt")));
    assert!(!strings.contains(dir.join("a")));

    // No extension is added
    let mut c = Asset::<String>::from_value("c".to_owned());
    c.set_path(Some(dir.join("c"))).unwrap();
    c.save().unwrap();
    assert!(dir.join("c").exists());

    // Another extension is another file
    let mut d = Asset::<String>::from_value("d".to_owned());
    d.set_path(Some(dir.join("a.json"))).unwrap();
    assert!(d.set_path(Some(dir.join("a.txt"))).is_err());

    // Hot reload: the file must still be there
    let mut txt = txt;
    fs::write(dir.join("a.txt"), "edited").unwrap();
    txt.try_hot_reload().unwrap();
    assert_eq!(*txt.value(), "edited");

    // Resolving or not, the same file is the same asset
    strings.set_auto_resolve(Some(true));
    assert!(Asset::<String>::load(dir.join("a.txt")).unwrap().ptr_eq(&txt));
    assert_eq!(txt.get_path().unwrap().extension(), None);
    strings.set_auto_resolve(None);

    // 3) The files use the global value
    Assets.set_auto_resolve(Some(false));
    assert!(File::<String>::load(dir.join("a")).is_err());
    let file = File::<String>::load(dir.join("a.ron")).unwrap();
    assert_eq!(file.get_path().unwrap().extension().unwrap(), "ron");

    // Serialized with its extension, so it can be loaded back
    let serialized = file.to_ron().unwrap();
    assert!(serialized.as_str().contains("a.ron"), "{serialized}");
    assert_eq!(*File::<String>::from_ron(&serialized).unwrap().value(), "ron");

    Assets.set_auto_resolve(None);
    assert_eq!(Assets.auto_resolve(), hexga_asset::RESOLVE);
}

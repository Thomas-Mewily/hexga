use hexga_asset::prelude::*;
use hexga_io::prelude::*;
use std::fs;

/// A fresh, empty directory for one test (in the global file system).
fn test_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from("_tmp").join("hexga_path_tests").join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn to_portable_path() {
    assert_eq!(Path::new("sub/./x/../a.txt").to_portable_path(), PathBuf::from("sub/a"));
    assert_eq!(Path::new("../a").to_portable_path(), PathBuf::from("../a"));
    assert_eq!(Path::new("/../a.txt").to_portable_path(), PathBuf::from("/a"));
    #[cfg(windows)]
    {
        assert_eq!(Path::new(r"sub\a.txt").to_portable_path().to_str().unwrap(), "sub/a");
        assert_eq!(Path::new(r"C:\sub\a.txt").to_portable_path().to_str().unwrap(), "C:/sub/a");
    }
}

#[test]
fn portable_path() {
    let dir = test_dir("portable_path");
    fs::write(dir.join("a.txt"), "a").unwrap();

    let a = Asset::<String>::load(dir.join("a.txt")).unwrap();
    let path = a.get_path().unwrap();
    let path = path.to_str().unwrap();
    assert!(!path.contains('\\'), "{path}");
    assert!(path.ends_with("/a"), "{path}");
}

#[test]
fn data_file_system() {
    // The `data` folder next to the exe
    let data = CurrentWorkingDirectory::from_fs(FsSandboxed::data_dir().unwrap());
    let data_dir = PathBuf::data_dir().unwrap().join("hexga_path_tests");
    let _ = fs::remove_dir_all(&data_dir);

    let mut file = File::<String>::from_value_in("data".to_owned(), data.clone());
    file.set_path(Some("hexga_path_tests/a.txt")).unwrap();
    file.save().unwrap();
    assert_eq!(file.get_path(), Some(PathBuf::from("hexga_path_tests/a")));
    assert!(data_dir.join("a.txt").exists());

    // The same file, from the disk without sandbox
    let global = File::<String>::load(data_dir.join("a.txt")).unwrap();
    assert_eq!(*global.value(), "data");

    // Outside of the data folder
    let mut back = File::<String>::from_value_in("back".to_owned(), data.clone());
    assert!(back.set_path(Some("../outside.txt")).is_err());
    assert_eq!(back.get_path(), None);

    // Same for the assets
    let asset = Asset::<String>::load_in("hexga_path_tests/a", data).unwrap();
    assert_eq!(asset.get_path(), Some(PathBuf::from("hexga_path_tests/a")));
    assert_eq!(*asset.value(), "data");
}

#[test]
fn same_name_with_another_extension() {
    let dir = test_dir("same_name_with_another_extension");
    fs::write(dir.join("a.ron"), "\"a\"").unwrap();

    // `a.ron` already use the portable path `.../a`
    let mut b = Asset::<String>::from_value("b".to_owned());
    assert!(b.set_path(Some(dir.join("a.txt"))).is_err());
    assert_eq!(b.get_path(), None);

    // Changing the extension of its own file is fine: the portable path don't change
    let mut c = Asset::<String>::load_or_create(dir.join("c.txt"), || "c".to_owned());
    let path = c.get_path();
    c.rename_path(dir.join("c.json")).unwrap();
    assert_eq!(c.get_path(), path);
    assert!(dir.join("c.json").exists() && !dir.join("c.txt").exists());
}

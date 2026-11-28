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
fn portable_and_platform_path() {
    let dir = test_dir("portable_and_platform_path");
    fs::write(dir.join("a.txt"), "a").unwrap();

    let a = AssetGlobal::<String>::load(dir.join("a.txt")).unwrap();

    let path = a.get_path().unwrap();
    let path = path.to_str().unwrap();
    assert!(!path.contains('\\'), "{path}");
    assert!(path.ends_with("/a"), "{path}");

    let platform = a.get_platform_path().unwrap();
    assert!(platform.is_absolute());
    assert_eq!(platform.extension().unwrap(), "txt");
    assert!(platform.exists());
}

#[test]
fn convert_between_file_systems() {
    // `IoData`: the `data` folder next to the exe
    let data_dir = IoData.platform_path("hexga_path_tests").unwrap();
    let _ = fs::remove_dir_all(&data_dir);

    let mut data = FileData::from_value("data".to_owned());
    data.set_path(Some("hexga_path_tests/a.txt")).unwrap();
    data.save().unwrap();
    assert_eq!(data.get_path(), Some(PathBuf::from("hexga_path_tests/a")));

    let platform = data.get_platform_path().unwrap();
    assert!(platform.is_absolute());
    assert!(platform.ends_with("data/hexga_path_tests/a.txt"), "{}", platform.display());
    assert!(platform.exists());

    // data -> global
    let global = FileGlobal::<String>::load(&platform).unwrap();
    assert_eq!(*global.value(), "data");
    assert_eq!(global.get_platform_path(), Some(platform.clone()));

    // global -> data
    let mut back = FileData::from_value("back".to_owned());
    back.set_platform_path(Some(&platform)).unwrap();
    assert_eq!(back.get_path(), data.get_path());

    // Outside of the data folder
    let outside = test_dir("convert_between_file_systems").join("b.txt");
    assert!(back.set_platform_path(Some(&outside)).is_err());
    assert_eq!(back.get_path(), data.get_path());

    // Same for the assets
    let asset = AssetData::<String>::load("hexga_path_tests/a").unwrap();
    assert_eq!(asset.get_path(), Some(PathBuf::from("hexga_path_tests/a")));
    assert_eq!(asset.get_platform_path(), Some(platform));
}

#[test]
fn same_name_with_another_extension() {
    let dir = test_dir("same_name_with_another_extension");
    fs::write(dir.join("a.ron"), "\"a\"").unwrap();

    // `a.ron` already use the portable path `.../a`
    let mut b = AssetGlobal::<String>::from_value("b".to_owned());
    assert!(b.set_path(Some(dir.join("a.txt"))).is_err());
    assert_eq!(b.get_path(), None);

    // Changing the extension of its own file is fine: the portable path don't change
    let mut c = AssetGlobal::load_or_create(dir.join("c.txt"), || "c".to_owned());
    let path = c.get_path();
    c.rename_path(dir.join("c.json")).unwrap();
    assert_eq!(c.get_path(), path);
    assert_eq!(c.get_platform_path().unwrap().extension().unwrap(), "json");
}

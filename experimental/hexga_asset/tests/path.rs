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
fn portable_and_root_unsandboxed_path() {
    let dir = test_dir("portable_and_root_unsandboxed_path");
    fs::write(dir.join("a.txt"), "a").unwrap();

    let a = Asset::<String>::load(dir.join("a.txt")).unwrap();

    let path = a.get_path().unwrap();
    let path = path.to_str().unwrap();
    assert!(!path.contains('\\'), "{path}");
    assert!(path.ends_with("/a"), "{path}");
    // Without sandbox, all the paths are the same
    assert_eq!(a.get_path_root(), a.get_path());

    let unsandboxed = a.get_path_root_unsandboxed().unwrap();
    assert!(unsandboxed.is_absolute());
    assert_eq!(unsandboxed.extension().unwrap(), "txt");
    assert!(unsandboxed.exists());
}

#[test]
fn convert_between_sandboxes() {
    // The `data` folder next to the exe
    let data = IoSandbox::data();
    let data_dir = Io.canonicalize(data.root().join("hexga_path_tests")).unwrap();
    let _ = fs::remove_dir_all(&data_dir);

    let mut file = {
        let _guard = data.enter();
        File::<String>::from_value("data".to_owned())
    };
    file.set_path(Some("hexga_path_tests/a.txt")).unwrap();
    file.save().unwrap();
    assert_eq!(file.get_path(), Some(PathBuf::from("hexga_path_tests/a")));
    assert_eq!(file.get_path_root(), Some(PathBuf::from("hexga_path_tests/a")));

    let unsandboxed = file.get_path_root_unsandboxed().unwrap();
    assert!(unsandboxed.is_absolute());
    assert!(unsandboxed.ends_with("data/hexga_path_tests/a.txt"), "{}", unsandboxed.display());
    assert!(unsandboxed.exists());

    // data -> global: the unsandboxed path is the same in all the sandboxes
    let global = File::<String>::load(&unsandboxed).unwrap();
    assert_eq!(*global.value(), "data");
    assert_eq!(global.get_path_root_unsandboxed(), Some(unsandboxed.clone()));

    // global -> data
    let mut back = {
        let _guard = data.enter();
        File::<String>::from_value("back".to_owned())
    };
    back.set_path_root_unsandboxed(Some(&unsandboxed)).unwrap();
    assert_eq!(back.get_path(), file.get_path());

    // Outside of the data folder
    let outside = Io.canonicalize(test_dir("convert_between_sandboxes").join("b.txt")).unwrap();
    assert!(back.set_path_root_unsandboxed(Some(&outside)).is_err());
    assert_eq!(back.get_path(), file.get_path());

    // Same for the assets
    let asset = Asset::<String>::load_in_sandbox("hexga_path_tests/a", &data).unwrap();
    assert_eq!(asset.get_path(), Some(PathBuf::from("hexga_path_tests/a")));
    assert_eq!(asset.get_path_root_unsandboxed(), Some(unsandboxed));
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
    assert_eq!(c.get_path_root_unsandboxed().unwrap().extension().unwrap(), "json");
}

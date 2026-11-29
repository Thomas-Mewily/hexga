#![allow(unstable_name_collisions)]
use hexga_io::{FsGlobal, NormalizeError, prelude::*};

fn normalize(path: &str) -> Result<PathBuf, NormalizeError> {
    NormalizeLexically::normalize_lexically(Path::new(path))
}

#[test]
fn relative() {
    assert_eq!(normalize("").unwrap(), PathBuf::new());
    assert_eq!(normalize("a/b").unwrap(), Path::new("a").join("b"));
    assert_eq!(normalize("a/./b/").unwrap(), Path::new("a").join("b"));
    assert_eq!(normalize("a/b/../c").unwrap(), Path::new("a").join("c"));
    assert_eq!(normalize("a/..").unwrap(), PathBuf::new());
    // The leading `.` is kept
    assert_eq!(normalize("./a/../b").unwrap(), Path::new(".").join("b"));
}

#[test]
fn absolute() {
    assert_eq!(normalize("/").unwrap(), Path::new("/"));
    assert_eq!(normalize("/a/./b/../c").unwrap(), Path::new("/a").join("c"));
    assert_eq!(normalize("/a/..").unwrap(), Path::new("/"));
}

#[test]
fn above_the_root_fail() {
    assert_eq!(normalize(".."), Err(NormalizeError));
    assert_eq!(normalize("../a"), Err(NormalizeError));
    assert_eq!(normalize("a/../.."), Err(NormalizeError));
    assert_eq!(normalize("./.."), Err(NormalizeError));
    assert_eq!(normalize("/.."), Err(NormalizeError));
    assert_eq!(normalize("/a/../../b"), Err(NormalizeError));
}

#[cfg(windows)]
#[test]
fn windows_prefix() {
    assert_eq!(normalize(r"C:\a\..\b").unwrap(), Path::new(r"C:\b"));
    assert_eq!(normalize(r"C:\a\..").unwrap(), Path::new(r"C:\"));
    assert_eq!(normalize(r"C:\.."), Err(NormalizeError));
    // Relative to the current directory of the drive
    assert_eq!(normalize(r"C:a\..\b").unwrap(), Path::new(r"C:b"));
    assert_eq!(normalize(r"C:.."), Err(NormalizeError));
}

#[test]
fn idempotent() {
    for path in ["a/b/../c", "/a/./b", "./a/b/..", ""] {
        let once = normalize(path).unwrap();
        assert_eq!(once.normalize_lexically().unwrap(), once);
    }
}

#[test]
fn file_system_normalize_is_lexical() {
    // A relative path stays relative: it is relative to the default directory of the file system
    assert_eq!(NormalizeLexically::normalize_lexically(Path::new("a/b/../c")).unwrap(), Path::new("a").join("c"));
    assert!(NormalizeLexically::normalize_lexically(Path::new("../a")).is_err());
    // The real path is absolute: relative to the current directory of the process
    assert!(FsGlobal.canonicalize("a/..").unwrap().is_absolute());
}

#[test]
fn global_cursor_is_at_the_current_directory() {
    assert_eq!(&*Fs.current_dir(), std::env::current_dir().unwrap());
}

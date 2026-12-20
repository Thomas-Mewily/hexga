//! The macros that embed files (see `hexga_io_macro`). The paths are relative to the folder of the crate.
use hexga_io::{FileKind, FsMemory, IoMetadata, prelude::*};

macro_rules! collect {
    ($path:literal, $bytes:expr, $fs_meta:expr, $files:ident) => {
        $files.push(($path, $bytes.as_slice(), $fs_meta));
    };
}

#[test]
fn map_on_file() {
    let mut files: Vec<(&str, &[u8], IoMetadata)> = Vec::new();
    map_on_file!("tests/embedded/a.txt", collect, files);
    assert_eq!(files.len(), 1);
    let (path, bytes, meta) = files[0];
    assert_eq!((path, bytes), ("tests/embedded/a.txt", b"a".as_slice()));
    assert_eq!(meta.len(), 1);
    assert_eq!(meta.file_type(), Some(FileKind::File));
    assert!(meta.modified().is_some());
}

#[test]
fn map_on_dir_is_recursive_and_sorted() {
    let mut files: Vec<(&str, &[u8], IoMetadata)> = Vec::new();
    map_on_dir!("tests/embedded", collect, files);
    let files: Vec<_> = files.into_iter().map(|(path, bytes, meta)| (path, bytes, meta.len())).collect();
    assert_eq!(files, [("tests/embedded/a.txt", b"a".as_slice(), 1), ("tests/embedded/sub/b.txt", b"bb".as_slice(), 2)]);
}

#[test]
fn map_on_with_the_arms_of_a_macro() {
    let mut len = 0;
    map_on_dir!("tests/embedded/", ($path:literal, $bytes:expr, $fs_meta:expr) => { len += $bytes.len() as u64 + $fs_meta.len(); });
    assert_eq!(len, 6);
}

// Embedded in a static: the bytes are a constant
macro_rules! static_bytes {
    ($path:literal, $bytes:expr, $fs_meta:expr) => {
        static A: &[u8] = $bytes;
    };
}
map_on_file!("tests/embedded/a.txt", static_bytes);

#[test]
fn map_on_file_in_a_static() {
    assert_eq!(A, b"a");
}

#[test]
fn fs_write_in_memory() {
    Fs.scope_fn_with(FileSystem::new(FsMemory::default()), |_| {
        embbed_file!("tests/embedded/a.txt").unwrap();
        embbed_file!("tests/embedded/sub/b.txt", "somewhere/else.txt").unwrap();
        embbed_dir!("tests/embedded", String::from("copy")).unwrap();
        assert_eq!(Fs.read_bytes_at("tests/embedded/a.txt").unwrap().as_ref(), b"a");
        assert_eq!(Fs.read_bytes_at("somewhere/else.txt").unwrap().as_ref(), b"bb");
        assert_eq!(Fs.read_bytes_at("copy/a.txt").unwrap().as_ref(), b"a");
        assert_eq!(Fs.read_bytes_at("copy/sub/b.txt").unwrap().as_ref(), b"bb");
        assert!(!Fs.exist_at("tests/embedded/sub/b.txt"));
    });
}

/// Only on the web: elsewhere the code is not compiled, and nothing is embedded.
#[test]
fn on_wasm_does_nothing_elsewhere() {
    Fs.scope_fn_with(FileSystem::new(FsMemory::default()), |_| {
        on_wasm!(embbed_dir!("tests/embedded").unwrap());
        assert_eq!(Fs.exist_at("tests/embedded/a.txt"), cfg!(all(target_arch = "wasm32", target_os = "unknown")));
    });
}

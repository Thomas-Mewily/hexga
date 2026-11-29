//! Replace the file system of the thread (`Fs`) by a `FsPrint`: every operation is printed (see `FsLog` to log them).
//!
//! Loading the same path twice gives the same asset: the file is only read once.
//! When the 2 handles are dropped, the asset is unloaded: it is not dirty, so nothing is written.
//!
//! Run with `cargo run -p hexga_asset --example print_fs`
use hexga_asset::prelude::*;
use hexga_io::{FsGlobal, FsPrint, prelude::*};

fn loaded() -> usize {
    Assets::of::<String>().assets().len()
}

fn main() {
    // The disk (relative to the current directory), but every operation is printed
    Fs.set_fs(FileSystem::new(FsPrint::new(FsGlobal)));

    println!("--- create the file");
    let _ = Fs.remove_at("_tmp/print_fs");
    Fs.write_bytes_at("_tmp/print_fs/hello.txt", b"hello").unwrap();

    println!("--- load it");
    let first = Asset::<String>::load("_tmp/print_fs/hello.txt").unwrap();

    println!("--- load the same path again: already loaded, the file is not read");
    let second = Asset::<String>::load("_tmp/print_fs/hello.txt").unwrap();
    assert!(first.ptr_eq(&second));
    println!("same asset: {}, value: {}, loaded: {}", first.ptr_eq(&second), *second.value(), loaded());
    assert_eq!(loaded(), 1);

    println!("--- drop the 2 handles");
    drop(first);
    println!("first dropped, loaded: {}", loaded());
    assert_eq!(loaded(), 1);
    drop(second);
    println!("second dropped, loaded: {}", loaded());
    assert_eq!(loaded(), 0);
}

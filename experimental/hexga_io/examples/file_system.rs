//! The basic operations of a file system (here `Io`: the disk).
//!
//! - The `_at` functions use the path as it is, the other ones resolve the missing extension first.
//! - The paths are relative to the home of the current sandbox (see the `sandbox` example).
//!   Without sandbox (the default), it is the current directory.
//!
//! Run with `cargo run -p hexga_io --example file_system`
use hexga_io::prelude::*;
use std::time::{Duration, SystemTime};

fn main() -> IoResult {
    Io.remove_at("_tmp/file_system")?;

    // Write and read a file. The missing directories are created.
    Io.write_bytes_at("_tmp/file_system/notes.txt", b"buy milk")?;
    let notes = Io.read_bytes_at("_tmp/file_system/notes.txt")?;
    println!("[read]     {}", String::from_utf8_lossy(&notes));

    // The extension can be omitted (if only one file have this name)
    assert_eq!(Io.read_bytes("_tmp/file_system/notes")?, notes);
    assert!(Io.exist("_tmp/file_system/notes"));
    assert!(!Io.exist_at("_tmp/file_system/notes"));
    let resolved = Io.resolve_path("_tmp/file_system/notes")?;
    println!("[resolve]  notes -> {}", resolved.file_name().unwrap().display());

    // Directories
    Io.create_dir("_tmp/file_system/archive")?;
    Io.rename("_tmp/file_system/notes", "_tmp/file_system/archive/notes.txt")?;
    for entry in Io.read_dir_at("_tmp/file_system/archive")? {
        println!("[dir]      archive contains {}", entry?.file_name().unwrap().display());
    }

    // When the file was modified for the last time
    let an_hour_ago = SystemTime::now() - Duration::from_secs(60 * 60);
    Io.set_modified("_tmp/file_system/archive/notes", an_hour_ago)?;
    let age = Io.modified("_tmp/file_system/archive/notes")?.elapsed().unwrap_or_default();
    println!("[modified] {} min ago", age.as_secs() / 60);

    // A missing file is an error, removing it is not
    println!("[missing]  {:?}", Io.read_bytes("_tmp/file_system/missing").unwrap_err().kind());
    Io.remove_at("_tmp/file_system/missing")?;
    Ok(())
}

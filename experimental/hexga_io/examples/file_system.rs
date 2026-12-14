//! The basic operations of a file system (here `Fs`: the current file system, the disk by default).
//!
//! - The `_at` functions use the path as it is, the other ones resolve the missing extension first.
//! - The relative paths are relative to the current directory (see `Fs::cd`).
//!   `Fs` can also be sandboxed (see the `sandbox` example).
//!
//! Run with `cargo run -p hexga_io --example file_system`
use hexga_io::prelude::*;
use hexga_io::SystemTime;
use std::time::Duration;

fn main() -> IoResult {
    Fs.remove_at("_tmp/file_system")?;

    // Write and read a file. The missing directories are created.
    Fs.write_bytes_at("_tmp/file_system/notes.txt", b"buy milk")?;
    let notes = Fs.read_bytes_at("_tmp/file_system/notes.txt")?;
    println!("[read]     {}", String::from_utf8_lossy(&notes));

    // The extension can be omitted (if only one file have this name)
    assert_eq!(Fs.read_bytes("_tmp/file_system/notes")?, notes);
    assert!(Fs.exist("_tmp/file_system/notes"));
    assert!(!Fs.exist_at("_tmp/file_system/notes"));
    let resolved = Fs.resolve_path("_tmp/file_system/notes")?;
    println!("[resolve]  notes -> {}", resolved.file_name().unwrap().display());

    // Directories
    Fs.create_dir("_tmp/file_system/archive")?;
    Fs.move_to("_tmp/file_system/notes", "_tmp/file_system/archive/notes.txt")?;
    for entry in Fs.read_dir_at("_tmp/file_system/archive")? {
        println!("[dir]      archive contains {}", entry?.file_name().unwrap().display());
    }

    // When the file was modified for the last time
    let an_hour_ago = SystemTime::now() - Duration::from_secs(60 * 60);
    Fs.set_modification_time("_tmp/file_system/archive/notes", an_hour_ago)?;
    let age = Fs.modified("_tmp/file_system/archive/notes")?.std_elapsed().unwrap_or_default();
    println!("[modified] {} min ago", age.as_secs() / 60);

    // A missing file is an error, removing it is not
    println!("[missing]  {:?}", Fs.read_bytes("_tmp/file_system/missing").unwrap_err().kind());
    Fs.remove_at("_tmp/file_system/missing")?;
    Ok(())
}

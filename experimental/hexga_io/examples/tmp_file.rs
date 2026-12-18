//! Create and clean up a file in Hexga's `.tmp` directory.
//! Run with `cargo run -p hexga_io --example tmp_file`.
use hexga_io::{FsMemory, prelude::*};
use std::io::Write;

fn main() -> IoResult {
    let fs = FsMemory::default();
    fs.create_dir("saves")?;

    let (path, mut file) = fs.create_tmp_file("saves", "ron")?;
    file.write_all(b"new save data")?;
    drop(file);

    println!("Temporary file: {}", path.display());
    println!("Before cleanup:\n{}", fs.debug_tree("saves")?);
    assert_eq!(&*fs.read_bytes_at(&path)?, b"new save data");

    println!("Removed: {:?}", fs.delete_tmp_file("saves")?);
    println!("After cleanup:\n{}", fs.debug_tree("saves")?);
    Ok(())
}

//! Embed files in the binary with `map_on_file!` and `map_on_dir!`.
//!
//! The macro is called with the path, the bytes (`&'static [u8; N]`) and the `IoMetadata` of every file, at compile time.
//! The paths are relative to the folder of the crate (its `Cargo.toml`).
use hexga_io::prelude::*;

// With a named macro: here, a static per file
macro_rules! hello {
    ($path:literal, $bytes:expr, $fs_meta:expr) => {
        static HELLO: &[u8] = $bytes;
    };
}
map_on_file!("examples/embedded/hello.txt", hello);

// Extra arguments are given after the metadata
macro_rules! print_file {
    ($path:literal, $bytes:expr, $fs_meta:expr, $prefix:expr) => {
        let meta: hexga_io::IoMetadata = $fs_meta;
        println!("{}{:<36} {:>3} bytes, modified {:?} ago", $prefix, $path, meta.len(), meta.modified().and_then(|time| time.std_elapsed()).unwrap_or_default());
    };
}

fn main() {
    println!("HELLO = {:?}", std::str::from_utf8(HELLO).unwrap());

    println!("\nEvery embedded file:");
    map_on_dir!("examples/embedded", print_file, "  - ");

    // With the arms of a macro, inline
    let mut total = 0;
    map_on_dir!("examples/embedded", ($path:literal, $bytes:expr, $fs_meta:expr) => { total += $bytes.len(); });
    println!("\n{total} bytes embedded");
}

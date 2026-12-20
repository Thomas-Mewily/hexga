//! Write embedded files in the current file system (`Fs`) with `embbed_file!` and `embbed_dir!`,
//! and only on the web with `wasm_embbed_dir!`.
//!
//! On the web there is no disk: `Fs` is in memory (`FsMemory`), and starts empty. Writing the assets in it at the
//! start of `main` lets the rest of the code read them like on desktop. The bytes are `&'static`: `FsMemory` doesn't copy them.
use hexga_io::{FsMemory, prelude::*};

fn main() {
    // What a game does: on the web, write the assets where they are on the disk. Elsewhere this is not compiled,
    // nothing is embedded, and the files are read from the disk.
    // (`cargo run` starts in the folder of the workspace: go to the one of the crate)
    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
    Fs.cd(env!("CARGO_MANIFEST_DIR")).unwrap();
    wasm_embbed_dir!("examples/embedded");
    let hello = Fs.read_bytes_at("examples/embedded/hello.txt").unwrap();
    println!("from {}: {:?}", if cfg!(all(target_arch = "wasm32", target_os = "unknown")) { "memory" } else { "the disk" }, text(&hello));

    // The same thing in an in memory file system, on every platform
    Fs.scope_fn_with(FileSystem::new(FsMemory::default()), |_| {
        embbed_file!("examples/embedded/hello.txt").unwrap(); // at the same path
        embbed_file!("examples/embedded/hello.txt", "greeting.txt").unwrap(); // at another path
        embbed_dir!("examples/embedded", "assets").unwrap(); // assets/hello.txt, assets/data/numbers.txt

        for path in ["examples/embedded/hello.txt", "greeting.txt", "assets/hello.txt", "assets/data/numbers.txt"] {
            println!("[memory] {path:<28} {:?}", text(&Fs.read_bytes_at(path).unwrap()));
        }

        // Not copied: the bytes read are the ones of the binary
        let bytes = Fs.read_bytes_at("greeting.txt").unwrap();
        println!("borrowed from the binary: {}", matches!(bytes, std::borrow::Cow::Borrowed(_)));
    });
}

fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).unwrap().trim_end()
}

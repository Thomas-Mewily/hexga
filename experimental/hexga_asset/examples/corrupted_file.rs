//! `load_or_create` keeps an unreadable save in `.corrupted` before replacing it.
//! Run with `cargo run -p hexga_asset --example corrupted_file`.
use hexga_asset::prelude::*;
use hexga_io::{FileSystem, FsMemory, prelude::*};

fn main() -> IoResult {
    Fs.scope_fn_with(FileSystem::new(FsMemory::default()), |_| {
        // A text file with invalid UTF-8 cannot be decoded as an Asset<String>.
        Fs.write_bytes_at("saves/slot.txt", [0xFF, 0xFE].as_slice())?;
        println!("Before loading:\n{}", Fs.debug_tree("saves")?);

        let save = Asset::<String>::load_or_create("saves/slot.txt", || "new save".to_owned());
        assert_eq!(*save.value(), "new save");
        assert_eq!(&*Fs.read_bytes_at("saves/slot.txt")?, b"new save");
        println!("After loading:\n{}", Fs.debug_tree("saves")?);

        // The original bytes are still available in .corrupted/slot.txt/<time>/slot.txt.
        let versions: Vec<_> = Fs.read_dir_at("saves/.corrupted/slot.txt")?.collect::<IoResult<_>>()?;
        assert_eq!(versions.len(), 1);
        let original = versions[0].join("slot.txt");
        assert_eq!(&*Fs.read_bytes_at(&original)?, &[0xFF, 0xFE]);
        println!("Original bytes kept at {}", original.display());
        Ok(())
    })
}

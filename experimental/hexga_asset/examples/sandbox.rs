//! Sandboxing assets: ex: the assets of a mod can only be loaded from its folder.
//!
//! An asset stores the cursor it was loaded with (`FsCwd`: a file system, maybe sandboxed, and a current directory)
//! and its path relative to it:
//! - it can't be loaded / saved / moved outside of the root of the sandbox, even with a symbolic link,
//! - its path stays relative (serialized as it is, hot reloaded from the same current directory),
//! - the assets it contains are loaded with the same cursor.
//!
//! The current cursor (`Fs`) is used by default: sandbox it for a scope to load everything inside.
//!
//! Run with `cargo run -p hexga_asset --example sandbox`
use hexga_asset::prelude::*;
use hexga_core::prelude::CloneHandle;
use hexga_encoding::prelude::*;
use hexga_io::prelude::*;

/// A level of a mod, with its wall texture: an asset inside an asset.
#[derive(serde::Serialize, serde::Deserialize)]
struct Level {
    name: String,
    wall: Asset<String>,
}
impl Save for Level {}
impl Load for Level {}

fn main() -> FileResult {
    let _ = Fs.remove_at("_tmp/asset_sandbox");
    Fs.write_bytes_at("_tmp/asset_sandbox/secret.txt", b"password").map_err(FileError::new)?;
    Fs.write_bytes_at("_tmp/asset_sandbox/mods/foo/textures/wall.txt", b"a brick wall").map_err(FileError::new)?;
    Fs.create_dir("_tmp/asset_sandbox/mods/foo/levels").map_err(FileError::new)?;

    // Everything in the scope is loaded in the mod `foo`: its root is invisible, the current directory is `/`
    Fs.sandbox_root_fn("_tmp/asset_sandbox/mods/foo", || -> FileResult {
        // 1) Move the current directory to the levels: the paths are relative to it
        Fs.cd("levels").map_err(FileError::new)?;
        let wall = Asset::<String>::load("../textures/wall")?;
        println!("[load]     {} at {} (from {})", *wall.value(), wall.get_path().unwrap().display(), wall.current_fs_cwd().current_dir().display());
        // The same file is the same asset, whatever the current directory
        assert!(Asset::<String>::load("/textures/wall")?.ptr_eq(&wall));

        // 2) Can't go outside of the root
        let error = Asset::<String>::load("../../../secret").unwrap_err();
        println!("[denied]   {:?}", error.kind);
        let mut moved = wall.clone_handle();
        assert!(moved.rename_path("../../outside.txt").is_err());

        // 3) The nested assets are saved with their relative path, and loaded with the same cursor
        let level = Level { name: "The first level".to_owned(), wall: wall.clone_handle() };
        let mut file = File::<Level>::from_path_and_value(Some("level1.ron".into()), level);
        file.save_forced()?;
        drop(file);
        let saved = String::from_utf8_lossy(&Fs.read_bytes("level1").map_err(FileError::new)?).into_owned();
        println!("[saved]    {}", saved.replace('\n', " "));

        let level = File::<Level>::load("level1")?;
        println!("[nested]   {}: {}", level.name, *level.wall.value());
        assert!(level.wall.ptr_eq(&wall));
        Ok(())
    })?;

    // 4) A sandboxed file system can also be given explicitly
    let mod_foo = CurrentWorkingDirectory::from_fs(FsSandboxed::new(hexga_io::FsGlobal, IoSandboxPathBuf::new("_tmp/asset_sandbox/mods/foo".into())));
    let wall = Asset::<String>::load_in("textures/wall", mod_foo.clone())?;
    println!("[explicit] {} at {}", *wall.value(), wall.get_path().unwrap().display());

    // 5) The sandbox is part of the identity: the same file through the disk without sandbox is another asset
    let global = Asset::<String>::load("_tmp/asset_sandbox/mods/foo/textures/wall")?;
    assert!(!global.ptr_eq(&wall));
    println!("[identity] the same file in another sandbox is another asset");
    Ok(())
}

//! A sandbox restricts where the files can be, at runtime. Ex: the files of a mod, or a path read from a save.
//!
//! - The sandbox has a `root`: the paths can't go outside of it, even with a symbolic link.
//!   Inside the sandbox, the root is invisible: the paths start at `/`.
//! - The current directory is not part of the sandbox: it is a cursor in the file system (see `Fs::cd`).
//!
//! `Fs` (the current file system of the thread, used by default) can be sandboxed for a scope.
//!
//! Run with `cargo run -p hexga_io --example sandbox`
use hexga_io::{FsGlobal, prelude::*};

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn main() -> IoResult {
    Fs.remove_at("_tmp/sandbox")?;
    Fs.write_bytes_at("_tmp/sandbox/secret.txt", b"password")?;
    Fs.write_bytes_at("_tmp/sandbox/mods/foo/levels/level1.txt", b"a level")?;
    Fs.write_bytes_at("_tmp/sandbox/mods/foo/textures/wall.txt", b"a wall")?;

    // 1) Sandbox the current file system for a scope: the files of the mod `foo`
    Fs.sandbox_root_fn("_tmp/sandbox/mods/foo", || -> IoResult {
        // The root is invisible: the current directory is `/`
        println!("[root]     current dir: {}", Fs.current_dir().display());
        println!("[read]     {}", text(&Fs.read_bytes("levels/level1")?));

        // Move the current directory: the relative paths start there
        Fs.cd("levels")?;
        println!("[cd]       current dir: {}", Fs.current_dir().display());
        println!("[..]       {}", text(&Fs.read_bytes("../textures/wall")?));
        println!("[/]        {}", text(&Fs.read_bytes("/textures/wall")?));
        for entry in Fs.read_dir_at(".")? {
            println!("[dir]      {}", entry?.display());
        }

        // Can't go outside of the root
        let error = Fs.read_bytes("../../../secret").unwrap_err();
        println!("[denied]   {:?}", error.kind());
        assert_eq!(error.kind(), IoErrorKind::PermissionDenied);

        // A sandbox in the sandbox: starting with a dot, relative to the current directory
        Fs.sandbox_root_fn("./", || assert!(Fs.read_bytes("../textures/wall").is_err()));
        Ok(())
    })?;

    // 2) A sandboxed file system as a value, and a cursor in it
    let mod_foo = FsSandboxed::new(FsGlobal, IoSandboxPathBuf::new("_tmp/sandbox/mods/foo".into()));
    println!("[value]    {}", text(&mod_foo.read_bytes("textures/wall")?));
    let mut cursor = CurrentWorkingDirectory::new(FileSystem::new(mod_foo));
    cursor.set_current_dir("levels")?;
    Fs.scope_fn_with(cursor, |_| println!("[cursor]   {}", text(&Fs.read_bytes("level1").unwrap())));

    // 3) Outside of the scopes: the disk, relative to the current directory of the process
    println!("[global]   {}", text(&Fs.read_bytes("_tmp/sandbox/secret")?));

    // 4) The usual sandbox of a game: the `data` folder next to the exe
    match PathBuf::data_dir() {
        Ok(data) => println!("[data]     {} (the root of `FsSandboxed::data()`)", data.display()),
        // Ex: in the browser.
        Err(error) => println!("[data]     no exe here: {error}"),
    }

    // A sandbox is always valid, even if it points to nothing: then its operations fail.
    let missing = FsSandboxed::new(FsGlobal, IoSandboxPathBuf::new("_tmp/sandbox/missing".into()));
    println!("[nothing]  {:?}", missing.read_bytes("level1").unwrap_err().kind());
    Ok(())
}

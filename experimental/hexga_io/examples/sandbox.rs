//! A sandbox restricts where the files can be, at runtime. Ex: the files of a mod, or a path read from a save.
//!
//! - `root`: the paths can't go outside of it, even with a symbolic link.
//! - `home`: the relative paths start here.
//!
//! There are three kinds of path:
//! - a path: relative to the home. Starting with `/`: relative to the root of the sandbox,
//! - a root path (the `_root` functions): relative to the root of the sandbox,
//! - an unsandboxed path (the `_unsandboxed` functions): relative to the root of the file system. Nothing is checked.
//!
//! A sandbox is just data. It is used by the file system operations once it is the current one:
//! with a guard (`IoSandbox::enter`), a scope (`Scoped::scope`), or for all the threads (`IoSandbox::set_process_default`).
//!
//! Run with `cargo run -p hexga_io --example sandbox`
use hexga_io::prelude::*;
// Not in the prelude: relative to the root of the sandbox, and of the file system
use hexga_io::{FileSystemReadRoot, FileSystemReadRootUnsandboxed};

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn main() -> IoResult {
    Io.remove_at("_tmp/sandbox")?;
    Io.write_bytes_at("_tmp/sandbox/secret.txt", b"password")?;

    // The files of a mod can only be inside its folder. Its levels are loaded from `levels`.
    let mut mod_foo = IoSandbox::new("_tmp/sandbox/mods/foo");
    let levels = mod_foo.with_home("levels");
    // The home is relative to the root
    println!("[sandbox]  root: {}, home: {} ({})", levels.root().display(), levels.home().display(), levels.home_root_unsandboxed().display());

    // 1) With a guard: the sandbox is the current one until the guard is dropped
    {
        let _guard = levels.enter();
        Io.write_bytes_at("level1.txt", b"a level")?; // mods/foo/levels/level1.txt
        Io.write_bytes_at("/textures/wall.txt", b"a wall")?; // mods/foo/textures/wall.txt

        println!("[home]     {}", text(&Io.read_bytes("level1")?));
        println!("[..]       {}", text(&Io.read_bytes("../textures/wall")?));
        println!("[/]        {}", text(&Io.read_bytes("/textures/wall")?));
        println!("[root]     {}", text(&Io.read_bytes_root("textures/wall")?));

        // The paths given back are relative to the home too
        for entry in Io.read_dir_at("../textures")? {
            println!("[dir]      {}", entry?.display());
        }

        // Can't go outside of the root
        let error = Io.read_bytes("../../../secret").unwrap_err();
        println!("[denied]   {:?}", error.kind());
        assert_eq!(error.kind(), IoErrorKind::PermissionDenied);
        // `/` is the root of the sandbox, not of the disk
        assert!(Io.read_bytes("/secret").is_err());
    }

    // 2) With a scope
    mod_foo.scope(|| {
        assert!(Io.exist("levels/level1"));
        println!("[scope]    {}", Io.resolve_path("levels/level1").unwrap().display());
    });

    // 3) Without sandbox (the default): relative to the current directory, and no restriction
    println!("[global]   {}", text(&Io.read_bytes("_tmp/sandbox/secret")?));
    // The unsandboxed functions never check anything
    let unsandboxed = Io.canonicalize("_tmp/sandbox/secret.txt")?;
    let _guard = levels.enter();
    println!("[unsafe]   {}", text(&Io.read_bytes_root_unsandboxed_at(&unsandboxed)?));
    drop(_guard);

    // 4) For the threads that don't enter a sandbox
    IoSandbox::set_process_default(&mod_foo);
    let from_thread = std::thread::spawn(|| Io.read_bytes("levels/level1").map(|bytes| text(&bytes))).join().unwrap()?;
    println!("[thread]   {}", from_thread);
    IoSandbox::set_process_default(&IoSandbox::global());

    // 5) The usual sandbox of a game: the `data` folder next to the exe
    println!("[data]     {} (the root of `IoSandbox::data()`)", Io::path_data()?.display());

    // A sandbox is always valid, even if it points to nothing: then its operations fail.
    let _guard = IoSandbox::new("_tmp/sandbox/missing").enter();
    println!("[nothing]  {:?}", Io.read_bytes("level1").unwrap_err().kind());
    Ok(())
}

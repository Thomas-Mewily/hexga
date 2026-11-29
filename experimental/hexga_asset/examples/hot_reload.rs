//! Hot reload: load the assets again from the file system, ex: after their file was edited in a text editor.
//!
//! Can be done for one asset (`Asset`), all the assets of a type (`AssetsOfType<T, FS>`),
//! or all the assets of all types (`Assets`).
//!
//! Run with `cargo run -p hexga_asset --example hot_reload`
use hexga_asset::prelude::*;
use hexga_utils::dirty::prelude::*;
use hexga_io::prelude::*;

const GREETING: &str = "_tmp/hot_reload/greeting.txt";
const FAREWELL: &str = "_tmp/hot_reload/farewell.txt";

fn main() {
    let _ = Fs.remove_at("_tmp/hot_reload");
    let mut greeting = Asset::<String>::load_or_create(GREETING, || "hello".to_owned());
    let mut farewell = Asset::<String>::load_or_create(FAREWELL, || "bye".to_owned());
    println!("[start]  {} / {}", *greeting.value(), *farewell.value());

    // The file is edited by something else: the asset is not updated until it is reloaded.
    Fs.write_bytes_at(GREETING, b"hi").unwrap();
    println!("[edit]   {} / {} (not reloaded yet)", *greeting.value(), *farewell.value());

    // 1) One asset
    greeting.hot_reload();
    println!("[asset]  {} / {}", *greeting.value(), *farewell.value());
    assert_eq!(*greeting.value(), "hi");

    // 2) All the assets of one type
    Fs.write_bytes_at(GREETING, b"hey").unwrap();
    Fs.write_bytes_at(FAREWELL, b"see you").unwrap();
    Assets::of::<String>().hot_reload();
    println!("[type]   {} / {}", *greeting.value(), *farewell.value());
    assert_eq!(*farewell.value(), "see you");

    // 3) All the assets of all types
    Fs.write_bytes_at(FAREWELL, b"goodbye").unwrap();
    if let Err(errors) = Assets.try_hot_reload() {
        println!("{} assets failed to reload", errors.len());
    }
    println!("[all]    {} / {}", *greeting.value(), *farewell.value());
    assert_eq!(*farewell.value(), "goodbye");

    // 4) Unsaved changes are discarded.
    //    The reloaded asset is not dirty, so it won't overwrite the file when dropped.
    greeting.value_mut().push_str(" (unsaved)");
    greeting.hot_reload();
    println!("[unsave] {} (dirty: {})", *greeting.value(), greeting.is_dirty());
    assert_eq!(*greeting.value(), "hey");

    // 5) If the file can't be loaded, the asset keeps its current value.
    Fs.remove_at(FAREWELL).unwrap();
    match farewell.try_hot_reload() {
        Ok(()) => unreachable!(),
        Err(e) => println!("[error]  {} (kept), error: {:?}", *farewell.value(), e),
    }
}

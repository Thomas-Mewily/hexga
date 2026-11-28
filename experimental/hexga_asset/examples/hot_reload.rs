//! Hot reload: load the assets again from the file system, ex: after their file was edited in a text editor.
//!
//! Can be done for one asset (`AssetIn`), all the assets of a type (`AssetsOfTypeIn<T, FS>`),
//! or all the assets of all types (`Assets`).
//!
//! Run with `cargo run -p hexga_asset --example hot_reload`
use hexga_asset::prelude::*;
use hexga_utils::dirty::prelude::*;
use std::fs;

const GREETING: &str = "_tmp/hot_reload/greeting.txt";
const FAREWELL: &str = "_tmp/hot_reload/farewell.txt";

fn main() {
    let _ = fs::remove_dir_all("_tmp/hot_reload");
    let mut greeting = AssetGlobal::load_or_create(GREETING, || "hello".to_owned());
    let mut farewell = AssetGlobal::load_or_create(FAREWELL, || "bye".to_owned());
    println!("[start]  {} / {}", *greeting.value(), *farewell.value());

    // The file is edited by something else: the asset is not updated until it is reloaded.
    fs::write(GREETING, "hi").unwrap();
    println!("[edit]   {} / {} (not reloaded yet)", *greeting.value(), *farewell.value());

    // 1) One asset
    greeting.hot_reload();
    println!("[asset]  {} / {}", *greeting.value(), *farewell.value());
    assert_eq!(*greeting.value(), "hi");

    // 2) All the assets of one type
    fs::write(GREETING, "hey").unwrap();
    fs::write(FAREWELL, "see you").unwrap();
    Assets::of::<String>().hot_reload();
    println!("[type]   {} / {}", *greeting.value(), *farewell.value());
    assert_eq!(*farewell.value(), "see you");

    // 3) All the assets of all types
    fs::write(FAREWELL, "goodbye").unwrap();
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

    // 5) If the file can't be loaded, the asset keeps its value.
    fs::remove_file(FAREWELL).unwrap();
    match farewell.try_hot_reload() {
        Ok(()) => unreachable!(),
        Err(e) => println!("[error]  {} (kept), error: {:?}", *farewell.value(), e),
    }
}

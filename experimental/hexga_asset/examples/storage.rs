//! How to change the persistence (storage) of assets.
//!
//! The storage is configured per asset type and file system,
//! i.e. per `AssetManagerIn<T, FS>`, not per individual asset:
//!
//! - `AssetStorage::ReferenceCounted` (default): the asset is unloaded as soon as nobody holds it.
//! - `AssetStorage::Persistant`: the asset stays loaded in the manager even if nobody holds it.
//!
//! Run with `cargo run -p hexga_asset --example storage`
use hexga_asset::prelude::*;

/// The manager for every `String` asset loaded through the global file system.
type TextManager = AssetManagerGlobal<String>;

fn loaded() -> usize {
    TextManager::assets().len()
}

fn main() {
    // 1) Default storage: ReferenceCounted
    assert_eq!(TextManager::default_storage(), AssetStorage::ReferenceCounted);
    {
        let hello = AssetGlobal::load_or_create("_tmp/storage/hello.txt", || "hello".to_owned());
        println!("[rc]   while used : {} loaded, value = {}", loaded(), hello);
        assert_eq!(loaded(), 1);
    }
    // `hello` was dropped: the manager only had a weak ref, so the asset is unloaded.
    println!("[rc]   after drop : {} loaded", loaded());
    assert_eq!(loaded(), 0);

    // 2) Switch to Persistant: the manager now keeps a strong ref to each asset.
    TextManager::set_default_storage(AssetStorage::Persistant);
    {
        let _hello = AssetGlobal::load_or_create("_tmp/storage/hello.txt", || "hello".to_owned());
        let _world = AssetGlobal::load_or_create("_tmp/storage/world.txt", || "world".to_owned());
    }
    // Both handles were dropped, but the assets are still in memory.
    println!("[pers] after drop : {} loaded", loaded());
    assert_eq!(loaded(), 2);

    // Loading again returns the same in-memory instance, without reading the file again.
    let mut hello = AssetGlobal::<String>::load("_tmp/storage/hello.txt").unwrap();
    hello.value_mut().push_str(" (edited)");

    // 3) Switch back to ReferenceCounted: existing assets are converted to weak refs.
    //    Assets that nobody holds are unloaded right away (and saved if dirty).
    TextManager::set_default_storage(AssetStorage::ReferenceCounted);
    println!("[rc]   after switch: {} loaded (only `hello`, which we still hold)", loaded());
    assert_eq!(loaded(), 1);

    drop(hello); // unloaded + saved to disk, because it is dirty
    assert_eq!(loaded(), 0);

    let hello = AssetGlobal::<String>::load("_tmp/storage/hello.txt").unwrap();
    println!("[rc]   reloaded   : {}", hello);
}

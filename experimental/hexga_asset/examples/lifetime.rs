//! How to change the lifetime of assets (how long they stay in memory).
//!
//! - `AssetLifetime::ReferenceCounted` (default): the asset is unloaded as soon as nobody holds it.
//! - `AssetLifetime::Persistent`: the asset stays loaded in the manager even if nobody holds it.
//!
//! An asset get the default lifetime of its type (`AssetsOfType::default_lifetime`) when it is loaded.
//! Then its lifetime can be changed with `Asset::set_lifetime`.
//!
//! Run with `cargo run -p hexga_asset --example lifetime`
use hexga_asset::prelude::*;
use hexga_io::prelude::*;

fn loaded() -> usize {
    Assets::of::<String>().assets().len()
}

fn main() {
    let _ = Fs.remove_at("_tmp/lifetime");
    let texts = Assets::of::<String>();

    // 1) Default lifetime: ReferenceCounted
    assert_eq!(texts.default_lifetime(), AssetLifetime::ReferenceCounted);
    {
        let hello = Asset::<String>::load_or_create("_tmp/lifetime/hello.txt", || "hello".to_owned());
        println!("[rc]    while used  : {} loaded, value = {}", loaded(), hello);
        assert_eq!(loaded(), 1);
    }
    // `hello` was dropped: the manager only had a weak ref, so the asset is unloaded.
    println!("[rc]    after drop  : {} loaded", loaded());
    assert_eq!(loaded(), 0);

    // 2) Default lifetime Persistent: the manager keeps a strong ref to the assets loaded from now.
    texts.set_default_lifetime(AssetLifetime::Persistent);
    {
        let _hello = Asset::<String>::load_or_create("_tmp/lifetime/hello.txt", || "hello".to_owned());
        let _world = Asset::<String>::load_or_create("_tmp/lifetime/world.txt", || "world".to_owned());
    }
    // Both handles were dropped, but the assets are still in memory.
    println!("[pers]  after drop  : {} loaded", loaded());
    assert_eq!(loaded(), 2);

    // 3) The default lifetime is only used when an asset is loaded:
    //    switching it back doesn't change the loaded assets.
    texts.set_default_lifetime(AssetLifetime::ReferenceCounted);
    println!("[rc]    after switch: {} loaded (still `hello` and `world`)", loaded());
    assert_eq!(loaded(), 2);

    // 4) Change the lifetime of a loaded asset.
    //    Loading again returns the same in-memory instance, without reading the file again.
    let mut hello = Asset::<String>::load("_tmp/lifetime/hello.txt").unwrap();
    hello.value_mut().push_str(" (edited)");
    hello.set_lifetime(AssetLifetime::ReferenceCounted);
    drop(hello); // unloaded + saved to disk, because it is dirty
    println!("[asset] after drop  : {} loaded (only `world`)", loaded());
    assert_eq!(loaded(), 1);

    let mut world = Asset::<String>::load("_tmp/lifetime/world.txt").unwrap();
    println!("[asset] world       : {:?}", world.lifetime());
    world.set_lifetime(AssetLifetime::ReferenceCounted);
    drop(world);
    assert_eq!(loaded(), 0);

    let hello = Asset::<String>::load("_tmp/lifetime/hello.txt").unwrap();
    println!("[rc]    reloaded    : {}", hello);
}

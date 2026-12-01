🚧 **Warning: Experimental Crate!** 🚧

This crate is currently in **beta** and **experimental**.
It is subject to **breaking changes** in future releases.
Use it at your own risk, and keep in mind that the API may change in future versions.

## HexGa Singleton

Singleton types that expose the same methods (`get`, `get_mut`, `try_get`, `try_get_mut`...) through the
`Guarded` and `GuardedMut` traits of `hexga_guard`, regardless of how they are initialized and guarded:

| Initialization       | Multi threaded (`RwLock`) | Multi threaded (`Mutex`) | Single threaded        |
|----------------------|---------------------------|--------------------------|------------------------|
| At compile time      | `SingletonRw`             | `SingletonMutex`         | `SingletonCell`        |
| Lazily from a fn     | `SingletonLazyRw`         | `SingletonLazyMutex`     | `SingletonLazyCell`    |
| Manually at runtime  | `SingletonOptionRw`       | `SingletonOptionMutex`   | `SingletonOptionCell`  |
| Once, read only      | `SingletonOnceRw`         |                          | `SingletonOnceCell`    |
| Lazily, read only    | `SingletonOnceLazyRw`     |                          | `SingletonOnceLazyCell`|

The single threaded singletons are backed by `SingleThreadCell`, a value that can only be accessed by the first thread that uses it.

`singleton_zst!` declares a zero sized singleton: a unit struct used as a value (`Input.is_pressed(...)`) to reach a state stored somewhere else,
with the basic traits derived. Like a tiny module, anyone can extend it with their own trait.

They are also available through `hexga_core::singleton`.

## Main Hexga crate

Check `hexga` : <https://crates.io/crates/hexga> if you are interested in a quick start, it regroup multiple hexga crates.
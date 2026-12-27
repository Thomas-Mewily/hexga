
> [!IMPORTANT]  
> This was 99.99% written by an LLM


# Human part

Prefer trait impl over self impl.
Trait are good to factorize behavior for multiple type, while also allowing generic impl.

# LLM:

# Hexga Skills

How the Hexga workspace is designed, and why.

This file lists the philosophy, the architecture, the patterns and the decisions used in this repository.
Each one comes with an example, the reason it was chosen, and its pros, cons and limits.
Read it before adding a crate, a trait or a type, so that new code looks like it was always there.

## How to read this file

- Every pattern uses the same template: **What** it is, an **Example**, **Why** it was chosen, **Pros**, and **Cons / limits**.
  The "why" is the most important part: a rule without its reason gets broken, or gets applied where it doesn't fit.
- The examples are simplified to fit on a screen. Follow the links for the real code.
- `crates/` holds the main crates. `experimental/` holds crates that "can be deleted or replaced at any time".
  Everything is version `0.0.x-beta`: breaking changes are allowed.
- **Work in progress (December 2026):** `hexga_spatial` (the `ISpatial` trait, the infinite grid storages) and the `Insert` trait
  of `hexga_core` are being reworked. This file describes the committed design, and only names the direction of the rework.

## Small glossary

| Word | Meaning |
|---|---|
| ZST | Zero-sized type: a struct with no data (`struct Draw;`). It costs nothing in memory. |
| Marker | A ZST used as a generic parameter to choose a behaviour (`GridOf<.., F = FmtGrid>`). |
| Blanket impl | `impl<T: A> B for T {}`: every type that has `A` automatically gets `B`. |
| GAT | Generic associated type: `type Ref<'a>` or `type WithType<R>` inside a trait. |
| Guard | A value that gives access to data while it is alive (`MutexGuard`, `Ref`), and does something when dropped. |
| Orphan rule | Rust forbids implementing a foreign trait for a foreign type. Crate `B` can't `impl Debug for A::Grid`. |
| Prelude | A module meant to be glob imported: `use hexga::prelude::*;`. |

## Contents

1. [Philosophy](#1-philosophy)
2. [Architecture](#2-architecture)
3. [Naming conventions](#3-naming-conventions)
4. [Trait patterns](#4-trait-patterns)
5. [Type patterns](#5-type-patterns)
6. [Global state and context](#6-global-state-and-context)
7. [Data, files and serialization](#7-data-files-and-serialization)
8. [Errors, panics and unsafe code](#8-errors-panics-and-unsafe-code)
9. [Portability](#9-portability)
10. [App and engine (experimental)](#10-app-and-engine-experimental)
11. [Docs, tests and process](#11-docs-tests-and-process)
12. [Limits of the whole design](#12-limits-of-the-whole-design)
13. [Checklist: adding code the Hexga way](#13-checklist-adding-code-the-hexga-way)

---

## 1. Philosophy

These ideas explain most of the code.

1. **Traits first.** A behaviour is a small trait. Types implement it. Functions are generic over it.
   *Why:* "Highly Extensible" is in the name ([README](README.md): "HexGa is heavily trait-based").
   A user type that implements a few traits gets the whole API, and generic code works with types that don't exist yet.

2. **The same verbs everywhere.** `get`, `try_get`, `get_or_panic`, `len`, `map`, `save`, `load`... mean the same thing
   on a `Vec`, a `Grid`, a `Mutex<Vec<_>>`, a singleton or an `Asset`.
   *Why:* you learn the API once, and you can swap a container without rewriting the code that uses it.

3. **Customization costs nothing.** Choices (memory layout, formatting, encoding, storage, compression, overflow, precision)
   are generic parameters, often ZST markers, resolved at compile time.
   *Why:* a game library must stay fast, and a customization that is free is a customization that people actually use.

4. **A strategy changes the speed, never the result.** Two storages, two compressions or two accelerations
   of the same data behave the same way and are saved the same way.
   *Why:* you can tune performance later without breaking the game logic or the save files.

5. **Save the meaning, not the implementation.** Saved data is canonical: no cache, no policy, no memory layout.
   *Why:* save files survive refactors, and the internals stay free to change.

6. **Fail softly, panic only by name.** Normal methods return `Option` or `Result`. Panicking ones end with `_or_panic`.
   Unchecked ones are `unsafe` and end with `_unchecked`.
   *Why:* a missing file must not crash a game, and a reader sees every possible panic in a method name.

7. **Portable by default.** The same code runs natively and in the browser (WebAssembly). Low crates are `no_std` when it costs little.
   *Why:* games ship on the web, and small crates can be reused on small targets.

8. **Small crates, one front door.** Each crate does one thing. The `hexga` crate re-exports them behind one prelude.
   *Why:* you can take one piece (`hexga_generational`), or everything with `use hexga::prelude::*;`.

9. **A small public surface.** Internals stay `pub(crate)`. Code in another crate goes through the public API,
   even if it costs a little (for example an uncontended lock through the public guard API), instead of making internals `pub`.
   *Why:* every public item is a promise that is hard to take back.

10. **Quality over writing speed.** The code is mostly hand-written, and rewritten from scratch when the design is wrong
    (see [llm_ai_disclamer.md](llm_ai_disclamer.md)). The beta status allows breaking changes.
    *Why:* long term maintenance and a pleasant API matter more than shipping fast.

11. **Think in writing.** Open design questions are written down with options, pros, cons and a status
    (open, decided, postponed) before being coded. See [markdown/core idea/](markdown/core%20idea/).
    *Why:* a decision is easier to revisit when its reasons are on paper.

---

## 2. Architecture

### 2.1 Repository layout

| Folder | What it holds | Why |
|---|---|---|
| `crates/` | The main crates, meant to be published. | The code that should become stable lives in one place. |
| `experimental/` | Crates that may be deleted or rewritten: I/O, encoding, assets, image, window, GPU, engine. | Try ideas without promising anything. |
| `tmp/` | Small test crates, part of the workspace. | Use the real crates from the outside, like a user would. |
| `old/` | Previous attempts (old engine, event loop, wgpu...), outside of the workspace. | Keep the ideas of a rewrite without compiling them. |
| `markdown/` | Notes: conventions, design questions, to-do. | Design thinking lives next to the code. |
| `share_crate/` | Publish script and crates.io name reservation. | Publish the whole workspace in one command. |

### 2.2 Crate layers

A crate only depends on crates of its own layer or below. Nothing points up.

```text
 multimedia (experimental)   hexga_engine (+ hexga_engine_macro)
                             ├── hexga_event_loop   (winit: window, input, clipboard)
                             └── hexga_graphics ── hexga_wgpu   (wgpu)
                                 └── hexga_draw   (no rendering api: Drawable, Drawer)

 front door                  hexga   (re-exports everything below, one prelude)

 domain                      hexga_image   hexga_asset   hexga_spatial
                             hexga_encoding   hexga_io   hexga_compress
                             hexga_math (+derive)   hexga_generational   hexga_array_vec
                             hexga_bit_set   hexga_bit_flags   hexga_utils   hexga_async

 core                        hexga_core   (std facade, collection traits, shared vocabulary)

 building blocks             hexga_singleton   hexga_guard   hexga_log   hexga_bit (+derive)
                             hexga_number   hexga_array   hexga_time

 foundation (no deps)        hexga_map_on   hexga_typedef   hexga_core_utils   hexga_event   hexga_ansi_color
```

**Why.** Low crates compile fast, can be used alone, and can be `no_std`. The direction of the arrows makes the cost of
a dependency visible, and it avoids cycles.

**Cons / limits.**
- Some crates of `crates/` depend on experimental ones: `hexga_spatial` needs `hexga_encoding`, and `hexga` re-exports
  `hexga_io`, `hexga_encoding`, `hexga_asset`, `hexga_image` and `hexga_arena`. The "stable" side is only as stable as these.
- Some heavy dependencies are not optional: `rayon` in `hexga_math` and `hexga_spatial`, the `image` codecs in `hexga_image`
  (pulled by `hexga`).

### 2.3 Crate map

| Crate | Role |
|---|---|
| `hexga_map_on` | `map_on!` X-macros: apply a macro to every number type, operator or tuple size. |
| `hexga_typedef` | `int`, `uint`, `float`, `coef`, whose size is chosen by feature flags. |
| `hexga_core_utils` | Tiny `no_std` items: `Identity`, `DoubleDeref`, `Scope` traits, `Enable`, `Never`. |
| `hexga_guard` | One interface for `Mutex`, `RwLock`, `RefCell`: `Guarded`, `GuardedMut`, non-blocking variants, guard mapping. |
| `hexga_singleton` | Singleton types with the same methods whatever their lock and initialization, `singleton_zst!`. |
| `hexga_log` | Lazy logging, filters by target, scoped prefixes, output to the terminal or the browser console. |
| `hexga_bit` (+derive) | Byte casting traits (`Pod`, `BitZero`...). Its README calls it a poor wrapper around `bytemuck`, and says to use `bytemuck` instead. |
| `hexga_array` | Traits for "fixed size array like" types (`Array`, `ArrayWithSize`, `ArrayWithType`). |
| `hexga_number` | Number trait hierarchy, constants (`Zero`, `One`, `Half`...), casts, and the `Map*` traits. |
| `hexga_time` | `Time` (an instant or a duration), `90.secs()`, the `Update` trait. |
| `hexga_core` | std facade, collection traits, allocation, wrappers, interning, preludes. |
| `hexga_math` (+derive) | `Vector`, `Rectangle`, `Matrix`, `Angle`, easing, time integration, bijections. |
| `hexga_generational` | `GenVec` / `GenID`: a generational arena, with maps and sets. |
| `hexga_array_vec` | A fixed capacity vector (based on `arrayvec`). |
| `hexga_bit_set`, `hexga_bit_flags` | Bit sets, and `#[bit_index]` to turn an enum into a flags type. |
| `hexga_compress` | Serde strategies for a slice: plain, or a palette of unique values plus indices. |
| `hexga_spatial` | `Grid`, `InfiniteGrid`, `SpatialRect`, `Spatial`, and their common trait `ISpatial`. |
| `hexga_utils` | A grab-bag waiting to be split: `Dirty`, `NonEmptyStack`, `NonEmptyVec`, lazy values, buttons, stable map and set. |
| `hexga_event`, `hexga_async` | `EventHandler<E>`; `AsyncSpawn` (smol natively, wasm-bindgen-futures on the web). |
| `hexga` | The umbrella crate and its prelude. |
| `hexga_io` | File systems: disk, memory, sandbox, traced, and the current one of the thread (`Fs`). |
| `hexga_encoding` (+derive) | `Save` / `Load` chosen by file extension, serde formats, data URLs. |
| `hexga_asset` | `Asset<T>`: a shared value loaded from a file, with hot reload and auto save. |
| `hexga_image` | Colors, `Image` (a grid with other markers), animations, gif. |
| `hexga_arena`, `hexga_action` | Arena allocators; undo / redo actions (a commented draft). |
| `hexga_event_loop` | A `winit` wrapper: window, input, clipboard, app runner. Knows nothing about graphics. |
| `hexga_wgpu`, `hexga_graphics` | `wgpu` behind a singleton, and a rendering layer on top of it. |
| `hexga_draw` | `Drawable<D>` (what can be drawn) and `Drawer` (what draws it, with its own texture, shader, mesh and font types), and the shapes. No rendering api: `hexga_graphics` is one. |
| `hexga_ui` | The user interface, without any rendering api. Re-exports the units that depend on the screen (`UiFloat`, `UiVec`, `UiRect`, `UiResolution`, `GetUiResolution`), defined in `hexga_draw`. |
| `hexga_engine` (+macro) | Glue: `Draw`, `Input`, `#[hexga_engine::main]`. "Definitely not usable right now." |

### 2.4 `hexga_core`: a std facade and a shared vocabulary

**What.** `hexga_core` re-exports the std modules from `std`, or from `core` / `alloc` when the `std` feature is off,
so `hexga_core::fmt`, `hexga_core::vec::Vec` or `hexga_core::collections` always exist.
It also holds the traits that every crate shares: collections, guards, wrappers, shared pointers, allocation, `Has`, `Builder`...

```rust
// crates/hexga_core/src/lib.rs (simplified)
macro_rules! re_export_item_from_std_or_alloc {
    ($($segments:ident)::+) => {
        #[cfg(feature = "std")]      pub use std::$($segments)::+;
        #[cfg(not(feature = "std"))] pub use ::alloc::$($segments)::+;
    };
}
re_export_mod_from_std_or_core!(any, array, fmt, mem, ops, slice, str, borrow /* ... */);
re_export_mod_from_std_or_alloc!(vec, string);
```

**Why.** One import line for users. The crates don't each reinvent `len()` or `get()`. Turning `std` off doesn't change the paths.

**Pros.**
- Every crate speaks the same language (`Get`, `Length`, `Capacity`...).
- `no_std` support at the bottom of the graph for free.

**Cons / limits.**
- `hexga_core` is big (about 9 500 lines) and its prelude is huge: risk of a "god crate", and of name clashes.
- The README asks Rust Analyzer users to raise `termSearch.fuel` for good completions: a sign of how many traits are in scope.

### 2.5 Modules: `prelude`, `traits`, `utils`

**What.** Every crate and most modules follow [markdown/coding_convention.md](markdown/coding_convention.md):

- `prelude`: the frequently used types, traits and macros. It always re-exports `traits`.
- `traits`: only traits (and proc macros). `use x::traits::*` brings the methods in scope without adding type names.
- `utils`: things that may move. Use the prelude for a stable path.
- `hexga_prelude`, `hexga_traits`, `std_prelude`: `#[doc(hidden)]` pieces that build the public prelude.

```rust
pub mod prelude {
    pub use super::traits::*;
    pub use super::{Grid, Grid2, grid::prelude::*};
}
pub mod traits {
    pub use super::{IGrid, ISpatial};
}
```

Each crate also starts with `#![doc = include_str!("../README.md")]`: the README *is* the crate documentation.

**Why.** Extension trait methods only work when the trait is in scope. A `traits` module gives the methods
without polluting the user's namespace with type names that could clash with their own.
Preludes compose: a parent prelude is a list of child preludes.

**Pros.** One line to import a crate. A predictable layout in every crate. The README and the docs can't diverge.

**Cons / limits.**
- Glob re-exports everywhere: it is hard to know where a name comes from, and clashes happen
  (`hexga` imports `str` explicitly because a module and a type are both named `str`).
- Some `#[allow(ambiguous_glob_reexports)]` / `hidden_glob_reexports` are needed.
- The `prelude` / `traits` split is still in progress (an `@TODO` in the convention file).

### 2.6 Feature flags

| Flag | Meaning |
|---|---|
| `serde`, `serde_rc` | Optional serialization, forwarded down the whole graph. |
| `std` | Off: `no_std` for the low crates. |
| `int_are_{8,16,32,64,size}_bits`, `float_are_{32,64,size}_bits` | What `int`, `uint` and `float` mean (see [5.11](#511-precision-chosen-by-feature-flags)). |
| `log_env` | `env_logger` natively, the browser console on the web. |
| `gpu_backend_*`, `gpu_wgsl`, `gpu_strict_asserts` | Forwarded to `wgpu`. |
| `feature_mapped_lock_guards` | Opt-in nightly feature, to map lock guards. |
| `io_no_resolve` (asset) | Don't add missing file extensions by default. |

**The forwarding pattern.** Each crate declares the flags again and forwards them to its hexga dependencies:

```toml
# crates/hexga/Cargo.toml
int_are_32_bits = ["hexga_math/int_are_32_bits", "hexga_spatial/int_are_32_bits", "hexga_image/int_are_32_bits", ...]
serde = ["dep:serde", "hexga_generational/serde", "hexga_math/serde", "hexga_spatial/serde", ...]
```

**Why.** One switch at the top (`hexga`, `hexga_engine`) configures the whole tree.

**Cons / limits.** A lot of copy-paste in the `Cargo.toml` files, and it is easy to forget one forward.
Mutually exclusive flags fight how Cargo merges features (see [5.11](#511-precision-chosen-by-feature-flags)).

### 2.7 Build and tooling decisions

| Decision | Why |
|---|---|
| `[profile.dev] debug = "line-tables-only"`, and no debug info for dependencies | Smaller files and faster links. Backtraces keep their line numbers. |
| `rust-lld` as the linker on Windows MSVC ([.cargo/config.toml](.cargo/config.toml)) | Much faster than `link.exe`, mostly for incremental rebuilds. |
| `[registry] global-min-publish-age = "7 days"` | Only use crate versions published at least a week ago: time for a malicious release to be found and yanked. |
| A `wasm-dev` profile with full debug info | Debugging in the browser needs it. |
| `edition = "2024"`, `resolver = "3"` | The newest edition. Resolver 3 is its default: it prefers dependency versions that support your Rust version. |
| rustfmt: `max_width = 160`, braces on the next line, short functions on one line ([.rustfmt.toml](.rustfmt.toml)) | A wide screen, and an Allman brace style the author prefers. |
| `cargo publish --workspace` with `--exclude` for the test crates, crate names reserved under `hexga_` | Publish everything at once, and keep the namespace. |

**Cons / limits.** Several rustfmt options of `.rustfmt.toml` (`brace_style`, `control_brace_style`, `fn_single_line`,
`match_arm_blocks`) only work with a nightly rustfmt. With a stable rustfmt they are ignored, which is why the code
currently has both brace styles.

---

## 3. Naming conventions

| Convention | Example | Why |
|---|---|---|
| `XxxOf<..>` is the fully generic type. Short aliases fix the common parameters. | `AngleOf<P>` → `Angle`; `GridOf<T, Idx, N, B, F, S, A>` → `Grid<T, N>` → `Grid2<T>` | Beginners see a short name. Experts can reach every parameter. |
| Dimension and scalar suffixes | `Vec2`, `Vec3i`, `Vec2u`, `Vec2b`, `Rect2i`, `Grid3`, `Spatial2i` | Short and predictable, like GLSL or glam. |
| Lower-case constructors | `vec2(1., 2.)`, `vec2i(3, 4)`, `rect2i(0, 0, 2, 2)`, `vector3(..)` | Reads like math. |
| Lower-case scalar typedefs | `int`, `uint`, `float`, `coef` | They behave like primitives. `coef` says "usually between 0 and 1". |
| Four flavours of an operation | `try_get`, `get`, `get_or_panic`, `get_unchecked` | The name says the cost and the risk (see [4.4](#44-one-operation-four-flavours)). |
| `_at` versus plain, for paths | `read_bytes_at("notes.txt")` vs `read_bytes("notes")` | `_at` uses the path as it is. The plain one resolves it first (adds the missing extension). |
| `dyn_` prefix, `#[doc(hidden)]` | `dyn_read_file_at` | Plumbing for trait objects, not for users (see [4.10](#410-split-dyn-compatible-and-ergonomic-traits)). |
| `with_xxx` returns a changed copy | `with_serde::<S2>()`, `with_exit_shortcut(..)`, `with_speed(..)` | Builder style, chainable. |
| `Is*` / `Set*` / `*Ext` traits | `IsDirty`, `SetDirty`, `SetEnableExt` | Read, write, and free extra methods. |
| `I` prefix for big interface traits | `IGrid`, `ISpatial` | Marks "the main interface of a family". |
| Typed by default, untyped is explicit | `GenID<T>` vs `UntypedGenID` | Mixing IDs of different types must be a visible choice. |
| One name per storage | `GenVec`, `GenView<'a, T>`, `GenViewMut<'a, T>`, `GenArrayVec<T, N>` | The same type over owned, borrowed or fixed storage (see [5.9](#59-generic-over-the-storage-and-the-allocator)). |
| Serde enums are `snake_case` | `#[serde(rename_all = "snake_case")]` | Save files look the same for every type, and variants match the field naming. |
| Comment markers | `#stabilized`, `#proper_error`, `Todo` | Searchable places to update later (see [11](#11-docs-tests-and-process)). |

---

## 4. Trait patterns

### 4.1 Trait aliases with a blanket impl

**What.** A trait without methods, plus one blanket impl, gives a name to a list of bounds. The `trait_marker!` macro writes both.

```rust
trait_marker!(
    /// +, -, 0
    pub trait Additive: Sized + Copy + Add<Output = Self> + AddAssign + Sub<Output = Self> + SubAssign + Sum + Zero
);
// expands to:
pub trait Additive: Sized + Copy + Add<Output = Self> /* ... */ {}
impl<T> Additive for T where T: Sized + Copy + Add<Output = Self> /* ... */ {}

fn total<T: Additive>(values: &[T]) -> T { values.iter().copied().sum() }
```

The numbers form a hierarchy built this way: `Additive` → `Arithmetic` → `Numeric` → `Number`, then `Primitive`, `Integer`, `Float`...
Other aliases: `Async`, `BitArithmetic`, `GenerationalIndex`, `InfiniteGridIdx`, `DirtyFlags`.

**Why.** Without a name, bounds like `Add<Output = Self> + AddAssign + Sub<Output = Self> + ...` would be copied
into hundreds of `where` clauses. A name makes them short and says the intent (`T: Number`).
Rust has no stable trait aliases, and this is the usual workaround.

**Pros.**
- Short bounds, and one place to change them.
- Automatic: a user number type is a `Number` as soon as it has the operators.

**Cons / limits.**
- An alias is only as strict as its bounds. For example `IntegerUnsigned` is currently just `Integer`, so user defined type that support inner bound also satisfies it.
  Rust has no negative bounds, so "unsigned" or "not a float" can't be expressed this way.
- Error messages show the whole expanded list of bounds.

**Where.** [hexga_core/src/macros.rs](crates/hexga_core/src/macros.rs), [hexga_number/src/arithmetic/traits.rs](crates/hexga_number/src/arithmetic/traits.rs)

### 4.2 Bounds that change with the build

**What.** The same alias trick, but the bound depends on a feature or on the target.

```rust
// crates/hexga_core/src/cfg.rs
#[cfg(feature = "serde")]      pub trait CfgSerialize: Serialize {}
#[cfg(not(feature = "serde"))] pub trait CfgSerialize {}
// + a blanket impl in both cases

pub trait Save: CfgSerialize { /* ... */ }   // compiles with or without serde

// crates/hexga_core/src/asynchrone.rs
// native, or wasm with atomics:  pub trait WasmSend: Send {}
// wasm without atomics:          pub trait WasmSend {}
pub trait Async: WasmSend + WasmSync + 'static {}
```

**Why.** Write each item once, instead of duplicating it with `#[cfg]`. On the web, many types (handles to JavaScript objects)
are not `Send`, and WebAssembly without threads doesn't need `Send` anyway.

**Pros.** One code path. No `#[cfg]` spread over signatures.

**Cons / limits.** A crate can compile with `serde` off and fail with it on, or compile natively and fail on the web.
Both configurations must be checked. The trait name hides that the bound changes.

### 4.3 A small core trait plus a free extension trait

**What.** A trait with the one or two required methods, and an `...Ext` trait with the convenience methods,
implemented for every type by a blanket impl.

```rust
pub trait SetEnable { fn set_enable(&mut self, enable: bool); }   // implement this

pub trait SetEnableExt: SetEnable {                                // get these for free
    fn enable(&mut self)  { self.set_enable(true); }
    fn disable(&mut self) { self.set_enable(false); }
}
impl<T: SetEnable + ?Sized> SetEnableExt for T {}
```

Other examples: `Logger` + `LoggableExt` (`error()`, `warn()`...), `Save` + `SaveExtension` + `SaveGlobal`,
`Load` + `LoadExtension`, `DefaultExt::is_default()`.

**Why.** Implementing a trait stays cheap, users still get a rich API, and the helpers behave the same for every type.

**Pros.** Easy to implement. A helper added later reaches every type at once.

**Cons / limits.** Two traits to import (the `traits` modules hide this). The docs are split in two places.
One type can't override a helper to make it faster.

### 4.4 One operation, four flavours

**What.** Every collection operation `foo` exists in up to four forms:

| Method | Returns | Use it when |
|---|---|---|
| `try_foo(..)` | `Result<O, E>` | You want to know why it failed. |
| `foo(..)` | `Option<O>`, or `bool` | Failure is a normal case. |
| `foo_or_panic(..)` | `O` | A failure is a bug. |
| `unsafe foo_unchecked(..)` | `O` | A hot loop, where you already checked. |

```rust
use hexga_core::prelude::*;

let v = vec![10, 20, 30];
assert_eq!(v.get(1), Some(&20));
assert!(v.try_get(9).is_err());          // Err(IndexOutOfBounds { index: 9, bound: 0..3 })
assert_eq!(*v.get_or_panic(2), 30);       // panics with "invalid index", on purpose
```

The default `get_unchecked` of the `Get` trait calls `get(..).expect(..)`. A type only has to write `get`,
and overrides the `_unchecked` version when it can be faster: the default is safe, and speed is opt-in.

**Why.** The name tells the cost and the risk. In review, searching `_or_panic` finds every intended crash.
No `unwrap()` hides inside a plainly named method.

**Pros.**
- Predictable, and the same for `get`, `get_mut`, `replace`, `set`, `swap`, `get_many_mut`...
- `#[track_caller]` makes the panic point at the caller's line.

**Cons / limits.**
- Up to four times more methods: bigger docs, longer compile times.
- `_unchecked` is only fast if the type overrides it.
- `v[i]` still panics without a suffix, because `Index` is a std convention.

**Where.** [hexga_core/src/collections/get.rs](crates/hexga_core/src/collections/get.rs) (the convention is written at the top of the file).

### 4.5 Return a guard, not a reference

**What.** Collection traits return an associated reference type, `Ref<'a>: Deref<Target = Output>`, declared with a GAT,
instead of a plain `&T`.

```rust
pub trait CollectionIndex<Idx> {
    type Output: ?Sized;
    type Ref<'a>: Deref<Target = Self::Output> where Self: 'a, Self::Output: 'a;
}
pub trait Get<Idx>: CollectionIndex<Idx> {
    fn get<'a>(&'a self, index: Idx) -> Option<Self::Ref<'a>> where Self::Output: 'a;
}

// Vec<T>:         Ref<'a> = &'a T                   (zero cost)
// BinaryHeap<T>:  RefMut<'a> = PeekMut<'a, T>       (re-sorts the heap when dropped)
// OsStr, Path:    Ref<'a> = Identity<char>          (a computed value)
```

[examples/collection_guards.rs](crates/hexga_core/examples/collection_guards.rs) goes further: bytes stored inverted,
decoded when read, and encoded again when the guard is dropped.

**Why.** A plain `&T` can't come out of a `RefCell`, a `Mutex`, a `BinaryHeap`, compressed or encoded storage,
or a singleton. With a guard, the same traits (`Get`, `GetMut`, `First`, `Last`...) cover all of them.

**Pros.** One API for plain, locked, lazy and computed storage, at no cost for a `Vec`.

**Cons / limits.**
- GAT signatures are noisy (`where Self: 'a, Self::Output: 'a` everywhere).
- You often need a `*` to deref the guard.
- Mapping a write guard to a field needs a nightly feature (`feature_mapped_lock_guards`).

**Where.** [collections/collection.rs](crates/hexga_core/src/collections/collection.rs), [crates/hexga_guard](crates/hexga_guard/src/lib.rs)

### 4.6 Forward traits through wrappers

**What.** Macros (`forward_collection_read!`, `forward_collection_write!`, `forward_collection_inspect!`) implement the
collection traits for `MutexGuard`, `RwLockReadGuard` / `RwLockWriteGuard`, `Ref` / `RefMut`, `Mutex`, `RwLock`, `RefCell`,
`OnceLock`, `LazyLock`, `Rc<..>`, `Arc<..>` and every singleton type, by forwarding to the inner collection.

The rule: an operation that returns an owned value (`len`, `push`, `pop`) may take the lock by itself.
Indexed access and peeking need a guard first, so several operations run under one lock.

```rust
let mut shared = Arc::new(Mutex::new(vec![10, 20]));
Push::push(&mut shared, 30);                    // one operation: takes the lock by itself
{
    let mut entries = shared.lock().unwrap();   // several operations: take the lock once
    swap_and_read(&mut entries)?;               // generic code (`C: GetManyMut<usize>`) works on the guard
}
```

**Why.** Generic code works on a plain `Vec` and on shared state without change.
"One lock per compound operation" avoids another thread changing the data between two calls.

**Pros.** No hand-written impl per wrapper. Consistent behaviour.

**Cons / limits.** Macro-heavy: hard to read and to debug. Each new wrapper type needs a line.
A poisoned `Mutex` becomes a panic in forwarded calls (`expect("collection mutex is poisoned")`).

**Where.** [collections/forward.rs](crates/hexga_core/src/collections/forward.rs), [collections/forward/guarded.rs](crates/hexga_core/src/collections/forward/guarded.rs)

### 4.7 X-macros: `map_on!`

**What.** Apply a macro to a list of tokens: every number type, every operator, every tuple size.

```rust
map_on_number!(
    ($name:ident) => {
        impl Zero for $name { const ZERO: Self = 0 as Self; }
    }
);

// A macro calling map_on on itself: 144 `CastFrom` impls (12 x 12 number types) in a few lines.
macro_rules! impl_cast_into {
    ($src:ty, $dest:ty) => { impl CastFrom<$src> for $dest { fn cast_from(v: $src) -> $dest { v as $dest } } };
    ($dest:ty) => { map_on_number!(impl_cast_into, $dest); };
}
map_on_number!(impl_cast_into);
```

**Why.** Generics can't say "for each primitive type": std has no common trait for numbers, and `as` is not generic.
This is the C "X macro" technique, with Rust macros.

**Pros.** One place to edit, and no forgotten type. Reused everywhere: number traits, casts, `Pod` impls, fmt traits,
operators of unit types.

**Cons / limits.** The inline form only works where items are allowed (it expands to `const _: () = { macro_rules! ... }`),
not inside a function body. Macro errors are hard to read, and "go to definition" often stops at the macro.

**Where.** [crates/hexga_map_on](crates/hexga_map_on/README.md) (the README has a "Limitation" section).

### 4.8 Write it for one value, get it for every container

**What.** `Map`, `MapInto`, `MapZip` and `MapZipInto` describe "a container whose items can be transformed while it keeps its shape".
Blanket impls then lift scalar traits to every such container.

```rust
pub trait MapInto: Sized {
    type Item;
    type WithType<R>: MapInto<Item = R>;
    fn map_into<F, R>(self, f: F) -> Self::WithType<R> where F: FnMut(Self::Item) -> R;
}

// One blanket impl turns every element cast into a container cast:
impl<C1, C2> CastFrom<C2> for C1
where C1: MapInto, C2: MapInto<WithType<C1::Item> = Self>, C1::Item: CastFrom<C2::Item>,
{
    fn cast_from(value: C2) -> Self { value.map_into(C1::Item::cast_from) }
}

let b: Vec2 = vec2i(1, 2).cast_into();                          // arrays, vectors, colors, grids...
let max = grid.max(Grid2::new_uniform(vec2i(3, 2), 11));        // min, max, abs, clamp, lerp too
```

**Why.** A vector, a color, a rectangle, a grid and an array are all "shapes of numbers".
Write the scalar logic once, and every shape gets it, including user types that implement `MapInto`.

**Pros.**
- A huge API for little code.
- The same meaning everywhere: `cast_into` works like `as`, `cast_range_into` maps ranges (`255u8` → `1.0`).

**Cons / limits.**
- Coherence rules block some lifts without negative bounds: `[1, 2].degree()` is commented out in `angle.rs`, waiting for them.
- When shapes differ, `map_zip` silently keeps only their common part: the shortest length for a `Vec`,
  the intersection (the smallest size on each axis) for a grid. Nothing panics, but zipping two grids of different sizes
  by mistake quietly gives a smaller result instead of an error.
- Type inference often needs an annotation (`let b: Vec2 = ...`).

**Where.** [hexga_number/src/map.rs](crates/hexga_number/src/map.rs), [convert/cast.rs](crates/hexga_number/src/convert/cast.rs), [convert/cast_range.rs](crates/hexga_number/src/convert/cast_range.rs)

### 4.9 A group answers like one item

**What.** Behaviour traits are also implemented for `[T]`, `Option<T>` (where `None` means "disabled") and for groups:

```rust
impl<T: Update<P>, P: Clone> Update<P> for [T] {
    fn update(&mut self, dt: P) { for value in self.iter_mut() { value.update(dt.clone()); } }
}
impl<D, T: Drawable<D>> Drawable<D> for Option<T> { /* draws only if Some */ }

// hexga_asset: HotReload and AutoSave exist for one Asset<T>, for all AssetsOfType<T>, and for all Assets.
self.enemies.update(dt);
Assets.hot_reload();
```

**Why.** A scene is a list of things, and a group should understand the same verbs as an item (the Composite pattern).

**Pros.** One mental model at every scale. Less loop boilerplate.

**Cons / limits.** The order, and what happens when one item fails (stop, or continue), are hidden in each impl
and must be documented there.

### 4.10 Split dyn-compatible and ergonomic traits

**What.** A minimal trait that can become a trait object (`&self`, `&Path`, `dyn_` methods hidden from the docs),
plus a generic trait (`P: AsRef<Path>`, generic writers, `impl Iterator`) implemented for every type of the first one.

```rust
pub trait FileSystemDynRead {                 // implement this one, usable as `dyn`
    fn dyn_read_file_at(&self, path: &Path) -> IoResult<IoReadFile>;
    /* ... */
}
pub trait FileSystemRead: FileSystemDynRead { // call this one
    fn exist<P: AsRef<Path>>(&self, path: P) -> bool { /* ... */ }
    /* ... */
}
```

Other examples: `LoggableDyn` / `Loggable`, `CloneIn<dyn Trait>` to clone trait objects, `AnyAsync` to downcast,
`AssetDyn` for the type-erased asset manager.

**Why.** Generic methods are nice to call, but a trait with them can't be put in a `Box<dyn ..>`.
Trait objects are needed to swap a file system or a logger at runtime. The split gives both.

**Pros.** Runtime polymorphism where it is needed (tests, sandbox, tracing), static dispatch everywhere else.

**Cons / limits.** Two traits per concept, and implementers must know which one to implement.
The `dyn_` methods are public, just hidden.

### 4.11 Marker traits for promises

**What.** Traits with nothing to implement state properties that the type system can't check:
`CollectionPushStableKey` ("pushing doesn't invalidate the other keys"), `CollectionRemoveStableKey`, `CollectionBijective`,
`CloneHandle` ("cloning is cheap: it is a handle, like `Rc` or `Asset`").

```rust
fn remember_keys<C: CollectionStableKey>(collection: &mut C) { /* keys stay valid after insert/remove */ }
let fs = Fs.current().clone_handle();   // reads as "cheap clone"
```

**Why.** Generic code can require the property, instead of trusting the documentation.

**Pros.** Cheap, explicit, self-documenting.

**Cons / limits.** They are safe traits: nothing checks that the promise is true. Easy to forget for a new container.

---

## 5. Type patterns

### 5.1 `XxxOf`: one generic type, many friendly aliases

**What.** The real type has every parameter. Aliases fix the common ones.

```rust
pub struct GridOf<T, Idx, const N: usize, B = BijectionVectorToUsize, F = FmtGrid, S = SerdeGrid, A: Allocator = AllocGlobal> { /* ... */ }
pub type Grid<T, const N: usize> = GridOf<T, int, N>;
pub type Grid2<T> = Grid<T, 2>;

pub type Angle = AngleOf<float>;
pub type Spatial2i<T> = SpatialInt<T, 2>;
```

**Why.** Progressive disclosure: start with `Grid2<char>`, and reach `GridOf<..>` only when you need a custom layout or allocator.

**Pros.** Short names for the 95% case, full power for the rest.

**Cons / limits.** Error messages show the full type (`GridOf<T, i32, 2, BijectionVectorToUsize, FmtGrid, SerdeGrid, Global>`).
There are many aliases to learn.

### 5.2 ZST policy markers

**What.** A choice is a generic parameter with a default, filled by a ZST marker. The marker is never stored (`PhantomData`).

```rust
// An image is "just" a 2D grid with three other markers:
pub type ImageBaseOf<C, Idx = int, A = AllocGlobal> =
    GridOf<C, Idx, 2, RowMajorYDown /* layout */, FmtImage /* Debug */, SerdeImage /* png, data URL */, A>;

// Changing a marker is a type change, and costs nothing (except reordering when the layout changes):
let compressed = grid.with_serde::<SerdeGrid<CompressIndexedHash>>();
```

More markers: `InfiniteGridOf<.., S = InfiniteStorageChunk>`, `Compressed<_, CompressIndexedHash>`, `Dirty<T, P = DirtyPolicyNone>`,
`SpatialRect<.., A = SpatialHashGrid>`, the generation of `GenSeq<T, Gen>` (`u32` saturates, `Wrapping<u8>` wraps),
`ConstantZero<T>` and the other constant policies.

Trait impls are written by hand instead of with `#[derive]`: a derive would require `B: Clone`, `F: Clone`... from markers
that don't need it. In the words of `GridOf`: "Every trait impl only requires what it uses".

**Why.** This is the strategy pattern, at compile time: zero runtime cost, a choice per type, and the compiler checks that
a marker supports what you call (a grid is `Debug` only if its `F` marker supports it).

**Pros.** Zero size and zero cost. New behaviour without touching the container. One container serves many uses.

**Cons / limits.**
- Long types and error messages. Every impl carries `impl<T, Idx, const N: usize, B, F, S, A: Allocator>`.
- `Clone`, `PartialEq`, `Hash`... must be written by hand.
- Two grids with different markers are different types: they don't compare directly.

**Where.** [hexga_spatial/src/grid/grid.rs](crates/hexga_spatial/src/grid/grid.rs), [hexga_image/src/image/img.rs](experimental/hexga_image/src/image/img.rs)

### 5.3 Redirect std traits to the marker (the orphan rule workaround)

**What.** `GridOf` implements `Debug`, `Display`, `Serialize`, `Deserialize`, `Save`, `Load` and `MediaType` once,
by asking its marker (`FmtPolicy`, `SerializeAs`, `DeserializeAs`, `SaveAs`, `LoadAs`).

```rust
// hexga_spatial: one impl, for every marker F
impl<T, Idx, const N: usize, B, F, S, A: Allocator> fmt::Debug for GridOf<T, Idx, N, B, F, S, A>
where
    Idx: Integer,
    for<'a> F: FmtPolicy<&'a Self>,
    for<'a> <F as FmtPolicy<&'a Self>>::View: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { fmt::Debug::fmt(&F::view(self), f) }
}

// hexga_image (another crate): allowed, because `FmtImage` belongs to hexga_image
impl<'a, C, Idx, B, S, A: Allocator> FmtPolicy<&'a GridOf<C, Idx, 2, B, FmtImage, S, A>> for FmtImage { /* ... */ }
```

**Why.** The orphan rule forbids `hexga_image` from implementing `Debug` or `Save` for `GridOf`: both are foreign to it.
But it *can* implement a policy trait for its own marker. So other crates customize grids without owning them.
`hexga_encoding` uses the same idea for any container: `SaveAs` / `LoadAs`, with `DefaultPolicy` as the fallback.

**Pros.** Extensible from the outside, with a single generic impl.

**Cons / limits.** The indirection is hard to follow. Higher-ranked bounds (`for<'a> ...`) give scary errors.
When a marker doesn't support a trait, the compiler says "`GridOf<..>` doesn't implement `Debug`" without pointing at the marker.

**Where.** [hexga_spatial/src/grid/details.rs](crates/hexga_spatial/src/grid/details.rs), [hexga_encoding/src/policy.rs](experimental/hexga_encoding/src/policy.rs)

### 5.4 Type constructors with GATs

**What.** A trait with a generic associated type works like a function from types to types.

```rust
pub trait InfiniteStorage {                     // a marker that knows how to build a store for any T
    type Store<T, Idx, const N: usize>: InfiniteStore<T, Idx, N> where Idx: InfiniteGridIdx;
}
pub trait ArrayWithSize<T, const N: usize> {    // "the same array type, with another size"
    type WithSize<const M: usize>: ArrayWithSize<T, M>;
}
// MapInto::WithType<R>: "the same container, with another item type"
```

**Why.** A marker can describe a storage without knowing the item type, and `map_into` can return the same kind of container.

**Pros.** Higher-kinded ideas on stable Rust.

**Cons / limits.** Verbose bounds, sometimes compiler limitations, and a hard concept for newcomers.

### 5.5 N dimensions with const generics, `x y z w` with `Deref`

**What.** `Vector<T, const N: usize>` wraps a `[T; N]`. For `N` from 1 to 4, it dereferences to a `#[repr(C)]` struct with
the same layout (`CoordX`, `CoordXY`, `CoordXYZ`, `CoordXYZW`), so the fields have names.

```rust
#[repr(C)] pub struct CoordXY<T> { pub x: T, pub y: T }
impl<T> Deref for Vector<T, 2> {
    type Target = CoordXY<T>;
    fn deref(&self) -> &CoordXY<T> { unsafe { std::mem::transmute(self) } }
}

let mut v = vec2(1., 2.);
v.x += 1.;      // named field on a generic Vector<T, N>
v[1] += 1.;     // indexing still works
```

**Why.** One implementation for every dimension and every scalar type, instead of one hand-written type
per combination (a 2D float vector, a 3D integer vector, a 4D bool vector...) like `glam`.
`Vec2`, `Vec3i` or `Vec4b` are only aliases of `Vector<T, N>`. Named fields keep it pleasant. (The author is proud of this one, see [llm_ai_disclamer.md](llm_ai_disclamer.md).)

**Pros.** Generic code over `N` (`Rect<T, N>`, `Grid<T, N>`). The same API for floats, integers, booleans and user types.

**Cons / limits.**
- Relies on `transmute` and on `#[repr(C)]` layouts staying identical.
- No SIMD ("Not simd because we accept everything"), so it is slower than `glam` for `f32` math.
- `Deref` for fields is unusual, and can confuse readers and tools.
- Dimension-specific methods need `impl Vector<T, 2>` blocks.

**Where.** [hexga_math/src/geometry/vector/](crates/hexga_math/src/geometry/vector/)

### 5.6 Generated math types: `#[math_vec]`

**What.** An attribute macro for a struct whose fields have the same type (or one `[T; N]` field). It generates
the std traits, the operators (component-wise and with a scalar), `Map` / `MapInto` / `MapZip`, array conversions,
and serde:

- array backed: serialized as a sequence, `[1, 2, 3]`;
- named fields: serialized as a struct, `{ "r": 255, "g": 127, ... }`. With `#[non_exhaustive]`, missing fields become zero.

```rust
#[math_vec]
#[repr(C)]
pub struct Rgba<T = float> { pub r: T, pub g: T, pub b: T, pub a: T }
// Rgba now works with + - * /, min, max, clamp, cast_into, cast_range_into, serde...
```

The macro finds the crate name with `proc-macro-crate`, and uses re-exports (`hexga_math::hexga_core`, `hexga_math::serde`)
so users don't need these crates as direct dependencies.

**Why.** `Vector`, `Rectangle`, `Rgba`, `Hsla`... all share the same math. Write it once, in the macro.

**Pros.** A new math type takes a few lines. Readable save files.

**Cons / limits.** A large proc macro (about 1 300 lines): harder to maintain,
and the generated code is invisible when you read the type.

### 5.7 Unit types

**What.** `new_unit!(AngleOf)` creates `struct AngleOf<P>(P)` with only the operations that make sense for a unit:
add or subtract two units, multiply or divide by a scalar. Extension traits build units from numbers.

```rust
let a = 90.0f32.degree();
let r = a.radian();

let t: Time = 90.secs();
assert_eq!(t, 1.5f32.mins());
println!("{t}");          // 1min 30s
```

`Angle` is serialized in degrees.

**Why.** Degrees and radians can't be mixed by mistake. Code and save files read like what a human would write.

**Pros.** Type safety at zero cost.

**Cons / limits.**
- `[1, 2].degree()` is blocked by coherence rules (it waits for negative bounds).
- `Time` is both an instant and a duration, so adding two instants compiles.

### 5.8 Typed, generational IDs

**What.** `GenVec<T>` stores values in slots. An ID is `(index, generation)`. Removing a value bumps the generation
of its slot, so an old ID can't reach the next value stored there.

```rust
let mut entities = GenVec::new();
let enemy = entities.insert("zombie");
assert_eq!(entities[enemy], "zombie");
entities.remove(enemy);
assert!(entities.get(enemy).is_none());    // the old ID is dead, even if the slot is reused
```

- `GenID<T>` carries `PhantomData<T>`: a `GenID<Enemy>` can't index a `GenVec<Bullet>`. `UntypedGenID` is the explicit escape hatch.
- `Clone` and `Copy` are written by hand, so `T` doesn't need them.
- The generation policy is a type: `u32` saturates (a worn-out slot is retired forever, an old ID can never come back to life),
  `Wrapping<u8>` wraps (slots are reused forever, with a small risk that a very old ID becomes valid again).
- A null ID is saved as `None`. IDs stay valid after a save and a load.
  `Extend<(GenID<T>, T)>` re-maps the IDs stored inside the values (`GenIDUpdate`).

**Why.** In games and multi-agent systems, entities die at any time and point at each other.
A plain index silently points at a new entity after a removal, and `Rc` cycles leak.
A generational index is checked in O(1), without hashing.
Inspired by Catherine West's RustConf 2018 keynote and by the `slotmap` crate.

**Pros.** O(1) insert, get and remove. Dead IDs are detected. Typed IDs.

**Cons / limits.** Iterating is O(slots), not O(values). Saturated slots are never reused, so memory can grow with a lot of churn.
IDs must be converted at boundaries (`.typed()`, `.untyped()`).

**Where.** [crates/hexga_generational](crates/hexga_generational/src/gen_seq.rs)

### 5.9 Generic over the storage and the allocator

**What.** One implementation, several storages:

```rust
pub type GenVec<T, A = AllocGlobal> = GenSeq<T, Generation, Vec<Entry<T, Generation>, A>>;   // owned
pub type GenView<'a, T>             = GenSeq<T, Generation, &'a [Entry<T, Generation>]>;     // borrowed
pub type GenViewMut<'a, T>          = GenSeq<T, Generation, &'a mut [Entry<T, Generation>]>; // borrowed, mutable
pub type GenArrayVec<T, const N: usize> = GenSeq<T, Generation, ArrayVec<Entry<T, Generation>, N>>; // no heap
```

Vec-backed types take an allocator parameter (`GridOf<.., A>`, `NonEmptyStack<T, A>`, `GenVec<T, A>`), defaulting to `AllocGlobal`.
The collection traits are implemented for `Vec<T, A>` for any allocator.

**Why.** No duplicated logic for owned, borrowed and fixed capacity data. Games like custom allocators (arenas, tracking).

**Pros.** Views are free. A stack-only version comes for free.

**Cons / limits.** Needs the allocator API (the README asks for Rust 1.100 or later). More generic parameters.
Some methods exist only for some storages, which makes the docs harder to read.

### 5.10 Make invalid states impossible

**What.** Put the rule in the type, so it can't be broken.

- `NonEmptyStack<T>` always has at least one element. The top is stored apart for fast access, and `Deref` gives it.
- `NonEmptyVec<T>` always has at least one element too, but keeps them contiguous: it derefs to `[T]`, `first()` and `last()` return no `Option`, and `pop`, `remove` and `truncate` keep the last one.
- `Interned<T>`: equal values share the same memory, so `==` and hashing are O(1) (pointer based). The order compares the values.
- `Dirty<T, P>`: changing the value through `DerefMut` marks it dirty. You can't forget.
- `GridOf::try_from_vec` checks negative sizes, overflow and `area == values.len()`. `from_vec_unchecked` is `unsafe`.
- `SingleThreadCell<T>`: the first thread that touches it owns it. Other threads get an error (`try_get`) or a panic (`get`).

**Why.** A check written once in a type beats a check repeated at every use.

**Pros.** Fewer bugs, simpler code at the call site.

**Cons / limits.** `Dirty` marks dirty on any `DerefMut`, even without a real change. `Interned` uses a global table behind a lock.

### 5.11 Precision chosen by feature flags

**What.** `hexga_typedef` defines `int`, `uint`, `float` and `coef`. Exactly one `int_are_*_bits` and one `float_are_*_bits`
feature must be on: `compile_error!` fires when there is none, or more than one.
Then `Vec2 = Vector<float, 2>`, `Time = TimeOf<float>`, `Angle = AngleOf<float>`. The `...Of<P>` types choose explicitly.

```toml
hexga = { version = "...", default-features = false, features = ["int_are_64_bits", "float_are_64_bits", "serde"] }
```

**Why.** A pixel game wants `f32`, a space simulation wants `f64`. One flag switches everything, and the common case stays short.

**Pros.** One switch for the whole graph. Short names.

**Cons / limits.** Cargo features are meant to be additive: if two crates of the dependency graph pick different precisions,
both flags are on and the build fails with "Multiple float flags enabled". A library built on Hexga must use
`default-features = false` and let the final application choose.

### 5.12 `unsafe trait` contracts

**What.** When a container needs a promise to skip checks, the promise is an `unsafe trait`.

```rust
/// # Safety
/// For a given `ctx`, `to_target` and `to_source` must be inverse bijections.
/// Containers rely on it to access their storage without bounds checks.
pub unsafe trait BijectionFn<Ctx: ?Sized> {
    type Source; type Target;
    fn to_target(ctx: &Ctx, src: Self::Source) -> Option<Self::Target>;
    fn to_source(ctx: &Ctx, target: Self::Target) -> Option<Self::Source>;
}
```

Others: `Internable` (bytes in, the same value out), `AllocFromLayout`, `FromNonNull`.
Bijections can be combined: `BijectionIdentity`, `BijectionInverse<B>`, `BijectionCombine<B1, B2>`.

**Why.** Put the proof on the one who knows (the implementer), once. Every user of the trait then gets fast, unchecked access safely.

**Pros.** Unsafety is in one named place. Contracts can be tested: `layout.rs` checks that every position maps to a unique index and back.

**Cons / limits.** A wrong impl causes undefined behaviour far from the bug.
`SAFETY` comments are not yet systematic (about 170 `unsafe impl` for about 20 `SAFETY` comments).

---

## 6. Global state and context

### 6.1 One interface for every singleton

**What.** `hexga_singleton` gives one type per (initialization, locking) pair, with the same methods:

| Initialization | Multi-thread (`RwLock`) | Multi-thread (`Mutex`) | Single thread |
|---|---|---|---|
| At compile time | `SingletonRw` | `SingletonMutex` | `SingletonCell` |
| Lazily from a fn | `SingletonLazyRw` | `SingletonLazyMutex` | `SingletonLazyCell` |
| Manually at runtime | `SingletonOptionRw` | `SingletonOptionMutex` | `SingletonOptionCell` |
| Once, read only | `SingletonOnceRw` | | `SingletonOnceCell` |
| Lazily, read only | `SingletonOnceLazyRw` | | `SingletonOnceLazyCell` |

```rust
static INTERNER: SingletonLazyRw<Interner> = SingletonLazyRw::default();   // `const fn`, so it can be a static
let read  = INTERNER.get();       // Guarded::get
let write = INTERNER.get_mut();   // GuardedMut::get_mut
// the `Option` ones also have init, replace, take, reset (SingletonOptionable)
```

**Why.** Change the locking or the initialization in one line, without touching the call sites.
The same `Guarded` traits are used by the collections, so a singleton holding a `Vec` is a collection too.

**Pros.** Swap `Mutex` / `RwLock` / single thread freely. `try_` methods report poisoning and wrong-thread errors.

**Cons / limits.**
- It is still global state (see 6.2).
- `SingleThreadCell` and the WebAssembly singletons use `unsafe impl Send` / `Sync` without bounds on `T`.
  That is fine for a `static` (never moved, never dropped), but risky if the type is used as a normal value holding non-`Send` data.
- `get_mut` panics on a poisoned `Mutex` (use `try_get_mut` to handle it).

**Rule.** Code in another crate uses this public guard API (`Guarded::get`, `GuardedMut::get_mut`), even if it costs an
uncontended lock. It never makes `pub(crate)` internals `pub`.

### 6.2 ZST singletons: modules that anyone can extend

**What.** `singleton_zst!(pub struct Draw;)` declares a unit struct with the basic derives, used as a value:
`Draw.geometry(..)`, `Input.state()`, `Fs.read_bytes(..)`, `Log.scope_fn_with(..)`, `Assets.hot_reload()`, `AppLoop.next_frame()`, `Gpu`.

```rust
singleton_zst!(
    /// The score of the player.
    pub struct Score;
);
impl Score { pub fn add(self, points: u32) { SCORE.fetch_add(points, Ordering::Relaxed); } }

// Another crate extends it, which is impossible with a module:
pub trait ScoreBonus { fn bonus(self); }
impl ScoreBonus for Score { fn bonus(self) { self.add(100); } }

Score.add(5);
Score.bonus();
```

**Why** ([zst_struct.md](markdown/core%20idea/human%20written/zst_struct.md)): it reads like a module, but anyone can extend it
with their own trait. Methods take `self`, so it can implement traits with `&self` / `&mut self`, and be passed to generic code
(`draw_in(&mut Draw)`). It keeps related functions together.

**Pros.** Discoverable (type `Draw.` and get completions). Extensible. Generic friendly. Zero size.

**Cons / limits.** It is a global in disguise: hidden dependencies, harder tests, and one game per thread
(written down in [game_loop.md](markdown/core%20idea/llm%20resumed/game_loop.md)). The state behind it must be thread-local or locked.

### 6.3 Scoped context: a thread-local stack and a drop guard

**What.** Push a value on a thread-local stack, and let a guard pop it when dropped, also when unwinding after a panic.

```rust
Fs.sandbox_root_fn("mods/foo", || {
    Fs.read_bytes("level1.ron")?;                          // mods/foo/level1.ron
    assert!(Fs.read_bytes("../bar/level1.ron").is_err());  // outside of the root
    IoResult::Ok(())
})?;

Log.scope_fn_with("request 42", |_| {
    warn!("slow query");                                   // logged as "[request 42] slow query"
});
```

If a guard is leaked (`mem::forget`), the next guard truncates the stack to its own depth, so the stack heals itself.
The traits `Scope` and `ScopeWith` live in `hexga_core_utils`. Every `Push` + `Pop` collection has `push_scope_fn(value, |stack| ..)` and `push_scope(value)`. `replace_scope_fn(value, ..)` / `replace_scope(value)` may hide the last element instead of pushing (cheaper), and `swap_scope_fn(index, value, ..)` / `swap_scope(index, value)` (`GetMut`) replace an element.

**Why.** `Drop` runs even during a panic, unlike a `begin()` / `end()` pair (the comment in `scope.rs` says exactly this).
Thread-local, so parallel tests and threads don't see each other's context.

**Pros.** Safe nesting, panic safe, no context parameter to pass around.

**Cons / limits.** A spawned thread, or an async task running on another thread, doesn't inherit the scope. Hidden state again.

**The drawer is a factory of such guards.** `Draw.circle()` gives a `Drawing`: the shape with the current defaults, and a
mutable borrow of the drawer. It is drawn when it is dropped (not while panicking), and `cancel()` draws nothing.

```rust
Draw.circle().center(vec2(0.3, 0.65)).radius(0.15).color(Color::BLUE);   // drawn at the `;`
Draw.outline(Circle::new(Vec2::ZERO, 0.5)).thickness(0.02);              // what a drawing needs is an argument
Draw.shape(anything_drawable).opacity(0.5);                              // any `Drawable`
```

Each thing has a setter without prefix, a `map_` and a `get_`: `radius(0.1)`, `map_radius(|radius| radius * 2.)`,
`get_radius()` (also `color`, `thickness`...). The structs, that are values, keep `with_`. Each factory method is in an extension trait of `Drawer` (in the prelude). The structs (`DrawCircle`...) are only in `graphics::drawable::prelude`.

### 6.4 Global by default, explicit when you need it

**What.** The convenient method uses the singleton. Another method takes the target explicitly.

```rust
pub trait Drawable<D> { fn draw_in(&self, drawer: &mut D); }              // explicit, what you implement
pub trait DrawableExt: Drawable<Draw> { fn draw(&self) { Draw.draw(self); } } // easy
// The same for files: `save("a.ron")` uses `Fs`, but `save_to_writer(..)` / `save_to_bytes()` don't need it.
```

**Why.** Beginners get a one-liner. Tests and advanced users inject their own renderer, writer or file system.

**Pros.** The best of both worlds, and it softens the main cost of singletons.

**Cons / limits.** Two entry points. Code meant to be generic can call the global by accident.

### 6.5 Context access: `Has`, `HasRef`, `HasMut`

**What.** Traits taken from `ggez`: "this value can give me an `X`".

```rust
impl HasMut<AppControlFlow> for EventLoopParam { fn retrive_mut(&mut self) -> &mut AppControlFlow { &mut self.control_flow } }

fn pause<C: HasMut<AppControlFlow>>(ctx: &mut C) { *ctx.retrive_mut() = AppControlFlow::Wait; }
```

**Why.** A function asks for what it needs, not for one big concrete context type. Every `T` has itself (blanket impls).

**Cons / limits.** One impl per (context, part) pair. How components get their context is still an open question
(see [10.5](#105-open-questions)).

---

## 7. Data, files and serialization

### 7.1 Save the meaning, not the implementation

**What.** The serialized form is canonical:

| Type | Saved as | Not saved |
|---|---|---|
| `Grid` | `{ size, values }`, values in the default order (`BijectionVectorToUsize`) | the memory layout `B` |
| `InfiniteGrid` | `(position, value)` pairs, sorted by position | the storage `S` |
| `SpatialRect`, `Spatial` | the `GenVec` of entities | the acceleration index (rebuilt on load) |
| `Dirty<T>` | the value (it loads as dirty) | the policy |
| `Angle` | degrees | the inner unit |
| `GenID` | `None` for null, else `(index, generation)` | |
| `Asset<T>` | the portable path of its file, or the value inline when it has no file | the lock, the manager |
| serde enums | `snake_case` variant names | |

**Why.** A save format is a public contract, and the internals change often during the beta.
Human-readable formats (RON, JSON) should look like what a human would write.

**Pros.** Stable and readable save files. The internals stay free to change.

**Cons / limits.** Rebuilding derived data costs time when loading. A non-default layout costs a reordering pass.

### 7.2 Strategies share one format

**What.** Strategies change the requirements and the speed, not the result.

```rust
let tiles = vec![0u32, 0, 0, 7, 7, 0, 0, 0];
let json = serde_json::to_string(&Compressed::<_, CompressIndexedHash>::new(&tiles)).unwrap();
assert_eq!(json, r#"{"values":[0,7],"indices":[0,0,0,1,1,0,0,0]}"#);
// CompressIndexedOrd, CompressIndexedPartialOrd (works for floats) and CompressIndexedEq write the same thing.
```

- The indexed compressions only differ by how they find the unique values: `Hash`, `Ord`, `PartialOrd` or `PartialEq`.
  Indices use the smallest unsigned integer that fits the palette.
- `InfiniteGrid` storages: chunks (default), hash map, one vector growing from the origin.
- Spatial accelerations: hash grid (default) or linear.

**Why.** Choose a strategy from what `T` supports (does it `Hash`? is it a float?) or from the shape of the data,
never from the file format. Switching later can't break a file.

**Pros.** Free to tune. Easy to test: every strategy must give the same answer.

**Cons / limits.** "No compression" vs "indexed" *is* a format choice. Some strategies can refuse data that others accept
(the "spanning from origin" storage refuses positions that are too far, and returns `Err(value)`).

### 7.3 The file extension chooses the format

**What.** `value.save("level.ron")`, `T::load("player.png")`. A type can declare custom extensions (images: png, jpg, gif, webp...),
tried first. Otherwise the serde formats are chosen by extension (RON, JSON, XML, binary). Without an extension, the preferred one is used.
`SaveInto` saves a type through another representation. Values can also become data URLs (RFC 2397):

```rust
let url = String::from("Hello, world!").to_url("txt").unwrap();   // "data:text/txt;base64,..."
let back = String::from_url(&url).unwrap();
```

**Why.** One call for every format. Adding a format doesn't change user code. Files stay friendly to external tools.

**Pros.** Simple to use. Easy to switch a file from JSON (debug) to binary (release).

**Cons / limits.** The format is invisible in the code: renaming a file changes its encoding.
With `serde`, every backend is compiled in (ron, serde_json, serde-xml-rs, bincode).

### 7.4 File systems are values

**What.** `Fs` (the current one of the thread), `FsGlobal` (the disk, no sandbox), `FsCwd` (a file system and a current directory),
`FsSandboxed` (its paths can't leave the root, even through a symbolic link), `FsMemory`, `FsNone`,
and the decorators `FsPrint` and `FsLog` that trace every operation.

```rust
Fs.scope_fn_with(FileSystem::new(FsPrint::new(FsGlobal)), |_| {
    Fs.read_bytes("notes.txt")      // also prints: fs: read_bytes "notes.txt" -> X bytes
})?;
```

**Why.** Mods and user content must not touch other files (sandbox). The web has no disk (memory).
Tests need a fake file system. Debugging I/O needs tracing. Decorators compose without changing the callers.

**Pros.** Testable I/O, safe mods, ready for the web.

**Cons / limits.** Dynamic dispatch on every call. Resolved paths can surprise (`notes` with both `notes.txt` and `notes.ron`).
The current file system is thread-local (see [6.3](#63-scoped-context-a-thread-local-stack-and-a-drop-guard)).

### 7.5 Assets: shared, hot reloaded, auto saved

**What.** `Asset<T>` is a cheap handle (`Arc<RwLock<..>>`). Loading the same path twice gives the same asset (a manager per type
deduplicates them). `HotReload` reloads one asset, all the assets of a type, or all assets.
`AutoSave` saves a dirty asset once it was not changed for a given duration, and assets are also saved when dropped.

The manager is a type-erased registry: `HashMap<TypeId, Box<dyn AssetsManagerOfTypeDyn>>`, upcast to `dyn Any` and downcast back.
The lock order is written in the code: "an asset must never be locked while this global lock is held".

**Why.** Games load the same texture many times. Editing a file while the game runs makes iteration fast. Editors must not lose data.

**Pros.** Shared memory, fast iteration, no forgotten save.

**Cons / limits.**
- Global locks: breaking the documented lock order can deadlock.
- Saving on drop does I/O at surprising moments, and an error during a drop can't be returned.
- `T: Load + Save + Async` is required, even for an asset that is only read.

---

## 8. Errors, panics and unsafe code

### 8.1 Errors carry their data

**What.** `IndexOutOfBounds { index, bound }`, `MissingKey { key }`, `IndexInvalid { index }`, `ManyMutError` (overlapping or out of bounds),
`GridErrorOf::{NegativeSize, WrongDimension, ToBig}`, `SingleThreadError::{DifferentThread, Borrow, NotInit}`,
`FileError` with its path. Error enums that may grow are `#[non_exhaustive]`.
A temporary `()` error is tagged `// #proper_error`.

**Why.** A good message saves debugging time, and the data allows recovery (retry with another key, resize the grid...).

**Cons / limits.** Many error types to convert between. Some errors are still `()`.

### 8.2 Panics point at the caller

**What.** `#[track_caller]` on every helper that can panic (about 150 of them), with short messages: "invalid index", "bad alloc",
"collection mutex is poisoned".

**Why.** The panic location is the user's line, not a line deep inside Hexga.

### 8.3 Never panic while unwinding

**What.** `Drop` impls use `try_with` and `try_borrow_mut`, and ignore failures (see `LogPrefixGuard`).

**Why.** A panic during a panic aborts the whole process.

### 8.4 Unsafe code is contained

**What.**
- Safe defaults: `get_unchecked` checks unless a type overrides it.
- Promises are `unsafe trait`s (see [5.12](#512-unsafe-trait-contracts)).
- `#[repr(C)]` / `#[repr(transparent)]` wherever a layout matters.
- Byte casting goes through `Pod`-like traits with derive macros (`hexga_bit`, modelled on `bytemuck`).

**Why.** Performance where it matters, with the risky part in few, named places.

**Cons / limits.** The `Vector` field `Deref` uses `transmute`. Some singletons are `Send` / `Sync` for every `T`.
Many `unsafe` blocks still lack a `SAFETY` comment.

### 8.5 At the root: log and exit

**What.** The engine logs an error returned by the app (or a GPU failure) and exits, instead of panicking.
`#[hexga_engine::main]`: "The function can return `()` or `Result<(), E>` where `E: Debug`. Returning exits the app. An error is logged before exiting."

**Why.** An error from user code or from the GPU is a normal outcome, not a bug in the engine.

---

## 9. Portability

### 9.1 Native and web from the same code

**What.**
- `WasmSend`, `WasmSync` and `Async` bounds (see [4.2](#42-bounds-that-change-with-the-build)).
- `AsyncSpawn`: `future.spawn()` uses `smol` natively and `wasm_bindgen_futures::spawn_local` on the web.
- `web-time` for time on the web. `log_env`: `env_logger` natively, the browser console on the web.
- The event loop uses `run_app` natively and `spawn_app` on the web.
- Singletons are `Sync` on WebAssembly without atomics, because there is only one thread.

**Why.** One game, every platform.

**Cons / limits.** `#[cfg(target_arch = "wasm32")]` branches must be checked on both targets.
`rayon` is a hard dependency of `hexga_math` and `hexga_spatial`, and threads on the web need extra setup.

### 9.2 `no_std` when it is cheap

**What.** `hexga_map_on`, `hexga_core_utils`, `hexga_bit` and `hexga_ansi_color` are `no_std`.
`hexga_guard`, `hexga_log` and `hexga_core` have a `std` feature, and `hexga_core` re-exports from `core` / `alloc` without it.

**Why.** It costs little at the bottom of the graph, and keeps the door open for small targets.

**Cons / limits.** Most crates above `hexga_core` turn its `std` feature on, so `no_std` stops at the core layer.

### 9.3 Stay on stable Rust

**What.**
- Nightly-only std APIs are wrapped or copied (the module `wrap_std_nightly_only_feature_to_stay_in_stable` in `get.rs`).
- Nightly features are opt-in (`feature_mapped_lock_guards`).
- `#stabilized` comments mark code to simplify once a feature lands (`try_map`, negative bounds...).
- The toolchain must be recent: the README asks for Rust 1.100 or later (for the allocator trait impls).

**Why.** Users shouldn't need nightly, and the code is ready to shrink when Rust catches up.

**Cons / limits.** Workarounds to maintain, and a very recent minimum Rust version.

---

## 10. App and engine (experimental)

### 10.1 Everything is an event

**What.**

```rust
/// Ok(None): consumed. Ok(Some(event)): not consumed, passed on. Err: failure.
pub type EventResult<T = (), E = ()> = Result<Option<T>, E>;

pub trait EventHandler<E> {
    type Error;
    fn handle_event(&mut self, event: E) -> EventResult<E, Self::Error>;
}

// Forwarding to a child:
let Some(ev) = self.ui.handle_event(ev)? else { return Ok(None) };
```

Update and draw are events too (`AppFlow::Update(dt)`, `Draw`, `Resume`, `Pause`, `Exit`).
An event that comes back unconsumed gets the default behaviour: the exit, copy, paste and cut shortcuts.

**Why.** One trait from `winit` down to the smallest widget. Composing is forwarding.
Headless runs, tests and replays only need to feed events.

**Pros.** Uniform. Testable. A chain of responsibility for free.

**Cons / limits.** Matching messages by hand is verbose for a small game. Everything a handler needs (time, context) must travel
inside the event. The raw layer needs a lifetime in the event (`for<'a> EventHandler<AppEventLoopPlatform<'a, E>>`).

### 10.2 Thin layers

**What.** `hexga_event_loop` knows nothing about graphics: window, input, clipboard, the OS loop.
`hexga_wgpu` and `hexga_graphics` render. `hexga_engine` glues them, and starts the GPU asynchronously:
it sends itself `GpuReady` and `SurfaceReady` events through the event loop proxy.

**Why.** Each layer can be used, replaced and tested alone. Platform quirks stay in one place.

**Cons / limits.** More crates, and more feature forwarding.

### 10.3 An async main, macroquad style

**What.**

```rust
#[hexga_engine::main("My app")]
async fn main() {
    loop {
        let frame = AppLoop.next_frame().await;   // frame.dt, frame.events
        Draw.geometry(&triangle, &[0, 1, 2]);
    }
}
```

The macro turns this into a normal `fn main` that runs the engine and polls the future once per frame
(still an `EventHandler` underneath). `AppLoop.next_event().await` plus `mark_handled()` control the default behaviour.
The macro checks its input and reports clear errors (`requires an async fn`, `takes no arguments`, `can't be generic`).

**Why.** State is plain local variables, and async loading reads from top to bottom. Very low entry barrier.

**Cons / limits.** The async main is a root, not a reusable component. Engine borrows can't be held across an `.await`.
`AppLoop` is a global. Pause and resume (a lost surface on mobile) must block `next_frame`.

### 10.4 Parameters: a `#[non_exhaustive]` struct plus `With*` traits

**What.**

```rust
#[non_exhaustive]
pub struct EventLoopParam { pub control_flow: AppControlFlow, pub shortcut: AppShortcut }

pub trait WithAppShortcut {
    fn exit_shortcut(&self) -> Option<KeyShortcut>;
    fn with_exit_shortcut(self, exit: Option<KeyShortcut>) -> Self;
    /* copy, paste, cut... */
}
// Implemented by EventLoopParam, by AppShortcut, and by the engine's bigger AppParam (by forwarding).
```

**Why.** Adding a field is not a breaking change. A bigger param struct offers the same builder methods as the smaller one inside it.

**Cons / limits.** A getter and a `with_` setter to write per field.

### 10.5 Open questions

The game loop design is still open, and written down with pros and cons in
[game_loop.md](markdown/core%20idea/llm%20resumed/game_loop.md):

- the event type: a generic parameter or an associated type;
- time passed by value (`AppTime { dt, time_update, time_draw, tick_update, tick_draw }`), with a fixed or variable step;
- errors: an associated type, or one boxed `AppError`;
- how custom events are sent back (engine only, a typed sender, or futures);
- a message dispatcher with message IDs, query and cancel;
- how components get their context: `&mut Ctx`, inside `self`, inside the event, no context, or a singleton.

The main tension, in its own words: "No singleton" vs "macroquad style", and "No `&mut ctx`" vs "components need context"
vs "no singleton": one of the three has to give.

---

## 11. Docs, tests and process

**What.**
- **The README is the crate doc** (`#![doc = include_str!("../README.md")]`), so its code blocks are doc tests.
- Most READMEs start with the "🚧 Experimental Crate" banner, and every crate README points to the `hexga` crate.
- **Examples** in `crates/*/examples` and `experimental/*/examples` (`cargo run -p hexga_spatial --example grid`).
- **Serde round trips in three formats** ([crates/hexga/src/serde_test.rs](crates/hexga/src/serde_test.rs)):
  a binary format (not self-describing), RON and JSON. The binary one catches types that need `deserialize_any`.
- **Contract tests**: every grid layout maps each position to a unique index and back; non-blocking guards fail instead of waiting;
  log prefixes are restored after a panic and after a leaked guard.
- **Comment markers**: `#stabilized` (simplify when a Rust feature lands), `#proper_error` (replace a `()` error), `Todo`.
- **Process**: `old/` keeps abandoned designs, `tmp/` crates use the API from the outside, `markdown/` holds the design notes,
  and [llm_ai_disclamer.md](llm_ai_disclamer.md) is transparent about how AI is used.

**Why.** Docs that compile can't lie. Round trips in several formats catch the most common serde bugs.
Contract tests protect the `unsafe` promises.

**Cons / limits.**
- Coverage is uneven: some crates have no unit tests (`hexga_time`, `hexga_array_vec`, `hexga_bit_set`, `hexga_encoding`, `hexga_engine`...).
- Many doc examples are marked `ignore`, so they are not checked.
- Some READMEs lag behind the code after renames.

---

## 12. Limits of the whole design

An honest list of what the choices above cost.

1. **Complexity.** Deep generics, GATs, higher-ranked bounds and macros make a steep learning curve, long compile times and
   hard error messages. *Why it matters:* contributors and users must invest before being productive.
2. **Huge preludes.** Name clashes, unclear origins, a slower IDE. *Why it matters:* glob imports are convenient until two traits share a method name.
3. **Mutually exclusive features.** `int_are_*` / `float_are_*` fight Cargo's feature merging. *Why it matters:* two libraries
   built on Hexga with different defaults can't be used together.
4. **Global state.** `Fs`, `Draw`, `Input`, `Gpu`, `Log`, `Assets` and the interner are globals or thread-locals: hidden dependencies,
   one game per thread, harder parallel tests. Scopes and `draw_in` soften this, they don't remove it.
5. **The stable / experimental boundary is blurry.** Main crates depend on experimental ones.
6. **Heavy dependencies by default.** `rayon`, the image codecs and every serde backend come with the default features.
7. **Unsafe surface.** `transmute` for vector fields, `Send` / `Sync` for every `T` in some singletons, few `SAFETY` comments.
8. **API churn.** Renames are frequent (see the git log). This is accepted during the beta, but it breaks users.
9. **Uneven tests and docs.** See [11](#11-docs-tests-and-process).
10. **Inconsistent formatting.** Nightly-only rustfmt options (see [2.7](#27-build-and-tooling-decisions)).
11. **Grab-bags.** `hexga_utils` and the `utils` modules hold things "that need to be moved somewhere else".
12. **Some crates are studies.** `hexga_bit` says it itself: use `bytemuck` instead.

---

## 13. Checklist: adding code the Hexga way

1. **Place.** Put the code in the lowest crate where it fits. Not sure about about the module where it belong ? Put it in a `utils` mod. Not sure of a new crate ? Start in `experimental/`. 
2. **Traits first.** One or two required methods in a small trait, the helpers in an `...Ext` trait with a blanket impl.
3. **Fallible operations.** Offer `try_foo` (a `Result` with a precise error), `foo` (`Option` or `bool`),
   `foo_or_panic` (`#[track_caller]`), and `unsafe foo_unchecked` whose default calls the checked version.
4. **Choices.** A generic parameter with a default, filled by a ZST marker. Write trait impls by hand so markers need no bounds.
   If other crates must customize the type, redirect the std traits to a policy trait implemented by the marker.
5. **Names.** `ThingOf<..>` for the generic type, `Thing` / `Thing2` / `Thing2i` aliases, and `thing2(..)` constructors.
6. **Bounds.** Use the aliases (`Number`, `Integer`, `Float`, `Async`, `CfgSerialize`, `WasmSend`) instead of long lists.
7. **Collection-like types.** Return guards (`Self::Ref<'a>`), implement the `hexga_core` collection traits,
   and forward them through wrappers when needed.
8. **Serialization.** Behind `#[cfg_attr(feature = "serde", ...)]`. Enums get `rename_all = "snake_case"`.
   Save the meaning (no cache, no policy, no layout). Add a round trip test in binary, RON and JSON.
9. **Global state.** Prefer explicit values. If a global is really needed, use a `hexga_singleton` type behind a `singleton_zst!`
   handle, and also offer an explicit `_in(&mut target)` variant.
10. **Visibility.** New items go in `traits` (traits only) and `prelude` (types plus `traits::*`). Internals stay `pub(crate)`.
    Never widen a visibility to help another crate: use the public API.
11. **Features.** Forward `serde`, `serde_rc`, `int_are_*` and `float_are_*` to your hexga dependencies.
12. **Docs.** The README is the crate doc: give it a runnable example. Doc comments explain *why*.
    Mark temporary code with `#stabilized` or `#proper_error`.
13. **Check.** `cargo check` with and without default features (`--no-default-features`), and for `wasm32-unknown-unknown`
    when you touch platform code. Run `cargo fmt --all`.

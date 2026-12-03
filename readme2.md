# HexGa

> 🚧 **Experimental:** every crate is in beta (`0.0.x`). Expect breaking changes.

**HexGa** is a family of small Rust crates for games and applications:
N-dimensional math, grids and spatial indexes, generational arenas, colors and images, files and assets,
logging, bit flags, singletons... and an experimental engine on top of them.

The crates are independent, but they speak the same language: the same traits, the same verbs, one prelude.
And they are built to be extended from the outside: implement one small trait for your type, and it gets the whole API.

HexGa (LibOur) stands for **H**ighly **E**xtensible **G**eneral **A**pplication **L**ib **O**ur,
or **H**ighly **E**xtensible **GA**me **L**ib **O**ur, depending on the context.
The name was inspired by Excalibur, the sword.

Licensed under MIT OR Apache-2.0.

```toml
[dependencies]
hexga = "0.0.12-beta.2"
```

```rust
use hexga::prelude::*;
```

The examples below assume this import. The ones using `?` run in a function returning `Result<(), Box<dyn std::error::Error>>`.

## Contents

- [A tour of the crates](#a-tour-of-the-crates)
- [Built to be extended](#built-to-be-extended)
- [Pick your crates](#pick-your-crates)
- [Feature flags](#feature-flags)
- [Status](#status)

---

## A tour of the crates

### Math in any dimension (`hexga_math`)

```rust
let mut v = vec2(1.0, 2.0) + Vec2::ONE;  // component wise
v.x += 1.0;                              // named fields, on a generic `Vector<T, N>`
assert_eq!(v * 2.0, vec2(6.0, 6.0));     // with a scalar

let cell: Vec2i = v.cast_into();         // like `as`, for each component
let big = vector([1, 2, 3, 4, 5]);       // any dimension: a `Vector<i32, 5>`
assert_eq!(big.sum_axis(), 15);

assert!(rect2i(0, 0, 4, 3).is_inside(vec2i(1, 2)));
let quarter: Angle = 90.0.degree();      // degrees, radians, turns
assert_eq!(vec2(0.0, 0.0).lerp(vec2(10.0, 20.0), 0.5), vec2(5.0, 10.0));
```

One generic `Vector<T, N>`, for any type and any size, instead of one hand-written type per combination.
`Vec2`, `Vec3i`, `Vec4b`... are only aliases of it.
There are also rectangles, matrices, easing functions, frame-rate independent smoothing,
and casts that remap ranges (`255u8` becomes `1.0`).

### Grids and space (`hexga_spatial`)

```rust
let grid = Grid2::from_fn(vec2i(3, 2), |p| p.x + 10 * p.y);  // dense, in any dimension
assert_eq!(grid[vec2i(2, 1)], 12);
let max = grid.max(Grid2::new_uniform(vec2i(3, 2), 11));     // min, max, clamp... cell by cell

let mut world = InfiniteGrid2::<char>::new();                 // no bounds
world.insert(vec2i(-1_000_000, 42), '$');
assert_eq!(world.get(vec2i(-1_000_000, 42)), Some(&'$'));

let mut entities = SpatialRect2::<&str>::new();               // rectangles, found fast by position
let player = entities.insert(rect2(0., 0., 1., 2.), "player");
entities.insert(rect2(10., 0., 2., 5.), "tree");
entities.translate(player, vec2(9., 0.));
assert_eq!(entities.query_point(vec2(10., 1.)).count(), 2); // touching counts
```

### Entities that come and go (`hexga_generational`)

```rust
let mut entities = GenVec::new();
let zombie = entities.insert("zombie");
entities.remove(zombie);

let slime = entities.insert("slime");    // may reuse the slot of the zombie...
assert_eq!(entities.get(zombie), None);  // ...but the old id stays dead
assert_eq!(entities[slime], "slime");
```

Insert, get and remove in O(1), without hashing. Ids are typed (a `GenID<Enemy>` can't index a `GenVec<Bullet>`),
and stay valid after a save and a load.

### Time, colors and images (`hexga_time`, `hexga_image`)

```rust
let t: Time = 90.secs();
assert_eq!(t, 1.5.mins());
println!("{t}"); // 1min 30s

let checker = Image::from_fn(vec2i(8, 8), |p| if (p.x + p.y) % 2 == 0 { ColorU8::BLACK } else { ColorU8::WHITE });
checker.save("checker.png")?;  // the extension picks the format
assert_eq!(Image::load("checker.png")?, checker);
```

An `Image` *is* a grid, with the memory layout of an image and the image formats (png, jpg, gif, webp, bmp, ico).
Everything a grid does, an image does.

### Files, formats and assets (`hexga_encoding`, `hexga_io`, `hexga_asset`)

```rust
#[derive(Serialize, Deserialize, PartialEq, Debug)] // `serde`, with its `derive` feature
struct Level {
    name: String,
    size: Vec2i,
}
impl Save for Level {}
impl Load for Level {}

let level = Level { name: "forest".to_owned(), size: vec2i(64, 32) };
level.save("forest.ron")?;   // RON...
level.save("forest.json")?;  // ...or JSON: the extension picks the format
assert_eq!(Level::load("forest.ron")?, level);

let url = "hello".to_owned().to_url("txt")?; // a data URL: "data:text/txt;base64,..."
assert_eq!(String::from_url(&url)?, "hello");
```

File systems are values: swap them, keep them in memory, or sandbox them.

```rust
use hexga::io::FsMemory;

Fs.scope_fs(FileSystem::new(FsMemory::default()), || -> IoResult {
    Fs.write_bytes_at("notes.txt", b"buy milk")?;      // in memory only: nothing touches the disk
    assert_eq!(&*Fs.read_bytes("notes")?, b"buy milk"); // the missing extension is found
    Ok(())
})?;

Fs.sandbox_root("mods/foo", || {
    assert!(Fs.read_bytes("../../Cargo.toml").is_err()); // can't leave the sandbox, even with a symbolic link
});
```

Assets: one file is one shared value, that can be hot reloaded and auto saved.

```rust
let settings = Asset::<String>::load_or_create("settings.txt", || "volume=50".to_owned());
let same = Asset::<String>::load_or_create("settings.txt", || unreachable!());
assert!(settings.ptr_eq(&same)); // loaded once, shared
Assets.hot_reload();             // reload every asset from its file, after editing it for example
```

### Logs (`hexga_log`)

```rust
info!("loading level {}", 1);
Log.scope_with("level 1", |_| {
    warn!("missing texture"); // [level 1] missing texture
});
```

The arguments are only formatted when the log is enabled. Filters per module (`RUST_LOG` works).
The output goes to the terminal natively, and to the browser console on the web.

### Bits, compression and shared state (`hexga_bit_flags`, `hexga_compress`, `hexga_guard`, `hexga_singleton`)

```rust
#[bit_index]
#[repr(u8)]
enum Direction { Up, Down, Left, Right }

let mut moving = Direction::Up | Direction::Left; // a generated `DirectionFlags`
assert!(moving.contains(Direction::Left));
moving.remove(Direction::Up);
```

```rust
use hexga::compress::{CompressIndexedHash, Compressed};

let tiles = vec![0u32, 0, 0, 7, 7, 0, 0, 0];
let json = Compressed::<_, CompressIndexedHash>::new(&tiles).to_json()?;
// { "values": [0, 7], "indices": [0, 0, 0, 1, 1, 0, 0, 0] }
```

```rust
use std::{cell::RefCell, sync::{Mutex, RwLock}};

/// One function for every kind of lock
fn add_one<G: GuardedMut<i32>>(counter: &G) {
    *counter.get_mut() += 1;
}
add_one(&Mutex::new(0));
add_one(&RwLock::new(0));
add_one(&RefCell::new(0));

// Singletons with the same interface: Mutex, RwLock or single thread; set at compile time, lazily, or later
static HIGH_SCORE: SingletonMutex<u32> = SingletonMutex::new(0);
*HIGH_SCORE.get_mut() = 42;
```

### Windows, GPU and an engine (experimental: `hexga_event_loop`, `hexga_graphics`, `hexga_engine`)

```rust
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    let mut offset: float = 0.0;

    loop {
        let frame = AppLoop.next_frame().await;
        offset += frame.dt.secs();

        let corner = |i: float| (Angle::FULL / 3. * (i + offset)).to_vec2(0.8).with_z(0.);
        let triangle = [
            Vertex::new().with_position(corner(0.0)).with_color(Color::RED),
            Vertex::new().with_position(corner(1.0)).with_color(Color::GREEN),
            Vertex::new().with_position(corner(2.0)).with_color(Color::BLUE),
        ];
        Draw.geometry(&triangle, &[0, 1, 2]);
    }
}
```

A spinning triangle, macroquad style, built on `winit` and `wgpu`
([examples/single_main.rs](experimental/hexga_engine/examples/single_main.rs)).
Very early: expect big changes.

---

## Built to be extended

Every crate is built around small traits. Implement one for your own type, and you get everything built on top of it.

### Your own math type

```rust
use std::ops::*; // the operators that `#[math_vec]` implements

#[math_vec]
#[repr(C)]
pub struct Damage<T> {
    pub physic: T,
    pub magic: T,
    pub fire: T,
}

let sword = Damage { physic: 10, magic: 0, fire: 2 };
let ring = Damage { physic: 0, magic: 5, fire: 1 };
let total = sword + ring;                                // operators, component wise

let taken = (total - Damage::splat(4)).max(Damage::ZERO); // min, max, clamp, abs...
assert_eq!(taken, Damage { physic: 6, magic: 1, fire: 0 });

let precise: Damage<f32> = taken.cast_into();            // casts, serde, conversions to arrays...
```

> For now, the code generated by `#[math_vec]` also reads a `serde` feature of *your* crate:
> add `[features] default = ["serde"]` and `serde = []` to your `Cargo.toml`.

`Vector`, `Rectangle` and the colors are made the same way: your types are as first-class as the built-in ones.

### Your own collection

Implement `Get`, and you get `get_or_panic`, `is_index_valid`... and every function that is generic over collections,
even behind a lock or a `RefCell`.

```rust
#[derive(Clone, Copy)]
pub enum Day { Mon, Tue, Wed, Thu, Fri, Sat, Sun }

pub struct Week<T>(pub [T; 7]);

impl<T> CollectionIndex<Day> for Week<T> {
    type Output = T;
    type Ref<'a> = &'a T where Self: 'a;
}
impl<T> Get<Day> for Week<T> {
    fn get<'a>(&'a self, day: Day) -> Option<&'a T> where T: 'a {
        self.0.get(day as usize)
    }
}

/// Generic code accepts it, like any other collection
fn monday<C: Get<Day, Output = u32>>(week: &C) -> u32 {
    *week.get_or_panic(Day::Mon)
}

let hours = Week([8, 8, 8, 8, 7, 0, 0]);
assert_eq!(*hours.get_or_panic(Day::Fri), 7);
assert!(hours.is_index_valid(Day::Sun));
assert_eq!(monday(&hours), 8);

let shared = std::sync::Mutex::new(hours);
assert_eq!(monday(&shared.lock().unwrap()), 8); // through a lock guard
```

### Your own behaviour, for groups too

```rust
pub struct Cooldown {
    pub left: Time,
}
impl Updatable for Cooldown {
    fn update(&mut self, dt: Duration) {
        self.left -= dt;
    }
}

let mut cooldowns = vec![Cooldown { left: 2.secs() }, Cooldown { left: 5.secs() }];
cooldowns.update(1.secs());  // a slice of `Updatable` is `Updatable`...

let mut shield: Option<Cooldown> = None;
shield.update(1.secs());     // ...and so is an `Option` (`None` does nothing)
```

### Add your own methods to `Fs`, `Draw`, `Log`...

`Fs`, `Log`, `Assets`, `Draw`, `Input`... are not modules: they are zero-sized values.
So anyone can add methods to them, with a trait:

```rust
/// Your own helpers, called like methods of `Fs`
pub trait SaveSlots {
    fn save_slot<T: Save>(self, slot: u32, value: &T) -> FileResult;
}
impl SaveSlots for Fs {
    fn save_slot<T: Save>(self, slot: u32, value: &T) -> FileResult {
        value.save(format!("saves/slot_{slot}.ron"))
    }
}

Fs.save_slot(1, &vec![1, 2, 3])?;
```

### Swap a strategy, keep the behaviour

Choices are zero-sized type parameters: they cost nothing at runtime,
and changing a storage changes the speed, never the behaviour.

```rust
use hexga::{compress::CompressIndexedHash, generational::gen_seq::GenSeq, spatial::SerdeGrid};
use std::num::Wrapping;

// The same grid, saved with a palette of its unique values (here the JSON goes from 13.4 kB to 9.3 kB)
let map = Grid2::from_fn(vec2i(32, 32), |p| if p.y < 8 { "water" } else { "grass" });
let smaller = map.with_serde::<SerdeGrid<CompressIndexedHash>>();

// The same infinite grid, stored in a hash map instead of chunks
let mut sparse = InfiniteGrid::<char, 2, InfiniteStorageHashMap>::new();

// Generations that wrap instead of saturating
let mut particles = GenSeq::<f32, Wrapping<u8>>::new();
```

The size of the numbers is a choice too: `int`, `uint` and `float` (and so `Vec2`, `Rect2`, `Time`, `Angle`...)
switch to 64 bits with one feature flag (see [Feature flags](#feature-flags)).

### And more

- **Your own file system:** implement `FileSystemDynRead` (and `FileSystemDynWrite`), and use it everywhere `Fs` is used:
  `save`, `load`, assets, sandboxes, tracing (`FsPrint`, `FsLog`).
- **Your own logger:** implement `Logger`, and install it with `hexga_log::set_logger`.
- **Your own grid layout, formatting or encoding:** a grid takes them as zero-sized markers. This is how `Image` reuses `Grid`.
- **Your own handler:** a game, a scene and a widget are all an `EventHandler<E>`: composing them is forwarding events.

---

## Pick your crates

`hexga` re-exports everything except the multimedia crates. You can also depend on a single crate.

| Area | Crates |
|---|---|
| Math | `hexga_math` (vectors, rectangles, matrices, angles, easing), `hexga_number` (number traits, casts), `hexga_typedef` (`int`, `float`) |
| Data structures | `hexga_spatial` (grids, infinite grids, spatial indexes), `hexga_generational` (generational arena), `hexga_array_vec`, `hexga_bit_set`, `hexga_bit_flags` |
| Files | `hexga_io` (file systems), `hexga_encoding` (formats, data URLs), `hexga_asset` (assets), `hexga_compress` (palette compression) |
| Media | `hexga_image` (colors, images, animations), `hexga_time` (time and durations) |
| Foundations | `hexga_core` (shared traits), `hexga_log`, `hexga_guard`, `hexga_singleton`, `hexga_event`, `hexga_async`, `hexga_map_on` (macros), `hexga_utils` |
| Multimedia (experimental) | `hexga_event_loop` (window, input), `hexga_wgpu` and `hexga_graphics` (GPU), `hexga_engine` |

## Feature flags

| Flag | Default | Effect |
|---|---|---|
| `serde` | on | Serialization for every type. |
| `int_are_32_bits` / `int_are_64_bits` / ... | 32 | What `int` and `uint` are. Choose exactly one. |
| `float_are_32_bits` / `float_are_64_bits` / ... | 32 | What `float` is. Choose exactly one. |
| `log_env` | on | Log to `env_logger` natively, and to the browser console on the web. |

```toml
# 64-bit precision everywhere
hexga = { version = "0.0.12-beta.2", default-features = false, features = ["serde", "int_are_64_bits", "float_are_64_bits"] }
```

## Status

- **Experimental.** Everything is `0.0.x-beta`: the API changes often.
- **Rust 1.100 or later:** the allocator trait implementations need it.
- **Mostly written by hand,** see [llm_ai_disclamer.md](llm_ai_disclamer.md).
- **Rust Analyzer:** HexGa is heavily trait-based. For better completions, raise
  `rust-analyzer.assist.termSearch.fuel` and `rust-analyzer.completion.termSearch.fuel`.
- **Design notes:** [SKILLS.md](SKILLS.md) explains the patterns and the decisions behind the crates.

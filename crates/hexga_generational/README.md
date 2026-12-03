🚧 **Warning: Experimental Crate!** 🚧

This crate is currently in **beta** and **experimental**.
It is subject to **breaking changes** in future releases.
Use it at your own risk, and keep in mind that the API may change in future versions.

## Inspiration

This crate was mainly inspired by
- RustConf 2018 - Closing Keynote - Using Rust For Game Development by Catherine West <https://youtu.be/aKLntZcp27M>
- The SlotMap data structure <https://crates.io/crates/slotmap>. If you're looking for a more widely used and established crate in the Rust ecosystem, you may want to check it out as well.


## HexGa Generational

Provides `GenVec`, a generational index-based vector for efficient element storage and retrieval, ideal for MAS (Multi-Agent System), where each agent can be removed at any time and has references to other agents.

Provides a stable `GenID` for each inserted element.

- `insert()` in O(1)
- `get()`/`get_mut()` in O(1), (no hashing)
- `remove()` in O(1)
- iteration over elements O(<max_slot_capacity>) >= O(N).

A `GenID` is just a pair of integer `(index : usize, generation : Gen)`, where you choose the precision of the Generation.

By default `GenVec<T>` and `GenID<T>` use a `u32` generation, but you can change it by using the full types `GenSeq<T, Gen>` and `GenIDOf<T, Gen>`.

Contrary to [slotmap](https://crates.io/crates/slotmap),
once the generation reach the max value, the slot of a `GenVec<T>` will be saturated and can't be reused by default.
(Read the `#Choose your policy !` for more information!)


## Example

```rust
use hexga_core::prelude::*;         // `enemy.get(&entities)` comes from the `IndexID` trait
use hexga_generational::prelude::*; // or `use hexga::prelude::*;` with the `hexga` crate

let mut entities = GenVec::new();
let enemy = entities.insert("zombie");

assert_eq!(enemy.get(&entities), Some(&"zombie"));
assert_eq!(entities.get(enemy), Some(&"zombie"));
assert_eq!(entities[enemy], "zombie");

entities.remove(enemy); // the key is no longer valid
assert!(entities.get(enemy).is_none()); // the value doesn't exist

entities.insert("slime");
entities.insert("skeleton");

for (id, entity) in entities
{
    println!("{:?} => {}", id, entity)
}
```

## Choose your policy !

By default, slots have a saturated behavior. This means that once the generation reaches the maximum index, the slot becomes invalid and will not be reused.

Inside this crate, `GenVec<T>` is a type alias for `GenSeq<T, u32>`, stored in a `Vec`. To modify the policy, you can use the more general type, `GenSeq<T, Gen>`, with `GenIDOf<T, Gen>` for its keys:

- `GenSeq::<T, u32>` for a saturating generation approach (by default, the same type as `GenVec<T>`)
- `GenSeq::<T, Wrapping<u8>>` for a wrapping generation approach (This means that after many insertions and deletions, there is a small chance that an invalid key could become valid again and point to an unintended element. (`u8::MAX` in this case))

```rust
use hexga_generational::{gen_id::GenIDOf, gen_seq::GenSeq};
use std::num::Wrapping;

let mut particles = GenSeq::<&str, Wrapping<u8>>::new();
let spark: GenIDOf<&str, Wrapping<u8>> = particles.insert("spark");
assert_eq!(particles[spark], "spark");
```

`GenSeq<T, Gen, C>` is also generic over its storage `C`: `GenVec<T>` uses a `Vec`, `GenView<'a, T>` and `GenViewMut<'a, T>` borrow a slice, and `GenArrayVec<T, N>` uses a fixed capacity array (no heap allocation).

## Use case

GenVec are ideal for MAS (Multi-Agent System), where each agent can be removed at any time and has references to other agents.

This is great for stuff like simulation, video game, ECS...

## Main Hexga crate

Check `hexga` : <https://crates.io/crates/hexga> if you are interested in a quick start, it regroup multiple hexga crates.
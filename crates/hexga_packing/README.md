🚧 **Warning: Experimental Crate!** 🚧

This crate is currently in **beta** and **experimental**.
It is subject to **breaking changes** in future releases.
Use it at your own risk, and keep in mind that the API may change in future versions.

# HexGa Packing

Rectangle packing: find, in a bigger rectangle, a place for smaller ones. For a texture atlas, a sprite sheet, a lightmap...

- `RectAllocator<T, N>`: the policy, in `N` dimensions (rectangles, boxes...) with positions of type `T`. It is an allocator like the
  memory ones of `hexga_core`: `AllocFromLayout<Vector<T, N>>` (the layout is the size) and `DeallocFromLayout` (the pointer is a
  `PackID`: the position, and the index of the packer). A rectangle never moves nor changes while it is allocated.
- `GuillotineAllocator`: cuts the free space in two each time a rectangle is placed. Good for rectangles of different sizes.
  An adaptation of [guillotiere](https://github.com/nical/guillotiere), see the credits.
- `ShelfAllocator`: fills rows (shelves). Simple and fast, good for rectangles of similar heights (glyphs, tiles...).
- `Packers`: a `Vec` of packers (the policy of your choice). An allocation tries the newest first, then the older ones, and
  adds a new packer when none has room. A packer is removed when it is empty. Their size is a `PackerSize`: a `Vector` chosen
  at runtime, or known at compile time (`Fixed`, `Square`).
- `Pages`: what packs its rectangles in pages of the same size that come and go (`page_size`, `page_len`): `Packers`, and the
  texture atlas of a graphics library.

None of them knows what the rectangles are: it only tells where they are. The positions are the ones of an integer rectangle,
starting at `(0, 0)`.

```rust
use hexga_math::prelude::*;
use hexga_packing::prelude::*;
use hexga_packing::GuillotineAllocator;

let mut atlas = GuillotineAllocator::from(vec2i(256, 256));
let packed = atlas.alloc_layout(vec2i(16, 8)).unwrap();
assert_eq!(packed.rect.size, vec2i(16, 8));

// Later: the place is free again.
atlas.dealloc_layout(packed.id(), packed.rect.size).unwrap();
// Nothing is left: the whole rectangle is available again.
assert!(atlas.alloc_layout(vec2i(256, 256)).is_ok());
```

To use another policy, implement `AllocFromLayout` and `DeallocFromLayout` (with `PackError`), `GetSize`, `Default` and
`From<Vector<T, N>>`: `RectAllocator` is then implemented for it, and `Packers` is generic over it.

## Credits

`GuillotineAllocator` is an adaptation of the guillotine allocation of
[guillotiere](https://github.com/nical/guillotiere) by Nicolas Silva ([nical](https://github.com/nical)): the idea of cutting the
free space with guillotine cuts, picking the best fitting free rectangle, and merging the free neighbors back when a rectangle is
freed, is theirs. Many thanks for their work.

What is adapted here: the allocator is generic over the type of the positions and the number of dimensions, and it is a
`RectAllocator` (the allocation traits of `hexga_core`). It keeps its free rectangles in a plain list, so it is simpler and slower
than guillotiere, which should be preferred for a big number of allocations.

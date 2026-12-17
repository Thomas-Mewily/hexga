🚧 **Warning: Experimental Crate!** 🚧

This crate is currently in **beta** and **experimental**.
It is subject to **breaking changes** in future releases.
Use it at your own risk, and keep in mind that the API may change in future versions.

# HexGa Spatial

Spatial containers in N dimensions (2d, 3d, 4d, ... nd):

- `Grid`: a value for each cell of a rectangle, stored in a vector.
- `InfiniteGrid`: a value at any position (an empty position has none), stored in chunks by default
  (`InfiniteStorageChunk`, `InfiniteStorageHashMap`, `InfiniteStorageSpanningFromOrigin`).
- `Spatial`: entities (a rectangle and a value) with an id, quickly found in a rectangle.
- `SpatialLayers` (or `SpatialLayersOf` with any container: a `Vec`, an array, a `HashMap`...): several spatials seen as one.
- `SpatialIntFloat`: a spatial with integer coordinates and one with float coordinates, seen as one.

They share the same interface: a query is a view, cropped to a rectangle (`Crop`), then iterated (`IntoIterator`).
`ISpatialGetView` gives a read only view, `ISpatialGetViewMut` a view whose values can change, and `ISpatialGetViewMove`
(the entities only, a grid cell can't move) a view whose hitboxes can change too: a moved entity is updated in the index
when its entry is dropped. A value comes as a `SpatialEntry`: its key (a position, an id), its hitbox, its bounding box, and the value.
See the examples: `cargo run -p hexga_spatial --example grid` (or `infinite_grid`, `spatial`), and the ones with a window:
`visual_spatial`, `visual_layers`, `visual_int_float`, `visual_platformer` (spatials inside spatials)...

```rust
use hexga_math::prelude::*;
use hexga_spatial::prelude::*;

let grid = Grid2::from_fn(vec2i(3, 2), |p| p.x + 10 * p.y);
assert_eq!(grid[vec2i(2, 1)], 12);

// The common functions of `hexga_math` (`min`, `max`, `abs`, `clamp`...) work on grids, component wise
let max = grid.max(Grid2::new_uniform(vec2i(3, 2), 11));
assert_eq!(max[vec2i(0, 0)], 11);
assert_eq!(max[vec2i(2, 1)], 12);
```

A grid implements the `Map` / `MapInto` / `MapZip` / `MapZipInto` traits of `hexga_math`,
so the same common functions work on grids, vectors, colors...

## Quick start with the prelude

- `Grid1`, `Grid2`, `Grid3` and `Grid4` (or `Grid<T, N>`) are indexed by vectors of `int` (`Vec2i`, `Vec3i`...) by default.

## More advanced type

If you need more control, the grid has a more generic base type: `GridOf<T, Idx, N, B, F, S, A>`.

- `Idx`: the indexing precision (`int` for `Grid`).
- `A`: the allocator.

The memory layout, the formatting and the encoding are customizable with zero-sized marker types, that are not stored:

- `B`: the bijection between a position and the index of its value in memory (`BijectionVectorToUsize` by default, `RowMajorYDown` for images).
- `F`: how the grid is formatted (`Debug`, `Display`...).
- `S`: how the grid is serialized, saved and loaded.

## Main Hexga crate

Check `hexga` : <https://crates.io/crates/hexga> if you are interested in a quick start, it regroup multiple hexga crates.

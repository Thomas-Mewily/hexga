# Spatial: known problems and limitations

Problems and limitations still in `hexga_spatial` (and around it) after the LLM sessions. Most important first.

## Bugs

- **`OriginStore` (infinite grid, 2D): `try_insert(int::MAX, ...)` panics with a capacity overflow.**
- **`NaNValue::is_nan` (hexga_number) is always `false`**: it compares with `NAN`, and a NaN is equal to nothing.
  `IsFinite` was added instead (and is used by the spatial), but `is_nan` itself is not fixed.

## Overflow contracts (integers)

- The rectangle around **every** entity must fit in `P` (like `SpatialEntitiesOf::bounding_box`): the trees compute
  their boxes in `P`. An overflow panics in debug and wraps in release.
- `SpatialTreeBi` with a signed integer: the entities must be within half of its range (the middle of a box).
- `SpatialTreeR`: the mean size of a box (`floor(Σ size / N)`) can't overflow when the box fits; nothing else to fear.
- `SpatialHashGridPolicyConst<SIZE>` is converted to `P` with an `as` cast: wraps when `SIZE` doesn't fit
  (`SpatialHashGridPolicyConst<1000>` with `u8`).
- `HashGridIndex::cell_rect` can overflow for a far (clamped) cell: only for debugging / drawing.

## Accelerations

### Hash grid (`SpatialHashGrid`, `SpatialHashGridRuntime`, `SpatialHashGridAdaptive`)

- The cells are clamped to `±2^62`: far entities share the border cells (correct, but slow there).
- An entity spanning more than `MAX_CELLS = 256` cells is checked by **every** query.
- A query can give the same candidate many times (an entity in many cells): the spatial removes the duplicates.
- An integer cell size can't be fractional (`SpatialHashGridPolicyRuntimeOf::new(2.5)` for `int` is impossible: use a float).

### Adaptive hash grid (`SpatialHashGridAdaptive<EVERY>`)

- Re-evaluated every `max(EVERY, len / 2)` changes (insert / remove / move), **never on queries**: a world that never
  changes keeps its size.
- Each evaluation costs `O(cells touched by every entity)` with a `HashSet`, for 3 sizes (current, half, double):
  a spike, not incremental.
- Only `×2` / `÷2` per evaluation: from a bad start, it takes `log2(ratio)` evaluations to converge.
- The cost model assumes queries about the size of an entity (`cells touched × (entities per cell + 1) + big`).
  Switches only when 10% better.
- Keeps a copy of every rectangle (memory) to be rebuilt.

### `SpatialAdaptive<EVERY>` (chooses between adaptive hash grid, `TreeBi`, `TreeR`)

- At each evaluation (every `max(EVERY, len / 2)` changes), **builds the two other structures from scratch**:
  `O(n log n)` spike. Never re-evaluated on queries either.
- The work is measured on at most 64 queries **the size of some entities** (not the real queries), counting cells,
  nodes and entities looked at. The cost of updates (moves) is not measured, nor the query / update ratio.
- Switches when 20% better (arbitrary). Starts with `TreeR`. Keeps a copy of every rectangle.
- Only `EVERY` can be chosen: the structures inside use their default policies (`SpatialHashGridPolicyAdaptive`
  with `EVERY = 256`, `SpatialTreeBiPolicyConst<8, 16>`, `SpatialTreeRPolicyConst<8>`), and the 64 samples and the
  20% are constants.
- Observed: small uniform entities → hash grid, very different sizes → `TreeR`, stacked entities → `TreeBi`.

### `SpatialTreeBi` (orthtree)

- An entity crossing the middle of a big box stays in it: checked by every query touching that box.
- `2^N` children per box: bad for a big `N`.
- The root is rebuilt around every entity when too many are outside of it: an `O(n log n)` spike.

### `SpatialTreeR` (R-tree)

- Uses the **mean size** of the boxes instead of their area (to compute in `P` without overflow, and to handle flat
  boxes): differs from Guttman's original heuristics, quality not benchmarked against it.
- `remove` searches the whole tree when the rectangle doesn't lead to the entity (rounded differently): `O(n)`.

### `SpatialAccelerationDefault`

- Opaque wrapper, currently `TreeR` (`type Inner` in `acceleration/default.rs`). Its index can't be inspected
  (no structure to draw).

## Nearest neighbors (`nearest`, `nearest_mut`, `nearest_move`, `into_nearest`, `view.into_nearest`)

- One generic search for every acceleration (a square around the point, doubling): no best-first search specialized
  for the trees, nor rings of cells for the hash grid. Each doubling queries the index again (the entities already
  found are skipped with a `HashSet`).
- The first square is the size of the first entity (by slot): far from the point or with entities of very different
  sizes, it takes a few more doublings.
- The distance is squared and Euclidean, in `P`: it saturates for small integers (`i8`, `u8`, `i16`, `u16` with
  coordinates about 100 apart), then the saturated ones come by slot. No other metric (Manhattan, Chebyshev).
- When the square gets larger than `P` can hold (more than half the range of a signed integer), every entity is
  checked once (`O(slots)`).
- The mutable and moving versions (and the mutable views) keep the slots given in a `HashSet`
  (`GenSeqDisjointMut`): one allocation per iteration.

## Views

- Each query of a view still allocates a `Vec` of candidates (sorted, deduplicated).
- The crop logic leaks into `SetRectangle` (hexga_math): `SetRectangle::set_rect_cropped` is the hook called by
  `Crop` (the blanket impl), overridden by the spatial views (to stay empty after a crop outside of them) and the
  infinite grid views (the first crop isn't intersected with the whole space).
- The rectangle of a view before a crop is still `whole_space()` (`[MIN / 2, MIN / 2 + MAX]`): reading it
  (`view.rect()`) gives half the range of a signed integer. The crops and the queries are not limited by it anymore.

## API / genericity

- `SpatialScalar` now requires `IsFinite` (hexga_number): a custom scalar type must implement it.
- The runtime policies of the trees are not checked: `SpatialTreeBiPolicyRuntime::new(0, 10_000)` is accepted (every
  box splits until the depth limit, with a recursion that deep), and `SpatialTreeRPolicyRuntime::new(0)` silently
  behaves like `2`. Only the hash grid checks its size (positive and finite, or it panics).
- `SpatialHashGridPolicyOf::set_cell_size` exists on every hash grid policy but does nothing for the constant and
  runtime ones (only the adaptive one uses it).
- `GetOrInsert` (hexga_core) needs `K: Clone` and does a lookup, an insertion, then another lookup.
- No benchmark compares the accelerations: only the visual example
  (`cargo run -p hexga_spatial --example spatial_acceleration --release`) and the tests (which check correctness, not speed).

## Example (`crates/hexga_spatial/examples/spatial_acceleration.rs`)

- Only type-checked after the last changes, not run.
- Duplicates the "rectangle in the index" logic of the spatial (the margin of a moving entity) to count and draw it.
- The engine has a pre-existing "overflow evaluating requirement" warning.

## Housekeeping

- Unused dependency `hexga_utils` in `crates/hexga_spatial/Cargo.toml`.
- Pre-existing broken doc links in `hexga_spatial`: `Hitbox` (`ispatial.rs`), `SaveAs` / `LoadAs` (`grid/grid.rs`),
  a link to the private module `ispatial` (`grid/igrid.rs`).
- `cargo check --all-features` doesn't work on the workspace: the typedef features conflict (use the defaults or
  `--features serde`).

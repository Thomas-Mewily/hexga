# Spatial: the improvements discussed (missing_improve.md, priorities 1 → 5)

## Context

`crates/hexga_spatial/src/spatial/llm_md/missing_improve.md` lists what the spatial API is missing. The user asked to
implement "the change we discuss": the 5 priorities at the end of that file. Today a `SpatialEntitiesOf` can only
answer "which entities overlap this rectangle" (`view().crop(rect)`, `query_point`). Games need ray casts, sweeps,
nearest neighbors and the collision broad phase, and the example does the sweep by hand (`free_move`,
`crates/hexga_spatial/examples/spatial_acceleration.rs`). Two performance problems are also known: mutable views walk every
slot (`Walk`), and every query allocates.

Same rules as before: generic over every `P: SpatialScalar` (ints and floats, no f32/f64 hardcoded; integer overflow is
allowed, documented as a contract), no `pub(crate)` widened to `pub`, serde enums snake_case, trait impls preferred, no
acceleration marker in a prelude. Every phase ends with its tests and an update of `llm_md/problem.md` (and its
entry marked done in `missing_improve.md`).

## Shared design: default methods in `SpatialIndex`, specialized later

Every new query gets a **default method in `SpatialIndex`** (`acceleration/mod.rs`) built on `query`, so all 6
accelerations (and `SpatialIndexDefault`, `AdaptiveIndex` which delegate) support it at once and give the same
results. The fast versions override the default in the tree/grid files. The entity-level API (keys, true rectangles,
ties broken by slot) lives in `SpatialEntitiesOf` (`spatial/entities.rs`), as for `query_point`.

The index only knows the **indexed** rectangles (grown by the speed margin): the index gives candidates, and
`SpatialEntitiesOf` tests the **true** rectangle (`self.rect(...)`), exactly like `candidates` + `overlaps` today.

## Phase 1: ray casting and box sweep

New file `spatial/ray.rs`, re-exported by `spatial/mod.rs`. `Ray` is a shape, not an acceleration marker, so it can
go in the prelude next to the other shapes (check what the prelude exports first).

- `Ray<P, N> { origin: Vector<P,N>, direction: Vector<P,N>, range: RayRange }` with `RayRange { Segment, HalfLine, Line }`
  (`t` in `0..=1`, `0..`, `..`) and the constructors `Ray::segment(from, to)`, `Ray::half_line(origin, dir)`, `Ray::line(...)`.
- **`t` stays generic as a ratio** `RayTime<P> { num: P, den: P }` (`den > 0`), compared by cross-multiplying
  (`Ord` impl), with `RayTime::get() -> P` (a division: truncated for integers). Exact for integers, no float needed;
  overflow contract like the rest.
- Slab test `ray_enters(ray, rect) -> Option<RayTime<P>>` (the entry `t`, clamped to the range; `0` when the origin is
  inside; an axis with `direction == 0` is a test of the origin on that axis). In `spatial/ray.rs`, unit tested alone.
- `SpatialIndex::ray(&self, ray, bounds: Rectangle, candidate: &mut dyn FnMut(usize))` default: the bounding box of the
  segment, or of the half line / line clipped to `bounds` (the bounding box of the entities), then `query`.
- `SpatialEntitiesOf`:
  - `raycast(ray) -> Vec<RayHit<K,P>>` sorted by `(t, slot)`; `RayHit { key, t: RayTime<P> }`;
  - `raycast_first(ray) -> Option<RayHit>` and `raycast_first_filtered(ray, filter: impl FnMut(key, &E) -> bool)` (to skip
    the caster itself).
- **Box sweep** `sweep(rect, delta, filter) -> Option<SweepHit { key, t, axis }>`: a ray from `rect.pos` along `delta`
  (segment) against each candidate grown by `rect.size` (Minkowski sum: `pos - size_moving`, `size + size_moving`);
  `axis` = the axis of the entry (the normal, for bouncing). Rectangles already overlapping at `t = 0` are skipped when
  they separate (same rule as `free_move`: only the ones ahead count), so an entity can leave an overlap.
- Specialized (same phase, after the default passes the tests):
  - `TreeRIndex` / `TreeBiIndex`: best-first, a `BinaryHeap` of nodes keyed by their entry `RayTime`, stop when the next
    node starts after the best hit (`raycast_first`); `ray` gives the candidates of the nodes the ray enters.
  - `HashGridIndex`: walk the cells along the ray (Amanatides & Woo), using `cell_of_with` for the start cell; the big
    entities are always candidates.
- Example: replace the hand written `free_move` by `world.sweep(...)` (one axis at a time stays, so the bounce logic is
  unchanged), and draw a ray from the mouse (the first hit highlighted) if the example has mouse input; otherwise skip.

## Phase 2: nearest neighbors

- Distance point → rectangle per axis (`0` inside), combined by a **metric policy**, named like the others:
  trait `SpatialMetric { fn distance<P, N>(delta: Vector<P,N>) -> P }` with `SpatialMetricEuclideanSquared` (default,
  squared so no root and no float), `SpatialMetricManhattan`, `SpatialMetricChebyshev` (zero sized markers,
  in `spatial/metric.rs`). Also distance node box → point for the trees.
- `SpatialIndex::nearest(&self, point, bounds, visit: &mut dyn FnMut(usize) -> ControlFlow)` default: query a square
  around the point, doubling its half size until `k` entities are found inside the ball it contains, or `bounds` is
  covered. Start size: the mean size of the entities (`bounds` / count) or `1` for integers.
- `SpatialEntitiesOf`:
  - `iter_by_distance::<Metric>(point)`: a lazy iterator of `(key, &E, distance)`, ties by slot;
  - `nearest(point)`, `k_nearest(point, k) -> Vec` built on it (with the default metric; `_with::<Metric>` variants).
- Specialized: best-first with a `BinaryHeap` keyed by the node distance for `TreeRIndex` / `TreeBiIndex` (the iterator
  then really is lazy); rings of cells for the hash grid.

## Phase 3: all overlapping pairs

- `SpatialIndex::for_each_pair(&self, pair: &mut dyn FnMut(usize, usize))`: candidate pairs, maybe twice, maybe not
  overlapping. Default: one `query` per entity of the index, keeping `a < b` (needs the indexed rects: the default
  takes them as a parameter `rects: &dyn Fn(usize) -> Option<Rectangle>` from `SpatialEntitiesOf::indexed`).
- Specialized: hash grid (pairs inside each cell, and big × everyone), TreeR / TreeBi (a dual traversal of the tree
  against itself, node pairs whose boxes overlap).
- `SpatialEntitiesOf::for_each_overlapping_pair(|a: (K, &E), b: (K, &E)|)`: each true overlapping pair **once**, sorted
  by `(slot a, slot b)` for determinism (collect, sort, dedup, then test the true rectangles).
- While here, the small ones from the file: `any(rect) -> bool`, `count(rect)`, `first(rect)` on the immutable view.

## Phase 4: mutable views in O(results), no allocation per query

- `crates/hexga_generational/src/gen_seq.rs`: a new public, safe method on `GenSeq` where `C: AsMut<[Entry]>`:
  `iter_mut_from_indexes(&mut self, indexes: I) -> impl Iterator<Item = (GenIDOf, &mut T)>` where the indexes must be
  **strictly increasing** (checked: an index not greater than the previous one ends the iteration, or panics; choose
  panic with a clear message). Implemented with `split_at_mut` on the slice (safe, no `unsafe`): each step splits off
  the rest after the current index. Vacant slots are skipped. Unit test in hexga_generational.
- `spatial/entities/ispatial.rs`: replace `Walk` with it for `SpatialEntitiesIterMut` and `SpatialEntitiesIterMove`;
  remove the duplicated candidate logic in `ViewMut::into_iter` (one private fn returning the sorted slots).
- No allocation: `SpatialEntitiesOf` gets a scratch `RefCell<Vec<usize>>` (not serialized, not compared, `Clone` gives
  an empty one) reused by `candidates`; the iterators that own the slots take the buffer out and give it back on drop.
  If `RefCell` in a `Sync` type is a problem (check whether `SpatialEntitiesOf` must be `Sync` anywhere, e.g. the
  engine), keep the allocation for the immutable view and use the buffer only for the `&mut self` paths.

## Phase 5: bulk operations

- `SpatialIndex::bulk_insert(&mut self, items: &[(usize, Rectangle)])` default: insert one by one. `TreeRIndex`
  overrides it with Sort-Tile-Recursive (sort by center on each axis in turn, fill leaves of `max_children`, build
  upward). `AdaptiveIndex` uses it in `build_like`.
- `SpatialEntitiesOf`:
  - `Extend` / `FromIterator` / `from_entities` go through `bulk_insert` (one index call);
  - `set_rects(iter of (key, rect))` / `move_many`: applies the moves; when more than half of the entities moved,
    `clear` + `bulk_insert` instead of `moved` each. This is the second phase of the parallel move described in the
    md (the first phase, the parallel compute, stays user code);
  - `retain(|key, &mut E| -> bool)`.

## Critical files

- `crates/hexga_spatial/src/spatial/acceleration/mod.rs` — new default methods of `SpatialIndex`.
- `acceleration/tree_r.rs`, `tree_bi.rs`, `hash_grid.rs` — the specialized versions; `default.rs`, `adaptive.rs` — delegate
  every new method (or the speed of the override is lost behind the wrapper).
- `crates/hexga_spatial/src/spatial/entities.rs` — the entity-level API, the buffer, bulk ops.
- `crates/hexga_spatial/src/spatial/entities/ispatial.rs` — views without `Walk`, `any`/`count`/`first`.
- New: `spatial/ray.rs`, `spatial/metric.rs`; `spatial/mod.rs` to declare them.
- `crates/hexga_generational/src/gen_seq.rs` — `iter_mut_from_indexes`.
- `crates/hexga_spatial/src/spatial/tests.rs`, `crates/hexga_spatial/examples/spatial_acceleration.rs`, `llm_md/problem.md`.

## Reused

- `overlaps`, `contains`, `rect_union` (`crates/hexga_spatial/src/utils.rs`); `bounding_box`, `candidates`,
  `indexed_rect` (`entities.rs`); `cell_of_with` / `range_with` (`hash_grid.rs`); the node boxes walked by
  `for_each_box` (trees); `with_inner!` (`adaptive.rs`); `Get`/`GetMut` trait impls; the `Lcg` and `ids_in` helpers and
  the `test_every_acceleration!` macro (`tests.rs`).

## Verification

- Tests, for every acceleration through `test_every_acceleration!`, compared with `SpatialLinear` as the reference
  (as `every_acceleration_gives_the_same_results` does), in 2D and 3D, with `f32`, `f64`, `i32`, `i64`, `u32`:
  - ray: segment / half line / line, an axis-parallel ray (`direction` 0 on an axis), origin inside a rectangle, sorted
    by `t`, `raycast_first` equals the first of `raycast`; sweep: stops when touching, leaves an overlap, gives the axis;
  - nearest: `k_nearest` equals a brute force sort by `(distance, slot)` for each metric; empty spatial; `k > len`;
  - pairs: equals the brute force `O(n²)` pairs, each once;
  - views: `view_mut` / `view_move` on a crop of a big world give the same entities as before (and a test that the
    iterator of `gen_seq` rejects unsorted indexes);
  - bulk: a spatial built with `extend` answers like one built by `insert`; `move_many` with few / most moved; `retain`.
- Commands: `cargo test -p hexga_spatial --lib`, `cargo test -p hexga_generational`, `cargo test -p hexga_number`,
  `cargo check --workspace --all-targets`, `cargo check -p hexga_spatial --example spatial_acceleration` (check only: never build
  while the user's `spatial.exe` runs).
- Phases are independent and merge-able one by one; stop and report after each phase if a test against `SpatialLinear`
  disagrees.

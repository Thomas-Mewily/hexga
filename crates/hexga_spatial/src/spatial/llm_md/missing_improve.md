# Spatial: what is missing, what to improve

An answer to `missing_improve_human.md`. Your ideas first, then what I would add. Most useful first in each part.

## Your ideas

### Ray casting: segment, half line, line

Worth it, and the three are one feature: a ray `origin + t * direction` with a range of `t`.

- Segment: `t` in `0..=1`. Half line: `0..`. Line: `..`. One type (`Ray { origin, direction, range }`), three
  constructors.
- Results **sorted by `t`** (the entry point in each rectangle), with `first_hit` stopping at the first one: the most
  common use.
- `t` is a fraction: for an integer `P`, either restrict ray casting to floats (`P: Float`), or compute `t` as a ratio
  (numerator, denominator) in `P` to stay generic (comparing ratios by cross-multiplying, overflow contract as usual).
- Works with every acceleration at once with a default method in `SpatialIndex`: query the bounding box of the segment
  (for a half line or a line, clipped to the bounding box of the entities), then test each candidate. Correct, but
  slow for a long diagonal ray. Then specialize:
  - hash grid: walk the cells along the ray (Amanatides & Woo DDA), stop at the first hit;
  - trees: visit the nodes in the order the ray enters them (a heap keyed by the entry `t`), stop when the next node
    starts after the best hit.
- **Also add the box sweep**: moving a rectangle along a vector, the first contact (`sweep(rect, delta) -> t`). It is a
  ray against the rectangles grown by the moving one (Minkowski sum). For games it is more useful than the ray itself:
  the example does it by hand (`free_move`, one axis at a time).

### Iterating by closest neighbor

Worth it too: `nearest(point)`, `k_nearest(point, k)`, and a lazy `iter_by_distance(point)` (the others are built on it).

- Distance from a point to a rectangle: `0` inside. Compare squared distances in `P` (overflow contract for integers),
  no `f64`.
- The metric could be a policy: Euclidean, Manhattan, Chebyshev (the last two never overflow by squaring, nice for
  integer grids).
- Ties broken by slot, for determinism.
- Default method for every acceleration: query a square around the point, doubling its size until `k` entities are
  found inside the circle it contains (or the bounding box of the entities is covered).
- Specialized: best-first search with a `BinaryHeap` keyed by the distance to each node box (trees: the classic way,
  very fast), rings of cells around the point for the hash grid.

### Deterministic iteration

**Already the case for the same history of operations**: a view gives the entities **by slot** (the candidates of the
index are sorted and deduplicated, then walked in slot order). So the same operations give the same order, and the
same for every acceleration (the `HashMap` order of the hash grid never leaks out). `every_acceleration_gives_the_same_results`
relies on it.

What is missing:

- Slot order depends on the history: a removed entity's slot is reused. Two worlds with the same entities built
  differently iterate differently. If that matters (replays, network), order by key or by position.
- Other orders: by position (axis after axis, or Z-order to keep neighbors together), by distance to a point (above),
  by key. I would make it **a method on the view** (`view.ordered_by(Order::Position)`), not a type parameter of the
  whole spatial: it only costs a sort of the results (`O(k log k)`), and a type parameter would spread to every type
  (`SpatialOf`, views, entries...) for little gain.

### Parallel moves

Agreed, hard with `&mut` views and the index updated on each move. What works without fighting the borrow checker:

- **Two phases**: compute the new rectangles in parallel from an immutable view (queries are `&self`, so a
  `par_iter` with rayon works), then apply them in one call (`set_rects(iter)` / `move_many`). Only the second phase
  is sequential, and it can update the index once (or rebuild it when most entities moved).
- This changes the semantics of the example: today each rectangle moves against the **new** positions of the previous
  ones (sequential, no overlap possible). In parallel, every rectangle moves against the **old** positions (like a
  double buffer), so two rectangles can move into the same place in one frame and need a resolution step.
- Later: a hash grid can update its cells in parallel by splitting them in shards, the trees not really.

## What I would add

### Queries

- **All overlapping pairs** (`for_each_overlapping_pair`): the broad phase of collision detection. Today, finding them
  takes one query per entity, and each pair is found twice. The structures can give each pair once, much faster.
- `any(rect) -> bool` (stops at the first one), `count(rect)`, `first(rect)`.
- Other relations: fully inside a rectangle (`query_inside`), containing a point or a rectangle (`query_containing`).
- Touching: the intervals are closed, touching rectangles overlap. A strict version would avoid the `EPSILON` of the
  example.
- Circles / spheres as query shapes (the bounding box, then a precise test), or a query with a user filter on top of
  the bounding box.

### Performance

- **Mutable views walk every slot up to the last candidate** (`Walk` in `entities/ispatial.rs`): the `GenVec` has no
  mutable access to several slots at once. A small query on a big world is `O(slots)` instead of `O(results)` with
  `view_mut` and `view_move`. Fix: disjoint mutable access to several slots in the `GenVec` (like
  `get_disjoint_mut`).
- Each query allocates a `Vec` of candidates: a reusable buffer would avoid it.
- **Bulk operations**: `extend` / `insert_many`, `move_many`, `retain`. A bulk load of the R-tree (Sort-Tile-Recursive)
  gives a much better tree than inserting one by one, and is faster.
- The speed margin (`insert_with_speed`) is chosen by hand: it could adapt to the measured movement, like the adaptive
  hash grid.
- Benchmarks (criterion), to choose the default acceleration and its policies on numbers, and to compare with the
  `rstar` crate.

### Introspection

- One trait for the structure of an index (`for_each_box`-like, with cells, nodes, depth, outside...), instead of
  methods specific to each index: the example could draw any acceleration generically, and
  `SpatialAccelerationDefault` (opaque today) could still be drawn.
- Stats: candidates per query, duplicates, work done (the `query_work` used by `SpatialAdaptive`, made public).

### Others

- Serde: save the entities, rebuild the index when loading.
- Hitboxes other than rectangles (circles, capsules): out of scope for the indexes (they work on bounding boxes), but
  the precise test could be a trait of the entity.

## My priority

1. Box sweep and ray casting (with a default method so every acceleration supports it).
2. Nearest neighbors (`iter_by_distance`).
3. All overlapping pairs.
4. Mutable views in `O(results)`, and no allocation per query.
5. Bulk operations (with the R-tree bulk load).

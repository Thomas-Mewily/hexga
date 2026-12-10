use super::*;
use std::ops::ControlFlow;

/// The ids of the entities overlapping the rectangle (touching it included), by slot: from a view.
fn ids_in<E, P, const N: usize, A>(world: &SpatialEntitiesOf<E, P, N, A>, rect: RectOf<P, N>) -> Vec<SpatialID<E, P, N>>
where
    P: Number,
    A: SpatialAcceleration,
{
    let mut view = world.view();
    view.crop(rect);
    view.into_iter().map(|entry| entry.key).collect()
}
/// [`ids_in`], from a mutable view.
fn ids_in_mut<E, P, const N: usize, A>(world: &mut SpatialEntitiesOf<E, P, N, A>, rect: RectOf<P, N>) -> Vec<SpatialID<E, P, N>>
where
    P: Number,
    A: SpatialAcceleration,
{
    let mut view = world.view_mut();
    view.crop(rect);
    view.into_iter().map(|entry| entry.key).collect()
}
/// [`ids_in`], from a moving view.
fn ids_in_move<E, P, const N: usize, A>(world: &mut SpatialEntitiesOf<E, P, N, A>, rect: RectOf<P, N>) -> Vec<SpatialID<E, P, N>>
where
    P: Number,
    A: SpatialAcceleration,
{
    let mut view = world.view_move();
    view.crop(rect);
    view.into_iter().map(|entry| entry.key()).collect()
}

/// A small deterministic random generator.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn range(&mut self, min: i64, max: i64) -> i64 {
        min + (self.next() % (max - min + 1) as u64) as i64
    }
}

#[test]
fn insert_query_move_remove() {
    let mut world = Spatial2::<&str>::new();
    let a = world.insert(rect2(0., 0., 1., 1.), "a");
    let b = world.insert(rect2(5., 5., 1., 1.), "b");
    assert_eq!(world.len(), 2);

    assert_eq!(ids_in(&world, rect2(-1., -1., 1.5, 1.5)), [a]);
    // Touching is overlapping.
    assert_eq!(ids_in(&world, rect2(1., 1., 1., 1.)).len(), 1);
    assert_eq!(ids_in(&world, rect2(-10., -10., 100., 100.)).len(), 2);

    assert!(world.set_pos(a, vec2(40., 40.)));
    assert_eq!(ids_in(&world, rect2(-1., -1., 1.5, 1.5)).len(), 0);
    assert_eq!(world.query_point(vec2(40.5, 40.5)).map(|e| *e.value).collect::<Vec<_>>(), ["a"]);
    assert!(world.translate(b, vec2(-5., -5.)));
    assert_eq!(world.rect(b), Some(rect2(0., 0., 1., 1.)));

    assert_eq!(world.remove(a).map(|e| e.value), Some("a"));
    assert!(!world.contains(a));
    assert_eq!(world.remove(a), None);
    assert!(!world.set_pos(a, vec2(0., 0.)));

    // The slot is reused with a new generation: the old id doesn't give the new entity.
    let c = world.insert(rect2(0., 0., 1., 1.), "c");
    assert_ne!(a, c);
    assert_eq!(world.get(a), None);
    world[c] = "C";
    assert_eq!(world.get(c), Some(&"C"));
    let [b_value, c_value] = world.get_many_mut([b, c]).unwrap();
    std::mem::swap(b_value, c_value);
    assert_eq!((world[b], world[c]), ("C", "b"));
}

/// Random entities moving and removed: the acceleration finds the same entities as checking all of them.
fn same_as_checking_everything<P, A>(coord: impl Fn(i64) -> P)
where
    P: Number,
    A: SpatialAcceleration,
{
    let mut rng = Lcg(7);
    let mut world = SpatialOf::<usize, P, 2, A>::new();
    let random_rect = |rng: &mut Lcg| {
        // Sometimes much bigger than the others.
        let max_size = if rng.range(0, 20) == 0 { 5000 } else { 30 };
        RectOf::new(
            Vector2::new(coord(rng.range(-200, 200)), coord(rng.range(-200, 200))),
            Vector2::new(coord(rng.range(0, max_size)), coord(rng.range(0, max_size))),
        )
    };

    let mut ids = Vec::new();
    for value in 0..300 {
        ids.push(world.insert(random_rect(&mut rng), value));
    }
    for _ in 0..300 {
        let id = ids[rng.range(0, ids.len() as i64 - 1) as usize];
        match rng.range(0, 3) {
            0 => world.set_rect(id, random_rect(&mut rng)),
            1 => world.translate(id, random_rect(&mut rng).pos),
            // Small moves.
            _ => world.translate(id, Vector2::new(coord(rng.range(-3, 3)), coord(rng.range(-3, 3)))),
        };
    }
    for _ in 0..60 {
        let id = ids.swap_remove(rng.range(0, ids.len() as i64 - 1) as usize);
        assert!(world.remove(id).is_some());
    }
    for value in 300..340 {
        ids.push(world.insert(random_rect(&mut rng), value));
    }

    for _ in 0..300 {
        let query = random_rect(&mut rng);
        let mut expected: Vec<_> = (&world).into_iter().filter(|e| overlaps(&e.bounding_box, &query)).map(|e| e.key).collect();
        expected.sort();
        assert_eq!(ids_in(&world, query), expected);
        assert_eq!(ids_in_mut(&mut world, query), expected);
        assert_eq!(ids_in_move(&mut world, query), expected);
    }
}

fn check_both<P, A>(coord: impl Fn(i64) -> P + Copy)
where
    P: Number,
    A: SpatialAcceleration,
{
    same_as_checking_everything::<P, A>(coord);
}

#[test]
fn hash_grid_finds_the_same_entities_as_checking_everything() {
    check_both::<float, SpatialHashGrid<4>>(|v| v as float * 0.5);
    check_both::<float, SpatialHashGrid<1>>(|v| v as float * 0.1);
    check_both::<int, SpatialHashGrid<8>>(|v| v as int);
    check_both::<i64, SpatialHashGrid>(|v| v);
}

#[test]
fn linear_finds_the_same_entities_as_checking_everything() {
    check_both::<float, SpatialLinear>(|v| v as float);
}

// Few entities per box: many splits and merges.
#[test]
fn tree_finds_the_same_entities_as_checking_everything_float() {
    check_both::<float, SpatialTreeBi<2, 8>>(|v| v as float * 0.5);
}
#[test]
fn tree_finds_the_same_entities_as_checking_everything_small_float() {
    check_both::<float, SpatialTreeBi<1, 32>>(|v| v as float * 0.001);
}
#[test]
fn tree_finds_the_same_entities_as_checking_everything_int() {
    check_both::<int, SpatialTreeBi>(|v| v as int);
}
#[test]
fn tree_finds_the_same_entities_as_checking_everything_shallow() {
    check_both::<i64, SpatialTreeBi<4, 3>>(|v| v);
}

// Few children per node: many splits, and many entities inserted again on a removal.
#[test]
fn tree_r_finds_the_same_entities_as_checking_everything_float() {
    check_both::<float, SpatialTreeR<2>>(|v| v as float * 0.5);
}
#[test]
fn tree_r_finds_the_same_entities_as_checking_everything_small_float() {
    check_both::<float, SpatialTreeR<3>>(|v| v as float * 0.001);
}
#[test]
fn tree_r_finds_the_same_entities_as_checking_everything_int() {
    check_both::<int, SpatialTreeR>(|v| v as int);
}
#[test]
fn tree_r_finds_the_same_entities_as_checking_everything_wide() {
    check_both::<i64, SpatialTreeR<32>>(|v| v);
}
#[test]
fn tree_kd_finds_the_same_entities_as_checking_everything_float() {
    check_both::<float, SpatialTreeKD<1>>(|v| v as float * 0.5);
}
#[test]
fn tree_kd_finds_the_same_entities_as_checking_everything_int() {
    check_both::<int, SpatialTreeKD>(|v| v as int);
}
#[test]
fn tree_kd_finds_the_same_entities_as_checking_everything_wide() {
    check_both::<i64, SpatialTreeKD<32>>(|v| v);
}

#[test]
fn tree_grows_to_contain_far_entities() {
    let mut world = SpatialOf::<char, i64, 2, SpatialTreeBi<1, 64>>::new();
    let near = world.insert(rectangle2(0, 0, 1, 1), 'a');
    let far = world.insert(rectangle2(-1 << 40, 1 << 50, 3, 3), 'b');
    let mid = world.insert(rectangle2(1 << 20, -(1 << 30), 1 << 20, 5), 'c');
    assert_eq!(ids_in(&world, rectangle2(-1, -1, 3, 3)), [near]);
    assert_eq!(ids_in(&world, rectangle2(-1 << 40, 1 << 50, 1, 1)), [far]);
    assert_eq!(ids_in(&world, rectangle2((1 << 21) - 1, -(1 << 30), 1, 1)), [mid]);

    world.set_rect(near, rectangle2(1 << 45, 1 << 45, 1, 1));
    assert_eq!(ids_in(&world, rectangle2(1 << 45, 1 << 45, 0, 0)), [near]);
    assert!(ids_in(&world, rectangle2(-1, -1, 3, 3)).is_empty());
    assert!(world.remove(far).is_some());
    assert!(ids_in(&world, rectangle2(-1 << 40, 1 << 50, 1, 1)).is_empty());
}

#[test]
fn tree_in_3d() {
    let mut world = SpatialOf::<usize, float, 3, SpatialTreeBi<2>>::new();
    let mut rng = Lcg(3);
    for value in 0..200 {
        let pos = Vector3::new(rng.range(-50, 50) as float, rng.range(-50, 50) as float, rng.range(-50, 50) as float);
        world.insert(RectOf::new(pos, Vector3::splat(rng.range(0, 6) as float)), value);
    }
    for _ in 0..100 {
        let query = RectOf::new(
            Vector3::new(rng.range(-60, 60) as float, rng.range(-60, 60) as float, rng.range(-60, 60) as float),
            Vector3::splat(rng.range(0, 30) as float),
        );
        let mut expected: Vec<_> = (&world).into_iter().filter(|e| overlaps(&e.bounding_box, &query)).map(|e| e.key).collect();
        expected.sort();
        let mut view = world.view();
        view.crop(query);
        let mut found: Vec<_> = view.into_iter().map(|e| e.key).collect();
        found.sort();
        assert_eq!(found, expected);
    }
}

#[test]
fn hash_grid_cells_round_down() {
    let index = HashGridIndex::<int, 1, SpatialHashGridPolicyConst<16>>::default();
    assert_eq!(index.cell_of(0), 0);
    assert_eq!(index.cell_of(15), 0);
    assert_eq!(index.cell_of(16), 1);
    assert_eq!(index.cell_of(-1), -1);
    assert_eq!(index.cell_of(-16), -1);
    assert_eq!(index.cell_of(-17), -2);
    assert_eq!(index.cell_of(int::MAX), int::MAX / 16);
    assert_eq!(HashGridIndex::<float, 1, SpatialHashGridPolicyConst<16>>::default().cell_of(-0.5), -1);

    // A size chosen at runtime, not an integer.
    let index = HashGridIndex::<float, 1, SpatialHashGridPolicyRuntime>::new(SpatialHashGridPolicyRuntimeOf::new(0.5));
    assert_eq!((index.cell_of(1.2), index.cell_of(-0.1), index.cell_of(0.)), (2, -1, 0));
    let index = HashGridIndex::<int, 1, SpatialHashGridPolicyRuntime>::new(SpatialHashGridPolicyRuntimeOf::new(3));
    assert_eq!((index.cell_of(5), index.cell_of(6), index.cell_of(-1), index.cell_of(-3), index.cell_of(-4)), (1, 2, -1, -1, -2));
    // An unsigned integer past `i64::MAX`, and a small float.
    assert_eq!(HashGridIndex::<u64, 1, SpatialHashGridPolicyConst<1>>::default().cell_of(u64::MAX), int::MAX / 2);
    assert_eq!(HashGridIndex::<f32, 1, SpatialHashGridPolicyRuntime>::new(SpatialHashGridPolicyRuntimeOf::new(0.5)).cell_of(-0.25), -1);

    // Clamped: the size of the cells touched by a rectangle can't overflow.
    let index = HashGridIndex::<i64, 1, SpatialHashGridPolicyConst<1>>::default();
    assert_eq!((index.cell_of(i64::MAX), index.cell_of(i64::MIN)), (int::MAX / 2, -(int::MAX / 2)));
    let index = HashGridIndex::<float, 1, SpatialHashGridPolicyConst<1>>::default();
    assert_eq!((index.cell_of(float::INFINITY), index.cell_of(float::NEG_INFINITY), index.cell_of(float::NAN)), (int::MAX / 2, -(int::MAX / 2), 0));
}

#[test]
fn hash_grid_with_a_runtime_cell_size() {
    let mut world = SpatialOf::<char, float, 2, SpatialHashGridRuntime>::with_index(HashGridIndex::new(SpatialHashGridPolicyRuntimeOf::new(0.25)));
    assert_eq!(world.index().cell_size(), 0.25);
    let a = world.insert(rect2(0., 0., 1., 1.), 'a');
    let b = world.insert(rect2(3., 3., 0.1, 0.1), 'b');
    assert_eq!(ids_in(&world, rect2(0.5, 0.5, 0., 0.)), [a]);

    // Another size: every entity is put in the new index, with the same id.
    world.set_index(HashGridIndex::new(SpatialHashGridPolicyRuntimeOf::new(8.)));
    assert_eq!(world.index().cell_size(), 8.);
    assert_eq!(ids_in(&world, rect2(0.5, 0.5, 0., 0.)), [a]);
    assert_eq!(ids_in(&world, rect2(-10., -10., 20., 20.)), [a, b]);
    assert_eq!(world[b], 'b');
}

#[test]
fn hash_grid_with_integer_positions_and_a_runtime_cell_size() {
    let mut world = SpatialOf::<char, u32, 2, SpatialHashGridRuntime>::with_index(HashGridIndex::new(SpatialHashGridPolicyRuntimeOf::new(5)));
    assert_eq!(world.index().cell_size(), 5);
    let a = world.insert(RectOf::new(Vector2::new(3, 3), Vector2::new(4, 1)), 'a');
    let b = world.insert(RectOf::new(Vector2::new(10, 0), Vector2::new(0, 0)), 'b');
    assert_eq!(world.index().cells().count(), 3);
    assert_eq!(ids_in(&world, RectOf::new(Vector2::new(6, 0), Vector2::new(4, 4))), [a, b]);
    assert_eq!(ids_in(&world, RectOf::new(Vector2::new(8, 0), Vector2::new(1, 9))), []);
    assert_eq!(world.index().cell_rect(Vector2::new(2, 0)), RectOf::new(Vector2::new(10, 0), Vector2::new(5, 5)));
}

#[test]
fn trees_with_runtime_limits() {
    let mut world = SpatialOf::<usize, float, 2, SpatialTreeBiRuntime>::with_index(TreeBiIndex::new(SpatialTreeBiPolicyRuntime::new(1, 3)));
    let ids: Vec<_> = (0..20).map(|i| world.insert(rect2(i as float, 0., 0.5, 0.5), i)).collect();
    assert_eq!(ids_in(&world, rect2(4.2, 0., 1., 1.)), [ids[4], ids[5]]);
    // Spread on both axes: few entities cross the middle of a box.
    for i in 0..40 {
        world.insert(rect2((i * 7 % 40) as float + 0.1, (i * 13 % 40) as float + 0.1, 0.2, 0.2), 100 + i);
    }
    // Splits until the depth limit, and no further.
    let mut depth = 0;
    world.index().for_each_box(|_, d, _| depth = Ord::max(depth, d));
    assert_eq!(depth, 3);
    // Cleared: the limits are kept.
    world.clear();
    assert_eq!(*world.index().policy(), SpatialTreeBiPolicyRuntime::new(1, 3));

    let mut world = SpatialOf::<usize, float, 2, SpatialTreeRRuntime>::with_index(TreeRIndex::new(SpatialTreeRPolicyRuntime::new(3)));
    let ids: Vec<_> = (0..20).map(|i| world.insert(rect2(i as float, 0., 0.5, 0.5), i)).collect();
    assert_eq!(ids_in(&world, rect2(4.2, 0., 1., 1.)), [ids[4], ids[5]]);
    // At most 3 entities per leaf.
    world.index().for_each_box(|_, _, count| assert!(count <= 3));
    world.clear();
    assert_eq!(*world.index().policy(), SpatialTreeRPolicyRuntime::new(3));
}

#[test]
fn a_point_entity_is_found() {
    let mut world = Spatial2i::<()>::new();
    let point = world.insert(rect2i(3, 4, 0, 0), ());
    assert_eq!(world.query_point(vec2i(3, 4)).map(|e| e.key).collect::<Vec<_>>(), [point]);
    assert_eq!(ids_in(&world, rect2i(0, 0, 3, 4)).len(), 1);
    assert_eq!(ids_in(&world, rect2i(0, 0, 2, 4)).len(), 0);
}

#[cfg(feature = "serde")]
#[test]
fn serde_keeps_the_ids_and_ignores_the_acceleration() {
    use hexga_encoding::markup::*;

    let mut world = Spatial2i::<char>::new();
    let a = world.insert(rect2i(0, 0, 2, 2), 'a');
    let b = world.insert(rect2i(10, 10, 2, 2), 'b');
    world.remove(a);
    // In the slot of `a`, with another generation.
    let c = world.insert(rect2i(5, 5, 1, 1), 'c');

    let json = world.to_json().unwrap();
    let linear: SpatialOf<char, int, 2, SpatialLinear> = SpatialOf::from_json(&json).unwrap();
    assert_eq!(linear.to_json().unwrap(), json);
    assert_eq!(linear.get(c), Some(&'c'));
    assert_eq!(linear.get(a), None);
    assert_eq!(linear.query_point(vec2i(11, 11)).map(|e| e.key).collect::<Vec<_>>(), [b]);

    let back = Spatial2i::<char>::from_json(&json).unwrap();
    assert_eq!(back, world);
    assert_eq!(ids_in(&back, rect2i(0, 0, 20, 20)).len(), 2);
}

#[test]
fn entries_and_iteration() {
    let mut world = Spatial2i::<u32>::new();
    let a = world.insert(rect2i(0, 0, 2, 2), 10);
    let b = world.insert(rect2i(5, 5, 1, 1), 20);

    // The hitbox of an entity is its rectangle, its bounding box too.
    let entry = (&world).into_iter().next().unwrap();
    let rect = rect2i(0, 0, 2, 2);
    assert_eq!((entry.key, *entry.hitbox, entry.bounding_box, *entry.value), (a, rect, rect, 10));
    world[b] += 1;
    assert_eq!(world[b], 21);

    for entry in &mut world {
        *entry.value *= 2;
    }
    let borrowed: Vec<_> = (&world).into_iter().map(|e| (e.key, *e.value)).collect();
    assert_eq!(borrowed, [(a, 20), (b, 42)]);
    assert_eq!(world.bounding_box(), Some(rect2i(0, 0, 6, 6)));

    let owned: Vec<_> = world.into_iter().collect();
    assert_eq!(
        owned,
        [crate::ispatial::SpatialEntry::new(a, 20, rect2i(0, 0, 2, 2)), crate::ispatial::SpatialEntry::new(b, 42, rect2i(5, 5, 1, 1))]
    );
}

/// Runs the checks with every acceleration: few entities per cell or box, and the defaults.
macro_rules! test_every_acceleration {
    ($($name:ident => $check:ident;)*) => {
        $(
            #[test]
            fn $name() {
                $check::<SpatialLinear>();
                $check::<SpatialHashGrid<1>>();
                $check::<SpatialHashGrid>();
                $check::<SpatialHashGridRuntime>();
                $check::<SpatialHashGridAdaptive<1>>();
                $check::<SpatialHashGridAdaptive>();
                $check::<SpatialTreeBi<1, 4>>();
                $check::<SpatialTreeBi>();
                $check::<SpatialTreeBiRuntime>();
                $check::<SpatialTreeR<2>>();
                $check::<SpatialTreeR>();
                $check::<SpatialTreeRRuntime>();
                $check::<SpatialTreeKD<1>>();
                $check::<SpatialTreeKD>();
                $check::<SpatialTreeKDRuntime>();
                $check::<SpatialAccelerationDefault>();
                $check::<SpatialAdaptive<1>>();
                $check::<SpatialAdaptive>();
            }
        )*
    };
}

test_every_acceleration! {
    every_acceleration_handles_dummy_situations => dummy_situations;
    every_acceleration_keeps_the_bounding_box_after_an_edit => bounding_box_after_an_edit;
    every_acceleration_works_with_every_precision => every_precision;
}

/// Empty, zero sized, stacked, huge, negative, removed, cleared...
fn dummy_situations<A: SpatialAcceleration>() {
    let everything = rect2(-1e9, -1e9, 2e9, 2e9);
    let mut world = SpatialOf::<u32, float, 2, A>::new();

    // Empty.
    assert!(ids_in(&world, everything).is_empty());
    assert_eq!(world.query_point(vec2(0., 0.)).count(), 0);
    assert_eq!(world.bounding_box(), None);
    assert_eq!(world.len(), 0);

    // A query of size zero on the corner of an entity: touching is overlapping.
    let a = world.insert(rect2(0., 0., 1., 1.), 0);
    assert_eq!(ids_in(&world, rect2(1., 1., 0., 0.)), [a]);
    assert!(ids_in(&world, rect2(1.001, 0., 0., 0.)).is_empty());
    assert!(ids_in(&world, rect2(-0.001, -2., 0., 1.99)).is_empty());

    // Many entities at the same place, some moving.
    let stacked: Vec<_> = (0..50).map(|i| if i % 2 == 0 { world.insert(rect2(3., 3., 1., 1.), i) } else { world.insert(rect2(3., 3., 1., 1.), i) }).collect();
    assert_eq!(ids_in(&world, rect2(3.5, 3.5, 0., 0.)), stacked);

    // A huge entity, and an entity of size zero at negative coordinates.
    let huge = world.insert(rect2(-1e6, -1e6, 2e6, 2e6), 100);
    let point = world.insert(rect2(-7.5, -3.25, 0., 0.), 101);
    assert_eq!(ids_in(&world, rect2(500., 500., 1., 1.)), [huge]);
    // Ordered by slot.
    assert_eq!(world.query_point(vec2(-7.5, -3.25)).map(|e| e.key).collect::<Vec<_>>(), [huge, point]);
    assert_eq!(world.bounding_box(), Some(rect2(-1e6, -1e6, 2e6, 2e6)));

    // Removed: not found anymore, and its id does nothing.
    for &id in &stacked {
        assert!(world.remove(id).is_some());
    }
    assert_eq!(ids_in(&world, rect2(3.5, 3.5, 0., 0.)), [huge]);
    assert_eq!(world.remove(stacked[0]), None);
    assert!(!world.set_rect(stacked[1], rect2(0., 0., 1., 1.)));
    assert!(!world.translate(stacked[2], vec2(1., 1.)));
    assert_eq!(world.rect(stacked[3]), None);
    assert_eq!(world.len(), 3);

    // The huge one removed: the bounding box shrinks.
    world.remove(huge);
    assert_eq!(world.bounding_box(), Some(rect2(-7.5, -3.25, 8.5, 4.25)));
    assert_eq!(ids_in(&world, everything), [a, point]);

    // Cleared, then used again.
    world.clear();
    assert_eq!(world.len(), 0);
    assert!(ids_in(&world, everything).is_empty());
    let b = world.insert(rect2(0., 0., 1., 1.), 200);
    assert_eq!(ids_in(&world, everything), [b]);
}

/// The entity is found at `rect`, and its entries say so: not around it.
fn assert_at<A: SpatialAcceleration>(world: &SpatialOf<char, int, 2, A>, id: SpatialID<char, int, 2>, rect: Rect2i) {
    assert_eq!(world.rect(id), Some(rect));
    let entry = world.into_iter().find(|e| e.key == id).unwrap();
    assert_eq!((*entry.hitbox, entry.bounding_box), (rect, rect));
    assert!(ids_in(world, rect).iter().any(|found| *found == id));
    assert!(world.query_point(rect.pos + rect.size).any(|e| e.key == id));
    // Just beside each side, not touching it.
    let (pos, size) = (rect.pos, rect.size);
    for beside in [
        rect2i(pos.x - 3, pos.y, 2, size.y),
        rect2i(pos.x + size.x + 1, pos.y, 2, size.y),
        rect2i(pos.x, pos.y - 3, size.x, 2),
        rect2i(pos.x, pos.y + size.y + 1, size.x, 2),
    ] {
        assert!(!ids_in(world, beside).iter().any(|found| *found == id), "{rect:?} found at {beside:?}");
    }
}

/// After every kind of edit.
fn bounding_box_after_an_edit<A: SpatialAcceleration>() {
    let mut world = SpatialOf::<char, int, 2, A>::new();
    let a = world.insert(rect2i(0, 0, 2, 2), 'a');
    let b = world.insert(rect2i(10, 10, 1, 1), 'b');
    assert_at(&world, a, rect2i(0, 0, 2, 2));
    assert_at(&world, b, rect2i(10, 10, 1, 1));

    // A small move, then a far one.
    world.set_rect(a, rect2i(1, 0, 2, 2));
    assert_at(&world, a, rect2i(1, 0, 2, 2));
    world.set_pos(a, vec2i(-20, 5));
    assert_at(&world, a, rect2i(-20, 5, 2, 2));
    world.translate(a, vec2i(1, 1));
    assert_at(&world, a, rect2i(-19, 6, 2, 2));
    // Resized.
    world.set_rect(a, rect2i(-19, 6, 5, 1));
    assert_at(&world, a, rect2i(-19, 6, 5, 1));

    // From a moving view: the entry knows its new bounding box before it is dropped.
    world.for_each_move(|mut entry| {
        if entry.key() == a {
            entry.set_pos(vec2i(30, 30));
            assert_eq!(entry.bounding_box(), rect2i(30, 30, 5, 1));
        }
    });
    assert_at(&world, a, rect2i(30, 30, 5, 1));
    world.view_move().for_each_move(|mut entry| {
        if entry.key() == b {
            *entry.hitbox_mut() = rect2i(-5, -5, 3, 3);
        }
    });
    assert_at(&world, b, rect2i(-5, -5, 3, 3));
    world.translate(a, vec2i(0, 1));
    assert_at(&world, a, rect2i(30, 31, 5, 1));

    // The bounding box of every entity.
    assert_eq!(world.bounding_box(), Some(rect2i(-5, -5, 40, 37)));
    world.remove(a);
    assert_eq!(world.bounding_box(), Some(rect2i(-5, -5, 3, 3)));
}

/// Random insertions, edits, removals and queries: everything the spatial returns, in order.
fn scenario<A: SpatialAcceleration>(mut world: SpatialOf<usize, float, 2, A>) -> Vec<String> {
    let mut rng = Lcg(11);
    let mut log = Vec::new();
    let random_rect = |rng: &mut Lcg| {
        let max_size = if rng.range(0, 15) == 0 { 400 } else { 12 };
        let coord = |rng: &mut Lcg, min, max| rng.range(min, max) as float * 0.25;
        rect2(coord(rng, -400, 400), coord(rng, -400, 400), coord(rng, 0, max_size), coord(rng, 0, max_size))
    };

    // A NaN and an infinite rectangle: whatever is found, it is the same for every acceleration.
    let mut ids = vec![world.insert(rect2(float::NAN, 0., 1., 1.), 0), world.insert(rect2(5., 5., float::INFINITY, 1.), 1)];
    for step in 0..2000 {
        match rng.range(0, 9) {
            0 | 1 => ids.push(world.insert(random_rect(&mut rng), step)),
            2 if !ids.is_empty() => {
                let id = ids.swap_remove(rng.range(0, ids.len() as i64 - 1) as usize);
                log.push(format!("remove {:?}", world.remove(id).map(|e| e.value)));
            }
            3 if !ids.is_empty() => {
                let id = ids[rng.range(0, ids.len() as i64 - 1) as usize];
                world.set_rect(id, random_rect(&mut rng));
            }
            4 if !ids.is_empty() => {
                // Small moves.
                let id = ids[rng.range(0, ids.len() as i64 - 1) as usize];
                world.translate(id, vec2(rng.range(-4, 4) as float * 0.25, rng.range(-4, 4) as float * 0.25));
            }
            5 => {
                let mut view = world.view_move();
                view.crop(random_rect(&mut rng));
                view.for_each_move(|mut entry| {
                    let pos = entry.pos() + vec2(1., -0.5);
                    entry.set_pos(pos);
                });
            }
            6 => log.push(format!("point {:?}", world.query_point(random_rect(&mut rng).pos).map(|e| (e.key, *e.value)).collect::<Vec<_>>())),
            7 => log.push(format!("bounding box {:?}", world.bounding_box())),
            _ => {
                let query = random_rect(&mut rng);
                log.push(format!("view {:?}", ids_in(&world, query)));
                log.push(format!("view mut {:?}", ids_in_mut(&mut world, query)));
                log.push(format!("view move {:?}", ids_in_move(&mut world, query)));
            }
        }
        if step == 1500 {
            world.clear();
            ids.clear();
        }
    }
    log.push(format!("final {:?}", (&world).into_iter().map(|e| (e.key, e.bounding_box)).collect::<Vec<_>>()));
    log
}

#[test]
fn every_acceleration_gives_the_same_results() {
    let expected = scenario(SpatialOf::<usize, float, 2, SpatialLinear>::new());
    assert!(expected.len() > 1000);
    let check = |name: &str, log: Vec<String>| {
        if let Some(i) = (0..Ord::max(expected.len(), log.len())).find(|&i| expected.get(i) != log.get(i)) {
            panic!("{name} differs at {i}:\n  linear: {:?}\n  {name}: {:?}", expected.get(i), log.get(i));
        }
    };
    check("SpatialHashGrid<1>", scenario(SpatialOf::<usize, float, 2, SpatialHashGrid<1>>::new()));
    check("SpatialHashGrid<16>", scenario(SpatialOf::<usize, float, 2, SpatialHashGrid<16>>::new()));
    check("SpatialHashGrid<1024>", scenario(SpatialOf::<usize, float, 2, SpatialHashGrid<1024>>::new()));
    check("SpatialTreeBi<1, 4>", scenario(SpatialOf::<usize, float, 2, SpatialTreeBi<1, 4>>::new()));
    check("SpatialTreeBi<1, 64>", scenario(SpatialOf::<usize, float, 2, SpatialTreeBi<1, 64>>::new()));
    check("SpatialTreeBi", scenario(SpatialOf::<usize, float, 2, SpatialTreeBi>::new()));
    check("SpatialHashGridRuntime 0.3", scenario(SpatialOf::<usize, float, 2, SpatialHashGridRuntime>::with_index(HashGridIndex::new(SpatialHashGridPolicyRuntimeOf::new(0.3)))));
    check("SpatialHashGridRuntime 5", scenario(SpatialOf::<usize, float, 2, SpatialHashGridRuntime>::with_index(HashGridIndex::new(SpatialHashGridPolicyRuntimeOf::new(5.)))));
    check("SpatialTreeBiRuntime 1, 4", scenario(SpatialOf::<usize, float, 2, SpatialTreeBiRuntime>::with_index(TreeBiIndex::new(SpatialTreeBiPolicyRuntime::new(1, 4)))));
    check("SpatialTreeR<2>", scenario(SpatialOf::<usize, float, 2, SpatialTreeR<2>>::new()));
    check("SpatialTreeR<3>", scenario(SpatialOf::<usize, float, 2, SpatialTreeR<3>>::new()));
    check("SpatialTreeR", scenario(SpatialOf::<usize, float, 2, SpatialTreeR>::new()));
    check("SpatialTreeKD<1>", scenario(SpatialOf::<usize, float, 2, SpatialTreeKD<1>>::new()));
    check("SpatialTreeKD", scenario(SpatialOf::<usize, float, 2, SpatialTreeKD>::new()));
    check("SpatialHashGridAdaptive<4>", scenario(SpatialOf::<usize, float, 2, SpatialHashGridAdaptive<4>>::new()));
    check("SpatialHashGridAdaptive", scenario(SpatialOf::<usize, float, 2, SpatialHashGridAdaptive>::new()));
    check("SpatialAdaptive<4>", scenario(SpatialOf::<usize, float, 2, SpatialAdaptive<4>>::new()));
    check("SpatialAdaptive", scenario(SpatialOf::<usize, float, 2, SpatialAdaptive>::new()));
    check("SpatialTreeRRuntime 4", scenario(SpatialOf::<usize, float, 2, SpatialTreeRRuntime>::with_index(TreeRIndex::new(SpatialTreeRPolicyRuntime::new(4)))));
}

#[test]
fn every_acceleration_gives_the_same_results_in_3d() {
    fn found<A: SpatialAcceleration>() -> Vec<Vec<SpatialID<usize, int, 3>>> {
        let mut rng = Lcg(5);
        let mut world = SpatialOf::<usize, int, 3, A>::new();
        let mut random_rect = || {
            let mut coord = |min, max| rng.range(min, max) as int;
            RectOf::new(Vector3::new(coord(-60, 60), coord(-60, 60), coord(-60, 60)), Vector3::splat(coord(0, 8)))
        };
        let ids: Vec<_> = (0..300).map(|value| world.insert(random_rect(), value)).collect();
        for id in ids.iter().step_by(3) {
            world.set_rect(*id, random_rect());
        }
        for id in ids.iter().step_by(7) {
            world.remove(*id);
        }
        (0..200).map(|_| ids_in(&world, random_rect())).collect()
    }
    let expected = found::<SpatialLinear>();
    assert_eq!(found::<SpatialHashGrid<2>>(), expected);
    assert_eq!(found::<SpatialHashGrid>(), expected);
    assert_eq!(found::<SpatialTreeBi<1, 6>>(), expected);
    assert_eq!(found::<SpatialTreeBi>(), expected);
    assert_eq!(found::<SpatialTreeR<2>>(), expected);
    assert_eq!(found::<SpatialTreeR>(), expected);
    assert_eq!(found::<SpatialTreeKD<1>>(), expected);
    assert_eq!(found::<SpatialTreeKD>(), expected);
    assert_eq!(found::<SpatialHashGridAdaptive<8>>(), expected);
    assert_eq!(found::<SpatialAdaptive<8>>(), expected);
}

/// The trees compute in the type of the coordinates: no overflow near the limits of an integer.
#[test]
fn tree_with_integers_near_their_limits() {
    fn check<P: Number>(corners: [P; 4], sizes: [P; 3]) {
        check_with::<P, SpatialTreeBi<1, 32>>(corners, sizes);
        check_with::<P, SpatialTreeR<2>>(corners, sizes);
        check_with::<P, SpatialTreeKD<1>>(corners, sizes);
    }
    fn check_with<P: Number, A: SpatialAcceleration>(corners: [P; 4], sizes: [P; 3]) {
        let mut tree = SpatialOf::<usize, P, 2, A>::new();
        let mut linear = SpatialOf::<usize, P, 2, SpatialLinear>::new();
        let mut value = 0;
        for &x in &corners {
            for &y in &corners {
                for &size in &sizes {
                    let rect = RectOf::new(Vector2::new(x, y), Vector2::new(size, size));
                    tree.insert(rect, value);
                    linear.insert(rect, value);
                    value += 1;
                }
            }
        }
        for &x in &corners {
            for &y in &corners {
                for &size in &sizes {
                    let query = RectOf::new(Vector2::new(x, y), Vector2::new(size, size));
                    assert_eq!(ids_in(&tree, query).len(), ids_in(&linear, query).len(), "{query:?}");
                }
            }
        }
    }
    check::<u8>([0, 1, 120, 244], [0, 1, 11]);
    // The rectangle around every entity fits in `i8`: 127 wide.
    check::<i8>([-100, -1, 0, 20], [0, 1, 7]);
    check::<i32>([-1_000_000_000, -1, 0, 1_000_000_000], [0, 1, 1000]);
}

/// Small coordinates, so every primitive holds them (an `i8`, an `u8`...): the same entities as checking everything.
fn every_precision<A: SpatialAcceleration>() {
    fn check<P: Number, A: SpatialAcceleration>(coord: impl Fn(i64) -> P) {
        let mut rng = Lcg(11);
        let mut world = SpatialOf::<usize, P, 2, A>::new();
        let random_rect = |rng: &mut Lcg| {
            let (x, y, w, h) = (rng.range(0, 100), rng.range(0, 100), rng.range(0, 20), rng.range(0, 20));
            RectOf::new(Vector2::new(coord(x), coord(y)), Vector2::new(coord(w), coord(h)))
        };
        let mut ids: Vec<_> = (0..200).map(|value| world.insert(random_rect(&mut rng), value)).collect();
        for _ in 0..200 {
            let id = ids[rng.range(0, ids.len() as i64 - 1) as usize];
            world.set_rect(id, random_rect(&mut rng));
        }
        for _ in 0..50 {
            world.remove(ids.swap_remove(rng.range(0, ids.len() as i64 - 1) as usize));
        }
        for _ in 0..200 {
            let query = random_rect(&mut rng);
            let mut expected: Vec<_> = (&world).into_iter().filter(|e| overlaps(&e.bounding_box, &query)).map(|e| e.key).collect();
            expected.sort();
            assert_eq!(ids_in(&world, query), expected, "{} {} {query:?}", std::any::type_name::<A>(), std::any::type_name::<P>());
        }
    }
    check::<f32, A>(|v| v as f32 * 0.37);
    check::<f64, A>(|v| v as f64 * 0.37);
    // Up to 120: more than half the range of an `i8`.
    check::<i8, A>(|v| v as i8);
    check::<i16, A>(|v| v as i16);
    check::<i32, A>(|v| v as i32);
    check::<i64, A>(|v| v);
    check::<isize, A>(|v| v as isize);
    check::<u8, A>(|v| v as u8);
    check::<u16, A>(|v| v as u16);
    check::<u32, A>(|v| v as u32);
    check::<u64, A>(|v| v as u64);
    check::<usize, A>(|v| v as usize);
}

/// Small entities close together: smaller cells. Big entities: bigger cells.
#[test]
fn adaptive_hash_grid_follows_the_size_of_the_entities() {
    let cell_size_for = |size: float, spacing: float| {
        let mut world = SpatialOf::<usize, float, 2, SpatialHashGridAdaptive<16>>::new();
        for i in 0..400 {
            let pos = Vector2::new((i % 20) as float * spacing, (i / 20) as float * spacing);
            world.insert(RectOf::new(pos, Vector2::splat(size)), i);
        }
        world.index().cell_size()
    };
    // Starts at 16.
    let small = cell_size_for(0.1, 0.5);
    assert!(small < 2., "{small}");
    let big = cell_size_for(100., 120.);
    assert!(big > 32., "{big}");

    // With integer positions too.
    let mut world = SpatialOf::<usize, u16, 2, SpatialHashGridAdaptive<16>>::new();
    for i in 0..400u16 {
        world.insert(RectOf::new(Vector2::new(i % 20 * 3, i / 20 * 3), Vector2::splat(1)), i as usize);
    }
    let size = world.index().cell_size();
    assert!((1..16).contains(&size), "{size}");
    assert_eq!(ids_in(&world, RectOf::new(Vector2::new(0, 0), Vector2::new(1, 1))).len(), 1);
}

/// Changes its acceleration, and still finds the same entities.
#[test]
fn adaptive_switches_and_still_finds_the_entities() {
    let mut world = SpatialOf::<usize, float, 2, SpatialAdaptive<16>>::new();
    let mut linear = SpatialOf::<usize, float, 2, SpatialLinear>::new();
    let mut seen = Vec::new();
    let mut rng = Lcg(3);
    for round in 0..3 {
        // Small entities everywhere, then entities of very different sizes, then stacked.
        for i in 0..300 {
            let (pos, size) = match round {
                0 => (Vector2::new((i % 20) as float, (i / 20) as float), Vector2::splat(0.5)),
                1 => (Vector2::new(rng.range(-500, 500) as float, rng.range(-500, 500) as float), Vector2::splat(rng.range(0, 300) as float)),
                _ => (Vector2::splat(3.), Vector2::splat(1.)),
            };
            world.insert(RectOf::new(pos, size), i);
            linear.insert(RectOf::new(pos, size), i);
        }
        let name = world.index().choice().name();
        if !seen.iter().any(|seen| *seen == name) {
            seen.push(name);
        }
        for _ in 0..50 {
            let query = RectOf::new(Vector2::new(rng.range(-500, 500) as float, rng.range(-500, 500) as float), Vector2::splat(rng.range(0, 200) as float));
            assert_eq!(ids_in(&world, query), ids_in(&linear, query), "{name}");
        }
        world.clear();
        linear.clear();
    }
    // A grid for small entities everywhere, a tree for entities of very different sizes.
    assert!(seen.len() >= 2, "{seen:?}");
}

test_every_acceleration! {
    every_acceleration_queries_from_a_hitbox_that_is_not_inserted => hitbox_queries;
    every_acceleration_gives_the_nearest_first => nearest_first;
    every_acceleration_gives_the_nearest_first_in_3d => nearest_first_in_3d;
}

/// The distance from the point to the rectangle (`0` inside), checking every axis: euclidean for the floats, manhattan
/// for the integers.
fn brute_distance<P: Number, const N: usize>(point: Vector<P, N>, rect: &RectOf<P, N>) -> P {
    let gaps: [P; N] = core::array::from_fn(|axis| {
        let (start, end, at) = (rect.pos[axis], rect.pos[axis] + rect.size[axis], point[axis]);
        if at < start { start - at } else if at > end { at - end } else { P::ZERO }
    });
    P::component_length(gaps)
}

/// The ids by distance to the point, then by slot, checking every entity (only the ones overlapping `view`).
fn by_distance<E, P, const N: usize, A>(world: &SpatialEntitiesOf<E, P, N, A>, point: Vector<P, N>, view: Option<RectOf<P, N>>) -> Vec<SpatialID<E, P, N>>
where
    P: Number,
    A: SpatialAcceleration,
{
    let mut all: Vec<_> = world
        .into_iter()
        .filter(|entry| view.is_none_or(|view| overlaps(&entry.bounding_box, &view)))
        .map(|entry| (brute_distance(point, &entry.bounding_box), entry.key))
        .collect();
    all.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap().then(a.1.index().cmp(&b.1.index())));
    all.into_iter().map(|(_, id)| id).collect()
}

/// The distance from every entity to the point.
fn distances_to<E, P, const N: usize, A>(world: &SpatialEntitiesOf<E, P, N, A>, point: Vector<P, N>) -> HashMap<SpatialID<E, P, N>, P>
where
    P: Number,
    A: SpatialAcceleration,
{
    world.into_iter().map(|entry| (entry.key, brute_distance(point, &entry.bounding_box))).collect()
}

/// The keys found nearest first, the ties sorted by slot like [`by_distance`]: a search gives the ties in the order it
/// finds them.
fn ties_by_slot<E, P>(distances: &HashMap<GenID<E>, P>, mut keys: Vec<GenID<E>>) -> Vec<GenID<E>>
where
    P: Number,
{
    let distance = |id: &GenID<E>| distances[id];
    assert!(keys.windows(2).all(|pair| distance(&pair[0]) <= distance(&pair[1])), "not the nearest first");
    keys.sort_by(|a, b| distance(a).partial_cmp(&distance(b)).unwrap().then(a.index().cmp(&b.index())));
    keys
}

/// The nearest, the ones inside and the ones within a distance of a hitbox that is not inserted, by id, by ref, by mut, by
/// move and by value: the same as checking everything (the ties in any order).
fn hitbox_queries<A: SpatialAcceleration>() {
    fn check<P: Number, A: SpatialAcceleration>(coord: impl Fn(i64) -> P) {
        let name = format!("{} {}", std::any::type_name::<A>(), std::any::type_name::<P>());
        let mut rng = Lcg(11);
        let mut world = SpatialOf::<usize, P, 2, A>::new();
        let random_rect = |rng: &mut Lcg| {
            let (x, y, w, h) = (rng.range(30, 130), rng.range(30, 130), rng.range(0, 12), rng.range(0, 12));
            RectOf::new(Vector2::new(coord(x), coord(y)), Vector2::new(coord(w), coord(h)))
        };
        for value in 0..150 {
            world.insert(random_rect(&mut rng), value);
        }

        let mut inside_total = 0;
        for _ in 0..20 {
            let hitbox = random_rect(&mut rng);
            let distances: HashMap<_, P> = (&world).into_iter().map(|entry| (entry.key, entry.bounding_box.distance_to(&hitbox))).collect();
            let sorted = |keys: Vec<SpatialID<usize, P, 2>>| ties_by_slot(&distances, keys);
            let mut expected: Vec<_> = distances.keys().copied().collect();
            expected.sort_by(|a, b| distances[a].partial_cmp(&distances[b]).unwrap().then(a.index().cmp(&b.index())));
            let inside: Vec<_> = expected.iter().copied().filter(|id| distances[id] == P::ZERO).collect();
            inside_total += inside.len();
            let by_slot = |mut keys: Vec<SpatialID<usize, P, 2>>| {
                keys.sort_by_key(|id| id.index());
                keys
            };

            // The nearest.
            assert_eq!(sorted(world.iter_nearest_hitbox(&hitbox).map(|entry| entry.key).collect()), expected, "{name}");
            assert_eq!(sorted(world.iter_nearest_id_hitbox(&hitbox).collect()), expected, "{name}");
            assert_eq!(sorted(world.iter_nearest_mut_hitbox(&hitbox).map(|entry| entry.key).collect()), expected, "{name}");
            assert_eq!(world.nearest_hitbox(&hitbox).map(|entry| distances[&entry.key]), distances.values().copied().min_by(|a, b| a.partial_cmp(b).unwrap()), "{name}");
            let mut moved = Vec::new();
            world.for_each_nearest_move_hitbox(&hitbox, |entry| {
                moved.push(entry.key());
                ControlFlow::Continue(())
            });
            assert_eq!(sorted(moved), expected, "{name}");

            // Inside it: the exact shape, not only the rectangles around.
            assert_eq!(by_slot(world.iter_in_hitbox(&hitbox).map(|entry| entry.key).collect()), inside, "{name}");
            assert_eq!(by_slot(world.iter_id_in_hitbox(&hitbox).collect()), inside, "{name}");
            assert_eq!(by_slot(world.iter_in_hitbox_mut(&hitbox).map(|entry| entry.key).collect()), inside, "{name}");
            let mut moved = Vec::new();
            world.for_each_in_hitbox_move(&hitbox, |entry| {
                moved.push(entry.key());
                ControlFlow::Continue(())
            });
            assert_eq!(by_slot(moved), inside, "{name}");

            // Within a distance of a point: the nearest first, nothing farther.
            let (point, max) = (hitbox.pos, coord(15));
            let to_point = distances_to(&world, point);
            let within: Vec<_> = by_distance(&world, point, None).into_iter().filter(|id| to_point[id] <= max).collect();
            assert_eq!(ties_by_slot(&to_point, world.iter_within(point, max).map(|entry| entry.key).collect()), within, "{name}");
            assert_eq!(ties_by_slot(&to_point, world.iter_id_within(point, max).collect()), within, "{name}");
            assert_eq!(ties_by_slot(&to_point, world.iter_within_mut(point, max).map(|entry| entry.key).collect()), within, "{name}");
            let mut moved = Vec::new();
            world.for_each_within_move(point, max, |entry| {
                moved.push(entry.key());
                ControlFlow::Continue(())
            });
            assert_eq!(ties_by_slot(&to_point, moved), within, "{name}");

            // By value, at the end: it takes the world.
            let by_value = world.clone().into_iter_in_hitbox(&hitbox).map(|entry| entry.key).collect();
            assert_eq!(by_slot(by_value), inside, "{name}");
            assert_eq!(sorted(world.clone().into_iter_nearest_hitbox(&hitbox).map(|entry| entry.key).collect()), expected, "{name}");
            assert_eq!(ties_by_slot(&to_point, world.clone().into_iter_within(point, max).map(|entry| entry.key).collect()), within, "{name}");
        }
        assert!(inside_total > 20, "{name}: the test finds nothing inside ({inside_total})");
    }
    check::<float, A>(|x| x as float);
    check::<f64, A>(|x| x as f64);
    check::<int, A>(|x| x as int);
    check::<i64, A>(|x| x);
}

/// By ref, by mut, by move and by value: the same order as checking everything (the ties in any order), with and
/// without a crop.
fn nearest_first<A: SpatialAcceleration>() {
    fn check<P: Number, A: SpatialAcceleration>(coord: impl Fn(i64) -> P) {
        let name = format!("{} {}", std::any::type_name::<A>(), std::any::type_name::<P>());
        let mut rng = Lcg(5);
        let mut world = SpatialOf::<usize, P, 2, A>::new();
        let random_rect = |rng: &mut Lcg| {
            let (x, y, w, h) = (rng.range(30, 130), rng.range(30, 130), rng.range(0, 10), rng.range(0, 10));
            RectOf::new(Vector2::new(coord(x), coord(y)), Vector2::new(coord(w), coord(h)))
        };
        let random_point = |rng: &mut Lcg| Vector2::new(coord(rng.range(0, 160)), coord(rng.range(0, 160)));

        // Empty.
        assert_eq!(world.iter_nearest(random_point(&mut rng)).count(), 0, "{name}");

        let mut ids: Vec<_> = (0..150).map(|value| world.insert(random_rect(&mut rng), value)).collect();
        // Free slots reused.
        for _ in 0..40 {
            world.remove(ids.swap_remove(rng.range(0, ids.len() as i64 - 1) as usize));
        }
        for value in 0..20 {
            ids.push(world.insert(random_rect(&mut rng), 1000 + value));
        }

        for _ in 0..20 {
            let point = random_point(&mut rng);
            let expected = by_distance(&world, point, None);
            let distances = distances_to(&world, point);
            let found: Vec<_> = world.iter_nearest(point).map(|entry| entry.key).collect();
            assert_eq!(ties_by_slot(&distances, found.clone()), expected, "{name} {point:?}");
            assert_eq!(world.iter_nearest(point).take(3).map(|entry| entry.key).collect::<Vec<_>>(), found[..3], "{name}");
            assert_eq!(world.iter_nearest_id(point).collect::<Vec<_>>(), found, "{name}");
            let found_mut: Vec<_> = world.iter_nearest_mut(point).map(|entry| entry.key).collect();
            assert_eq!(ties_by_slot(&distances, found_mut), expected, "{name}");
            let mut moved = Vec::new();
            world.for_each_nearest_move(point, |entry| {
                moved.push(entry.key());
                ControlFlow::Continue(())
            });
            assert_eq!(ties_by_slot(&distances, moved), expected, "{name}");

            let crop = RectOf::new(random_point(&mut rng), Vector2::new(coord(30), coord(30)));
            let expected = by_distance(&world, point, Some(crop));
            let mut view = world.view();
            view.crop(crop);
            let found = view.iter_nearest(point).map(|entry| entry.key).collect();
            assert_eq!(ties_by_slot(&distances, found), expected, "{name} {point:?} {crop:?}");
            let mut view = world.view_mut();
            view.crop(crop);
            let found = view.iter_nearest_mut(point).map(|entry| entry.key).collect();
            assert_eq!(ties_by_slot(&distances, found), expected, "{name}");
            let mut view = world.view_move();
            view.crop(crop);
            let mut moved = Vec::new();
            view.for_each_nearest_move(point, |entry| {
                moved.push(entry.key());
                ControlFlow::Continue(())
            });
            assert_eq!(ties_by_slot(&distances, moved), expected, "{name}");
        }

        // By mut: the values change in that order.
        let point = random_point(&mut rng);
        let expected = by_distance(&world, point, None);
        let distances = distances_to(&world, point);
        let mut found = Vec::new();
        for (rank, entry) in world.iter_nearest_mut(point).enumerate() {
            *entry.value = rank;
            found.push(entry.key);
        }
        for (rank, id) in found.iter().enumerate() {
            assert_eq!(world[*id], rank, "{name}");
        }
        assert_eq!(ties_by_slot(&distances, found), expected, "{name}");

        // By move: every entity moves while iterating, the order is the one before the moves.
        let mut moved = Vec::new();
        world.for_each_nearest_move(point, |mut entry| {
            entry.move_by(Vector2::new(coord(60), P::ZERO));
            moved.push(entry.key());
            ControlFlow::Continue(())
        });
        assert_eq!(ties_by_slot(&distances, moved), expected, "{name}");
        for _ in 0..20 {
            let query = random_rect(&mut rng);
            let mut found: Vec<_> = (&world).into_iter().filter(|entry| overlaps(&entry.bounding_box, &query)).map(|entry| entry.key).collect();
            found.sort();
            assert_eq!(ids_in(&world, query), found, "{name}");
        }

        // By value.
        let expected = by_distance(&world, point, None);
        let distances = distances_to(&world, point);
        let found = world.into_iter_nearest(point).map(|entry| entry.key).collect();
        assert_eq!(ties_by_slot(&distances, found), expected, "{name}");
    }
    check::<f32, A>(|v| v as f32 * 0.37);
    check::<f64, A>(|v| v as f64 * 0.37);
    // The distances can overflow the small integers (`i8`, `u8`, `i16`, `u16`) with these coordinates.
    check::<i32, A>(|v| v as i32);
    check::<i64, A>(|v| v);
    check::<isize, A>(|v| v as isize);
    check::<u32, A>(|v| v as u32);
    check::<u64, A>(|v| v as u64);
    check::<usize, A>(|v| v as usize);
}

fn nearest_first_in_3d<A: SpatialAcceleration>() {
    let mut rng = Lcg(9);
    let mut world = SpatialOf::<usize, i32, 3, A>::new();
    for value in 0..100 {
        let (x, y, z) = (rng.range(-50, 50) as i32, rng.range(-50, 50) as i32, rng.range(-50, 50) as i32);
        world.insert(RectOf::new(Vector3::new(x, y, z), Vector3::splat(rng.range(0, 5) as i32)), value);
    }
    for _ in 0..10 {
        let point = Vector3::new(rng.range(-80, 80) as i32, rng.range(-80, 80) as i32, rng.range(-80, 80) as i32);
        let expected = by_distance(&world, point, None);
        let found = world.iter_nearest(point).map(|entry| entry.key).collect();
        assert_eq!(ties_by_slot(&distances_to(&world, point), found), expected);
    }
}

#[test]
fn nearest_inside_and_far_away() {
    let mut world = Spatial2::<char>::new();
    let a = world.insert(rect2(0., 0., 10., 10.), 'a');
    let b = world.insert(rect2(2., 2., 1., 1.), 'b');
    let c = world.insert(rect2(1e6, 0., 1., 1.), 'c');
    // Inside both: distance 0, by slot.
    assert_eq!(world.iter_nearest(vec2(2.5, 2.5)).map(|entry| entry.key).collect::<Vec<_>>(), [a, b, c]);
    // Far away from all of them.
    assert_eq!(world.iter_nearest(vec2(-1e7, 5.)).map(|entry| entry.key).collect::<Vec<_>>(), [a, b, c]);
    assert_eq!(world.iter_nearest(vec2(2e6, 5.)).map(|entry| entry.key).collect::<Vec<_>>(), [c, a, b]);
}

#[test]
fn a_crop_outside_of_the_view_gives_nothing() {
    let mut world = Spatial2i::<u8>::new();
    let a = world.insert(rect2i(0, 0, 2, 2), 0);
    let b = world.insert(rect2i(-12, -12, 2, 2), 1);

    let mut view = world.view();
    view.crop(rect2i(-10, -10, 10, 10));
    // Touching counts.
    assert_eq!(view.into_iter().map(|entry| entry.key).collect::<Vec<_>>(), [a, b]);
    // Outside: the intersection is the point (-10, -10), touching `b`, but nothing is inside both rectangles.
    view.crop(rect2i(-30, -30, 5, 5));
    assert_eq!(view.rect(), rect2i(-10, -10, 0, 0));
    assert_eq!(view.into_iter().count(), 0);
    assert_eq!(view.iter_nearest(vec2i(0, 0)).count(), 0);
    view.crop(rect2i(-10, -10, 0, 0));
    assert_eq!(view.into_iter().count(), 0);
    // Moving the view looks again.
    view.set_rect(rect2i(-10, -10, 0, 0));
    assert_eq!(view.into_iter().map(|entry| entry.key).collect::<Vec<_>>(), [b]);

    let mut view = world.view_mut();
    view.crop(rect2i(-10, -10, 10, 10));
    view.crop(rect2i(-30, -30, 5, 5));
    assert_eq!(view.into_iter().count(), 0);
    let mut view = world.view_move();
    view.crop(rect2i(-10, -10, 10, 10));
    view.crop(rect2i(-30, -30, 5, 5));
    assert_eq!(view.into_iter().count(), 0);

    // Touching the view: the entities on that border are still there.
    let mut view = world.view();
    view.crop(rect2i(-10, -10, 10, 10));
    view.crop(rect2i(0, 0, 5, 5));
    assert_eq!(view.into_iter().map(|entry| entry.key).collect::<Vec<_>>(), [a]);
}

/// The views and the nearest search reach the whole range of the integers, not only the half of it around zero.
#[test]
fn far_entities_are_found() {
    // The rectangle around every entity must still fit in `i32` (the trees compute it).
    let mut world = SpatialOf::<char, i32, 2>::new();
    let far = world.insert(rect2i(i32::MAX - 10, i32::MAX - 10, 5, 5), 'f');
    world.insert(rect2i(0, 0, 1, 1), 'n');
    assert_eq!(ids_in(&world, rect2i(i32::MAX - 20, i32::MAX - 20, 20, 20)), [far]);
    assert_eq!(world.query_point(vec2i(i32::MAX - 8, i32::MAX - 8)).map(|entry| entry.key).collect::<Vec<_>>(), [far]);
    // The nearest search too, while the distances fit in `i32` (manhattan for the integers: the sum of the gaps).
    let mut world = SpatialOf::<char, i32, 2>::new();
    let far = world.insert(rect2i(i32::MAX - 10, 0, 5, 5), 'f');
    let near = world.insert(rect2i(0, 0, 1, 1), 'n');
    assert_eq!(world.iter_nearest(vec2i(0, 0)).map(|entry| entry.key).collect::<Vec<_>>(), [near, far]);
    assert_eq!(world.iter_nearest(vec2i(i32::MAX, 0)).map(|entry| entry.key).collect::<Vec<_>>(), [far, near]);
    let mut world = SpatialOf::<char, i32, 2, SpatialLinear>::new();
    let far = world.insert(rect2i(i32::MIN + 10, 0, 5, 5), 'f');
    let near = world.insert(rect2i(0, 0, 1, 1), 'n');
    assert_eq!(world.iter_nearest(vec2i(i32::MIN + 10, 0)).map(|entry| entry.key).collect::<Vec<_>>(), [far, near]);
    assert_eq!(world.iter_nearest(vec2i(0, 0)).map(|entry| entry.key).collect::<Vec<_>>(), [near, far]);

    let mut grid = InfiniteGrid2::<char>::new();
    grid.insert(vec2i(i32::MAX - 3, 0), 'g');
    let mut view = ISpatialGetView::view(&grid);
    view.crop(rect2i(i32::MAX - 10, -5, 10, 10));
    assert_eq!(view.into_iter().map(|entry| *entry.value).collect::<Vec<_>>(), ['g']);
}

#[test]
fn a_moving_view_can_be_reborrowed() {
    let mut world = Spatial2i::<u8>::new();
    let a = world.insert(rect2i(0, 0, 1, 1), 0);
    let b = world.insert(rect2i(10, 0, 1, 1), 1);
    let mut view = world.view_move();
    view.crop(rect2i(-1, -1, 5, 5));
    {
        let mut inner = view.view_move();
        inner.crop(rect2i(0, 0, 1, 1));
        inner.for_each_move(|mut entry| {
            entry.move_by(vec2i(0, 50));
        });
    }
    // Still usable, with its crop: only the entities inside it can be moved from it.
    assert_eq!(view.view().into_iter().count(), 0);
    assert_eq!(view.move_to(b, rect2i(2, 2, 1, 1)), None);
    assert_eq!(world.rect(a), Some(rect2i(0, 50, 1, 1)));

    world.set_rect(b, rect2i(2, 2, 1, 1));
    let mut view = world.view_move();
    view.crop(rect2i(-1, -1, 5, 5));
    assert_eq!(view.move_to(b, rect2i(3, 3, 1, 1)), Some(SpatialMoveResult { reinserted: true }));
    assert_eq!(view.into_iter().map(|entry| entry.key()).collect::<Vec<_>>(), [b]);
    assert_eq!(world.rect(b), Some(rect2i(3, 3, 1, 1)));
}

thread_local! {
    /// The moves in a [`CountingIndex`] of this thread.
    static MOVES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// A linear index counting its moves.
struct SpatialCounting;
impl SpatialAcceleration for SpatialCounting {
    type Index<P, const N: usize>
        = CountingIndex
    where
        P: Number;
}
#[derive(Default, Clone)]
struct CountingIndex(LinearIndex);
impl<P: Number, const N: usize> SpatialIndexInsert<usize, P, N> for CountingIndex {
    fn insert<H: GetRectangle<P, N>>(&mut self, slot: usize, bounding_box: H) {
        SpatialIndexInsert::<usize, P, N>::insert(&mut self.0, slot, bounding_box);
    }
}
impl<P: Number, const N: usize> SpatialIndexRemove<usize, P, N> for CountingIndex {
    fn remove<H: GetRectangle<P, N>>(&mut self, slot: usize, bounding_box: H) {
        SpatialIndexRemove::<usize, P, N>::remove(&mut self.0, slot, bounding_box);
    }
}
impl<P: Number, const N: usize> SpatialIndexMove<usize, P, N> for CountingIndex {
    fn move_to<H: GetRectangle<P, N>>(&mut self, slot: usize, old: H, to: H) {
        MOVES.with(|moves| moves.set(moves.get() + 1));
        SpatialIndexMove::<usize, P, N>::move_to(&mut self.0, slot, old, to);
    }
}
impl<P: Number, const N: usize> SpatialIndexQuery<usize, P, N> for CountingIndex {
    fn query_intersect_rect_non_determinist<'a>(&'a self, rect: RectOf<P, N>) -> impl Iterator<Item = usize> + 'a {
        SpatialIndexQuery::<usize, P, N>::query_intersect_rect_non_determinist(&self.0, rect)
    }
}
impl Clear for CountingIndex {
    fn clear(&mut self) {
        self.0.clear();
    }
}

#[test]
fn a_move_only_updates_the_index_when_the_rectangle_changed() {
    let moves = || MOVES.with(std::cell::Cell::get);
    let mut world = SpatialOf::<u8, int, 2, SpatialCounting>::new();
    let id = world.insert(rect2i(0, 0, 1, 1), 0);
    let start = moves();
    // The same rectangle: not moved in the index, by `set_rect`, by a moving entry or by `get_entry_move`.
    world.set_rect(id, rect2i(0, 0, 1, 1));
    world.translate(id, vec2i(0, 0));
    world.for_each_move(|mut entry| {
        entry.move_by(vec2i(0, 0));
    });
    world.view_move().get_entry_move(id).unwrap().hitbox_mut().pos = vec2i(0, 0);
    assert_eq!(moves(), start);
    // Changed: moved, each time.
    world.translate(id, vec2i(10, 0));
    assert_eq!(moves(), start + 1);
    world.for_each_move(|mut entry| {
        entry.move_by(vec2i(0, 1));
    });
    assert_eq!(moves(), start + 2);
    world.view_move().get_entry_move(id).unwrap().hitbox_mut().pos = vec2i(-20, 0);
    assert_eq!(moves(), start + 3);
    assert_eq!(ids_in(&world, rect2i(-20, 0, 0, 0)), [id]);
    assert_eq!(ids_in(&world, rect2i(10, 0, 0, 0)), []);
}

#[test]
fn a_custom_generation() {
    let mut world = SpatialOf::<char, i32, 2, SpatialAccelerationDefault, u16>::new();
    let a: SpatialID<char, i32, 2, u16> = world.insert(rect2i(0, 0, 1, 1), 'a');
    world.remove(a);
    let b = world.insert(rect2i(5, 5, 1, 1), 'b');
    assert_eq!(b.index(), a.index());
    assert!(world.get(a).is_none());
    assert_eq!(world[b], 'b');
    assert_eq!(world.iter_nearest(vec2i(0, 0)).map(|entry| entry.key).collect::<Vec<_>>(), [b]);
    assert_eq!(world.into_iter_nearest(vec2i(0, 0)).map(|entry| entry.value).collect::<Vec<_>>(), ['b']);
}

type DenseWorld = SpatialOf<
    i32,
    int,
    2,
    SpatialTreeR,
    Generation,
    hexga_generational::gen_seq_dense::GenSeqDense<SpatialEntity<i32, int, 2>>,
>;

#[test]
fn dense_spatial_storage_keeps_queries_and_moves_keyed_by_slot() {
    let mut world = DenseWorld::new();
    let a = world.insert(rect2i(0, 0, 2, 2), 10);
    let b = world.insert(rect2i(10, 0, 2, 2), 20);
    let c = world.insert(rect2i(20, 0, 2, 2), 30);
    assert_eq!(world.remove(b).unwrap().value, 20);

    let query = rect2i(-1, -1, 25, 4);
    let [last, first] = world.get_many_mut([c, a]).unwrap();
    *last += 1;
    *first += 1;
    {
        let mut view = world.view_mut();
        view.crop(query);
        for entry in view {
            *entry.value += 1;
        }
    }
    {
        let mut view = world.view_move();
        view.crop(query);
        let mut keys = Vec::new();
        view.for_each_move(|mut entry| {
            keys.push(entry.key());
            let x = if entry.key() == a { 40 } else { 50 };
            entry.set_pos(vec2i(x, 0));
        });
        assert_eq!(keys, [a, c]);
    }
    assert_eq!(world.query_point(vec2i(40, 0)).next().unwrap().key, a);
    assert_eq!(world.query_point(vec2i(50, 0)).next().unwrap().key, c);
    assert!(world.get(b).is_none());

    {
        let mut nearest = world.iter_nearest_mut(vec2i(50, 0));
        let first = nearest.next().unwrap();
        let second = nearest.next().unwrap();
        assert_eq!((first.key, second.key), (c, a));
        *first.value += 1;
    }
    {
        let mut first = world.nearest_move(vec2i(50, 0)).unwrap();
        assert_eq!(first.key(), c);
        first.set_pos(vec2i(60, 0));
    }
    assert_eq!(world.query_point(vec2i(60, 0)).next().unwrap().key, c);
    let world = DenseWorld::from_entities(world.into_entities());
    assert_eq!(world.into_iter_nearest(vec2i(60, 0)).map(|entry| (entry.key, entry.value)).collect::<Vec<_>>(), [(c, 33), (a, 12)]);
}

#[cfg(feature = "serde")]
#[test]
fn dense_spatial_serde_keeps_ids_and_rejects_bad_slot_mappings() {
    use hexga_encoding::markup::*;

    let mut world = DenseWorld::new();
    let stale = world.insert(rect2i(0, 0, 2, 2), 10);
    let live = world.insert(rect2i(10, 0, 2, 2), 20);
    world.remove(stale);
    let json: String = world.to_json().unwrap().split_whitespace().collect();
    let mut restored = DenseWorld::from_json(&json).unwrap();
    assert_eq!(restored.query_point(vec2i(10, 0)).next().unwrap().key, live);
    let replacement = restored.insert(rect2i(20, 0, 2, 2), 30);
    assert_eq!(replacement.index(), stale.index());
    assert_ne!(replacement, stale);
    assert!(restored.get(stale).is_none());

    let valid_ids = format!(r#""ids":[[{},{}]]"#, live.index(), live.generation());
    let invalid = json.replace(&valid_ids, r#""ids":[null]"#);
    assert_ne!(invalid, json);
    assert!(DenseWorld::from_json(&invalid).is_err());
}

/// The orders only depend on the keys: not on the acceleration, nor on the order the entities were stored.
fn check_determinist_orders<A: SpatialAcceleration>() {
    let mut world = SpatialOf::<usize, float, 2, A>::default();
    let ids: Vec<_> = (0..40).map(|i| world.insert(rect2((i % 4) as float, 0., 1., 1.), i)).collect();
    for id in ids.iter().step_by(3) {
        world.remove(*id);
    }
    for i in 0..5 {
        world.insert(rect2(0., 0., 1., 1.), i);
    }

    let mut keys: Vec<_> = ids_in(&world, rect2(-10., -10., 100., 100.));
    keys.sort_unstable();
    let sorted: Vec<_> = ISpatialIter::iter(&world.view()).map(|entry| entry.key).collect();
    assert_eq!(sorted, keys);
    let mut moved = Vec::new();
    world.for_each_move(|entry| moved.push(entry.key()));
    assert_eq!(moved, keys);

    // Many entities at the same distance: the smallest key first.
    let target = vec2(0.5 as float, 5.);
    let mut expected: Vec<_> = keys.iter().map(|&id| (world.rect(id).unwrap().distance_to(&target), id)).collect();
    expected.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let expected: Vec<_> = expected.into_iter().map(|(_, id)| id).collect();

    let mut buffer = SpatialNearestSearch::default();
    for _ in 0..2 {
        let found: Vec<_> = world.iter_nearest_id_in(&mut buffer, SpatialNearest::new(target)).collect();
        assert_eq!(found, expected);
    }
    let by_mut: Vec<_> = world.iter_nearest_mut(target).map(|entry| entry.key).collect();
    assert_eq!(by_mut, expected);
    let by_value: Vec<_> = world.into_iter_nearest(target).map(|entry| entry.key).collect();
    assert_eq!(by_value, expected);
}

#[test]
fn orders_are_determinist() {
    check_determinist_orders::<SpatialAccelerationDefault>();
    check_determinist_orders::<SpatialHashGrid<1>>();
    check_determinist_orders::<SpatialHashGrid<8>>();
}

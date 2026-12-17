use super::*;
use crate::ispatial::whole_space;

/// A small random generator, the same every run.
struct Random(u32);
impl Random {
    fn up_to(&mut self, max: int) -> int {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.0 >> 8) % max as u32) as int
    }
}

/// Every way to read the entries of a structure, against a check of each of them.
fn check<S, K, V>(spatial: &mut S)
where
    S: ISpatialGetViewMut<K, V, Rect2, float, 2>,
    K: SpatialKey + fmt::Debug,
    V: Clone + PartialEq + fmt::Debug,
{
    let all: Vec<(K, V, Rect2)> = spatial.view().iter().map(|entry| (entry.key(), entry.value().clone(), entry.bounding_box())).collect();
    let keys: Vec<K> = all.iter().map(|entry| entry.0).collect();
    assert!(all.windows(2).all(|pair| pair[0].0.key_cmp(&pair[1].0) == Ordering::Less), "not sorted");
    for (key, value, rect) in &all {
        assert_eq!(spatial.view().get_value(*key), Some(value));
        assert_eq!(spatial.view().get_hitbox(*key).map(|hitbox| hitbox.bounding_box()), Some(*rect));
        assert_eq!(spatial.view_mut().get_value_mut(*key), Some(&mut value.clone()));
    }

    let mut random = Random(5);
    for _ in 0..40 {
        let area = rect2(random.up_to(40) as float / 2. - 5., random.up_to(40) as float / 2. - 5., random.up_to(12) as float / 4., random.up_to(12) as float / 4.);
        let expected: Vec<K> = all.iter().filter(|entry| overlaps(&entry.2, &area)).map(|entry| entry.0).collect();
        let mut view = spatial.view();
        view.crop(area);
        assert_eq!(view.rect(), area);
        assert_eq!(view.iter().map(|entry| entry.key()).collect::<Vec<_>>(), expected, "{area:?}");
        // Only the entries inside, also by key and through another view.
        for key in &keys {
            assert_eq!(view.get(*key).is_some(), expected.iter().any(|expected| expected == key));
        }
        assert_eq!(view.view().iter().count(), expected.len());
        // Nothing once cropped outside.
        view.crop(rect2(1000., 1000., 1., 1.));
        assert_eq!(view.iter().count(), 0);
        drop(view);

        // The nearest first, the ties by key.
        let target = area.pos;
        let mut expected: Vec<(float, K)> = all.iter().map(|entry| (entry.2.distance_to(&target), entry.0)).collect();
        expected.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.key_cmp(&b.1)));
        let expected: Vec<K> = expected.into_iter().map(|(_, key)| key).collect();
        assert_eq!(spatial.view().iter_nearest(target).map(|entry| entry.key()).collect::<Vec<_>>(), expected);
        assert_eq!(spatial.view_mut().iter_nearest_mut(target).map(|entry| entry.key()).collect::<Vec<_>>(), expected);
        assert_eq!(spatial.view().nearest(target).map(|entry| entry.key()), expected.first().copied());
        assert_eq!(spatial.view_mut().nearest_mut(target).map(|entry| entry.key()), expected.first().copied());
    }

    // Many by mut: all different, and all there.
    let mut view = spatial.view_mut();
    let many = [keys[0], keys[keys.len() - 1], keys[2], keys[1]];
    let found = view.get_many_mut(many).expect("different keys");
    assert_eq!(found.map(|entry| S::ViewMut::to_entry_mut(entry).key()), many);
    assert!(view.try_get_many_mut([keys[0], keys[0]]).is_err());
}

/// Every entry moves, and is found at its new place.
fn check_move<S, K, V>(mut spatial: S)
where
    S: ISpatial<K, V, Rect2, float, 2>,
    K: SpatialKey + fmt::Debug,
    V: Clone + PartialEq + fmt::Debug,
{
    let before: Vec<(K, Rect2)> = spatial.view().iter().map(|entry| (entry.key(), entry.bounding_box())).collect();
    let mut count = 0;
    spatial.view_move().for_each_move(|mut entry| {
        count += 1;
        entry.move_by(vec2(100., 3.));
    });
    assert_eq!(count, before.len());
    for (key, rect) in &before {
        let moved = rect.moved_by(vec2(100., 3.));
        assert_eq!(spatial.view().get_hitbox(*key), Some(moved));
        assert!(spatial.view().cropped(moved).iter().any(|entry| entry.key() == *key), "not found at its new place");
    }
    assert_eq!(spatial.view().cropped(rect2(-20., -20., 60., 60.)).iter().count(), 0);

    // By key, and the nearest ones.
    let (key, _) = before[0];
    assert_eq!(spatial.view_move().move_to(key, rect2(-50., -50., 1., 1.)), Some(SpatialMoveResult { reinserted: true }));
    let nearest = spatial.view_move().nearest_move(vec2(-60., -60.)).map(|entry| entry.key());
    assert_eq!(nearest, Some(key));
    let mut order = Vec::new();
    spatial.view_move().for_each_nearest_move(vec2(-60., -60.), |mut entry| {
        order.push(entry.key());
        entry.set_pos(vec2(500., 500.));
        if order.len() == 3 { ControlFlow::Break(()) } else { ControlFlow::Continue(()) }
    });
    assert_eq!((order.len(), order[0]), (3, key));
    assert_eq!(spatial.view().cropped(rect2(500., 500., 0., 0.)).iter().count(), 3);

    // Moved out.
    let entries: Vec<(K, V)> = spatial.view().iter_nearest(vec2(0., 0.)).map(|entry| (entry.key(), entry.value().clone())).collect();
    let owned: Vec<(K, V)> = spatial.into_iter_nearest(vec2(0., 0.)).map(|entry| (entry.key, entry.value)).collect();
    assert_eq!(owned, entries);
}

fn layer<A: SpatialAcceleration>(seed: u32) -> SpatialOf<u32, float, 2, A> {
    let mut random = Random(seed);
    (0..20)
        .map(|i| (rect2(random.up_to(60) as float / 4., random.up_to(60) as float / 4., 1. + random.up_to(4) as float / 2., 1.), seed * 100 + i))
        .collect()
}

#[test]
fn layers_in_any_container() {
    fn check_all<C, A>(layers: C)
    where
        A: SpatialAcceleration,
        C: SpatialContainerMut<Layer = SpatialOf<u32, float, 2, A>> + SpatialIntoLayers,
        C::Key: fmt::Debug,
    {
        let mut layers = SpatialLayersOf::new(layers);
        assert_eq!(layers.view().iter().count(), 60);
        check(&mut layers);
        check_move(layers);
    }
    type Tree = SpatialTreeBi;
    check_all(vec![layer::<SpatialHashGrid>(1), layer(2), layer(3)]);
    check_all([layer::<Tree>(1), layer(2), layer(3)]);
    check_all(std::collections::VecDeque::from([layer::<Tree>(1), layer(2), layer(3)]));
    check_all(HashMap::from([(5, layer::<SpatialLinear>(1)), (-2, layer(2)), (1, layer(3))]));
    check_all(std::collections::BTreeMap::from([("sky", layer::<Tree>(1)), ("ground", layer(2)), ("player", layer(3))]));
    check_all([layer::<SpatialTreeR>(1), layer(2), layer(3)].into_iter().collect::<GenVec<_>>());
    check_all([("b", layer::<Tree>(1)), ("a", layer(2)), ("c", layer(3))].into_iter().collect::<hexga_generational::gen_map::GenHashMap<_, _>>());
}

#[test]
fn layers_of_layers() {
    let group = |seed| SpatialLayersOf::new(vec![layer::<SpatialTreeBi>(seed), layer(seed + 1)]);
    let mut layers: SpatialLayers<_> = SpatialLayersOf::new([group(1), group(3)].into_iter().collect());
    check(&mut layers);
    check_move(layers);
}

#[test]
fn layers_without_layer() {
    let layers = SpatialLayers::<Spatial2<u8>>::default();
    assert_eq!(layers.view().rect(), whole_space());
    assert_eq!(layers.view().iter().count(), 0);
    assert!(layers.view().nearest(vec2(0., 0.)).is_none());
}

/// The cells of a cropped grid view are relative to it, not the ones of the layers.
#[test]
fn layers_of_grids() {
    let mut layers = SpatialLayersOf::new([Grid2::from_fn(vec2i(5, 5), |p| p.x + 10 * p.y), Grid2::from_fn(vec2i(3, 3), |p| 100 + p.x + 10 * p.y)]);
    let mut view = layers.view();
    view.crop(rect2i(1, 1, 3, 3));
    view.crop(rect2i(2, 2, 3, 1));
    assert_eq!(view.iter().map(|entry| *entry.value()).collect::<Vec<_>>(), [22, 23, 122]);
    assert_eq!(view.view().iter().count(), 3);
    assert_eq!(view.get_value(SpatialLayerKey::new(1, vec2i(2, 2))), Some(&122));
    assert!(view.get(SpatialLayerKey::new(1, vec2i(1, 1))).is_none());

    // The nearest cells in every grid, also in a cropped view.
    let nearest: Vec<_> = view.iter_nearest(vec2i(4, 3)).map(|entry| *entry.value()).collect();
    assert_eq!(nearest, [23, 22, 122]);
    assert_eq!(layers.view().iter_nearest_id(vec2i(0, 0)).count(), 34);
    // The cells touching the point, not only the ones containing it.
    assert_eq!(layers.view().iter_within(vec2i(2, 2), 0).count(), 8);

    let mut view = layers.view_mut();
    view.crop(rect2i(0, 0, 1, 1));
    (&mut view).into_iter().for_each(|mut entry| *entry.value_mut() += 1000);
    assert_eq!((layers[0][vec2i(0, 0)], layers[1][vec2i(0, 0)], layers[0][vec2i(1, 0)]), (1000, 1100, 1));
}

fn int_float() -> SpatialIntFloat<u32, u32, 2, i32, float, SpatialHashGrid<4>, SpatialTreeBi> {
    let mut random = Random(9);
    SpatialIntFloat::new((0..25).map(|i| (rect2i(random.up_to(15), random.up_to(15), 1 + random.up_to(2), 1), i)).collect(), layer(4))
}

#[test]
fn int_and_float() {
    let mut spatial = int_float();
    assert_eq!((spatial.len(), spatial.view().iter().count()), (45, 45));
    check(&mut spatial);
    check_move(spatial);
    // In layers too.
    let mut layers = SpatialLayersOf::new(vec![int_float(), int_float()]);
    check(&mut layers);
    check_move(layers);
}

#[test]
fn int_entries_are_rounded() {
    let mut spatial = SpatialIntFloat::<char, char, 2>::default();
    let tile = spatial.int.insert(rect2i(3, 0, 2, 1), 't');
    // Not touched by a crop between two integers.
    assert_eq!(spatial.view().cropped(rect2(2.2, 0., 0.5, 1.)).iter().count(), 0);

    let mut view = spatial.view_move();
    let moved = view.move_to(SpatialIntFloatKey::Int(tile), rect2(6.6, -1.2, 2., 1.));
    assert_eq!(moved, Some(SpatialMoveResult { reinserted: true }));
    assert_eq!(spatial.int.rect(tile), Some(rect2i(7, -1, 2, 1)));
    assert_eq!(spatial.int.query_point(vec2i(8, -1)).count(), 1);
    // Less than half a cell: it doesn't move.
    spatial.view_move().move_to(SpatialIntFloatKey::Int(tile), rect2(7.3, -1., 2., 1.));
    assert_eq!(spatial.int.rect(tile), Some(rect2i(7, -1, 2, 1)));
}

#[test]
fn int_float_world_refuses_overlaps_between_both() {
    use SpatialIntFloatHitbox::{Float, Int};
    let mut world = SpatialIntFloatWorld::<char, char, 2, SpatialPolicyNoOverlap>::new(SpatialIntFloat::default(), SpatialPolicyNoOverlap);
    let wall = world.insert(Int(rect2i(2, 0, 1, 1)), 'w').unwrap();
    let player = world.insert(Float(rect2(1.2, 0., 0.8, 1.)), 'p').unwrap();
    assert_eq!(world.move_to(player, Float(rect2(1.3, 0., 0.8, 1.))), Err(SpatialPolicyNoOverlapError::Overlap(wall)));
    assert_eq!(world.move_to(wall, Int(rect2i(1, 0, 1, 1))), Err(SpatialPolicyNoOverlapError::Overlap(player)));
    assert_eq!(world.move_to(player, Float(rect2(1.3, 5., 0.8, 1.))), Ok(()));
    assert_eq!(world.move_to(wall, Int(rect2i(1, 0, 1, 1))), Ok(()));
    // A value changes without the policy.
    *world.view_mut().get_value_mut(wall).unwrap() = 'W';
    assert_eq!(world.view().iter().map(|entry| *entry.value()).collect::<String>(), "Wp");
    assert_eq!(world.remove(wall), Ok('W'));
    assert_eq!(world.remove(wall), Err(SpatialPolicyNoOverlapError::NotFound));
}

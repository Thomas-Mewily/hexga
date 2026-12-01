use super::*;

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
    let mut world = SpatialRect2::<&str>::new();
    let a = world.insert(rect2(0., 0., 1., 1.), "a");
    let b = world.insert(rect2(5., 5., 1., 1.), "b");
    assert_eq!(world.len(), 2);

    assert_eq!(world.iter_rect(rect2(-1., -1., 1.5, 1.5)).map(|e| e.id).collect::<Vec<_>>(), [a]);
    // Touching is overlapping.
    assert_eq!(world.iter_rect(rect2(1., 1., 1., 1.)).count(), 1);
    assert_eq!(world.iter_rect(rect2(-10., -10., 100., 100.)).count(), 2);

    assert!(world.set_pos(a, vec2(40., 40.)));
    assert_eq!(world.iter_rect(rect2(-1., -1., 1.5, 1.5)).count(), 0);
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
fn same_as_checking_everything<E, P, A>(coord: impl Fn(i64) -> P, make: impl Fn(Rectangle<P, 2>, usize, &mut Lcg) -> E)
where
    E: ISpatialEntity<P, 2, Value = usize>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    let mut rng = Lcg(7);
    let mut world = SpatialEntitiesOf::<E, P, 2, A>::new();
    let random_rect = |rng: &mut Lcg| {
        // Sometimes much bigger than the others.
        let max_size = if rng.range(0, 20) == 0 { 5000 } else { 30 };
        Rectangle::new(
            Vector2::new(coord(rng.range(-200, 200)), coord(rng.range(-200, 200))),
            Vector2::new(coord(rng.range(0, max_size)), coord(rng.range(0, max_size))),
        )
    };

    let mut ids = Vec::new();
    for value in 0..300 {
        let entity = make(random_rect(&mut rng), value, &mut rng);
        ids.push(world.insert_entity(entity));
    }
    for _ in 0..300 {
        let id = ids[rng.range(0, ids.len() as i64 - 1) as usize];
        match rng.range(0, 3) {
            0 => world.set_rect(id, random_rect(&mut rng)),
            1 => world.translate(id, random_rect(&mut rng).pos),
            // Small moves, often inside the margin.
            _ => world.translate(id, Vector2::new(coord(rng.range(-3, 3)), coord(rng.range(-3, 3)))),
        };
    }
    for _ in 0..60 {
        let id = ids.swap_remove(rng.range(0, ids.len() as i64 - 1) as usize);
        assert!(world.remove(id).is_some());
    }
    for value in 300..340 {
        let entity = make(random_rect(&mut rng), value, &mut rng);
        ids.push(world.insert_entity(entity));
    }

    for _ in 0..300 {
        let query = random_rect(&mut rng);
        let mut expected: Vec<_> = world.entries().filter(|e| overlaps(&e.bounding_box, &query)).map(|e| e.id).collect();
        expected.sort();
        assert_eq!(world.iter_rect(query).map(|e| e.id).collect::<Vec<_>>(), expected);
        assert_eq!(world.iter_rect_mut(query).map(|e| e.id).collect::<Vec<_>>(), expected);
    }
}

/// For a [`SpatialRectOf`], and a [`SpatialOf`] with random speeds.
fn check_both<P, A>(coord: impl Fn(i64) -> P + Copy)
where
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    same_as_checking_everything::<SpatialEntityRect<usize, P, 2>, P, A>(coord, |rect, value, _| SpatialEntityRect::new(rect, value));
    same_as_checking_everything::<SpatialEntity<usize, P, 2>, P, A>(coord, |rect, value, rng| {
        SpatialEntity::new(rect, value).with_speed(coord(rng.range(0, 10)))
    });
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

#[test]
fn hash_grid_cells_round_down() {
    type Index = HashGridIndex<int, 1, 16>;
    assert_eq!(Index::cell_of(0), 0);
    assert_eq!(Index::cell_of(15), 0);
    assert_eq!(Index::cell_of(16), 1);
    assert_eq!(Index::cell_of(-1), -1);
    assert_eq!(Index::cell_of(-16), -1);
    assert_eq!(Index::cell_of(-17), -2);
    assert_eq!(Index::cell_of(int::MAX), int::MAX as i64 / 16);
    assert_eq!(HashGridIndex::<float, 1, 16>::cell_of(-0.5), -1);
}

#[test]
fn a_point_entity_is_found() {
    let mut world = SpatialRect2i::<()>::new();
    let point = world.insert(rect2i(3, 4, 0, 0), ());
    assert_eq!(world.query_point(vec2i(3, 4)).map(|e| e.id).collect::<Vec<_>>(), [point]);
    assert_eq!(world.iter_rect(rect2i(0, 0, 3, 4)).count(), 1);
    assert_eq!(world.iter_rect(rect2i(0, 0, 2, 4)).count(), 0);
}

#[test]
fn the_speed_is_a_margin_in_the_index() {
    let mut world = Spatial2i::<char>::new();
    let a = world.insert_with_speed(rect2i(0, 0, 1, 1), 4, 'a');
    let b = world.insert(rect2i(10, 10, 1, 1), 'b');
    assert_eq!((world.speed(a), world.speed(b)), (Some(4), Some(0)));

    // Inside its margin, then outside of it: always found at its new place.
    for step in 1..=10 {
        world.translate(a, vec2i(1, 0));
        assert_eq!(world.query_point(vec2i(step, 0)).map(|e| e.id).collect::<Vec<_>>(), [a]);
        assert_eq!(world.query_point(vec2i(step - 2, 0)).count(), 0);
    }
    assert!(world.set_speed(a, 0));
    assert!(world.set_pos(a, vec2i(10, 10)));
    assert_eq!(world.query_point(vec2i(10, 10)).count(), 2);
    assert_eq!(world.bounding_box(), Some(rect2i(10, 10, 1, 1)));
}

#[cfg(feature = "serde")]
#[test]
fn serde_keeps_the_ids_and_ignores_the_acceleration() {
    use hexga_encoding::markup::*;

    let mut world = SpatialRect2i::<char>::new();
    let a = world.insert(rect2i(0, 0, 2, 2), 'a');
    let b = world.insert(rect2i(10, 10, 2, 2), 'b');
    world.remove(a);
    // In the slot of `a`, with another generation.
    let c = world.insert(rect2i(5, 5, 1, 1), 'c');

    let json = world.to_json().unwrap();
    let linear: SpatialRectOf<char, int, 2, SpatialLinear> = SpatialRectOf::from_json(&json).unwrap();
    assert_eq!(linear.to_json().unwrap(), json);
    assert_eq!(linear.get(c), Some(&'c'));
    assert_eq!(linear.get(a), None);
    assert_eq!(linear.query_point(vec2i(11, 11)).map(|e| e.id).collect::<Vec<_>>(), [b]);

    let back = SpatialRect2i::<char>::from_json(&json).unwrap();
    assert_eq!(back, world);
    assert_eq!(back.iter_rect(rect2i(0, 0, 20, 20)).count(), 2);
}

#[cfg(feature = "serde")]
#[test]
fn serde_keeps_the_speed_not_the_margin() {
    use hexga_encoding::markup::*;

    let mut world = Spatial2i::<char>::new();
    let a = world.insert_with_speed(rect2i(0, 0, 1, 1), 5, 'a');
    world.translate(a, vec2i(2, 0));

    let json: String = world.to_json().unwrap().split_whitespace().collect();
    assert!(json.as_str().contains(r#""value":"a","speed":5"#), "{json}");
    let back = Spatial2i::<char>::from_json(&json).unwrap();
    assert_eq!(back, world);
    assert_eq!(back.query_point(vec2i(2, 0)).count(), 1);

    // The speed is optional: 0 by default.
    let without_speed = Spatial2i::<char>::from_json(&json.replace(r#","speed":5"#, "")).unwrap();
    assert_eq!(without_speed.speed(a), Some(0));
}

#[test]
fn entries_and_iteration() {
    let mut world = Spatial2i::<u32>::new();
    let a = world.insert_with_speed(rect2i(0, 0, 2, 2), 3, 10);
    let b = world.insert(rect2i(5, 5, 1, 1), 20);

    // At most one entity for an id.
    let entry = world.at(a).next().unwrap();
    assert_eq!((entry.id, entry.bounding_box, *entry.value), (a, rect2i(0, 0, 2, 2), 10));
    for entry in world.at_mut(b) {
        *entry.value += 1;
    }
    assert_eq!(world[b], 21);

    for entry in &mut world {
        *entry.value *= 2;
    }
    let borrowed: Vec<_> = (&world).into_iter().map(|e| (e.id, *e.value)).collect();
    assert_eq!(borrowed, [(a, 20), (b, 42)]);
    assert_eq!(world.bounding_box_of([a, b]), Some(rect2i(0, 0, 6, 6)));
    assert_eq!(world.bounding_box(), Some(rect2i(0, 0, 6, 6)));

    let owned: Vec<_> = world.into_iter().collect();
    assert_eq!(owned, [SpatialEntry::new(a, rect2i(0, 0, 2, 2), 20), SpatialEntry::new(b, rect2i(5, 5, 1, 1), 42)]);
}

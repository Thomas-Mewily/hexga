use super::*;
use std::collections::BTreeMap;

/// A small deterministic random generator.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn range(&mut self, min: i64, max: i64) -> int {
        (min + (self.next() % (max - min + 1) as u64) as i64) as int
    }
    fn pos(&mut self, spread: i64) -> Vec2i {
        vec2i(self.range(-spread, spread), self.range(-spread, spread))
    }
}

/// The cells of the grid inside the rectangle.
fn in_rect<T, S: InfiniteStorage>(grid: &InfiniteGrid<T, 2, S>, rect: Rect2i) -> impl Iterator<Item = InfiniteGridEntryRef<'_, T, int, 2>> {
    let mut view = grid.view();
    view.crop(rect);
    view.into_iter()
}

fn sorted<'a>(cells: impl Iterator<Item = InfiniteGridEntryRef<'a, u32, int, 2>>) -> Vec<(Vec2i, u32)> {
    let mut values: Vec<_> = cells.map(|cell| (cell.key, *cell.value)).collect();
    values.sort();
    values
}

/// Random changes, checked against a `BTreeMap`.
fn behaves_like_a_map<S: InfiniteStorage>(spread: i64)
where
    InfiniteGrid<u32, 2, S>: Clone,
{
    let mut grid = InfiniteGrid::<u32, 2, S>::new();
    let mut expected = BTreeMap::<Vec2i, u32>::new();
    let mut rng = Lcg(7);

    for step in 0..3000 {
        let pos = rng.pos(spread);
        match rng.next() % 4 {
            0 | 1 => assert_eq!(grid.insert(pos, step), expected.insert(pos, step)),
            2 => assert_eq!(grid.remove(pos), expected.remove(&pos)),
            _ => assert_eq!(grid.get(pos), expected.get(&pos)),
        }
        assert_eq!(grid.len(), expected.len());

        if step % 50 == 0 {
            let rect = Rectangle::new(rng.pos(spread), vec2i(rng.range(0, spread), rng.range(0, spread)));
            let inside = |pos: &Vec2i| rect.is_inside(*pos);
            let want: Vec<_> = expected.iter().filter(|(pos, _)| inside(pos)).map(|(pos, value)| (*pos, *value)).collect();
            assert_eq!(sorted(in_rect(&grid, rect)), want, "query {rect:?}");

            let mut view = grid.view_mut();
            view.crop(rect);
            for cell in view {
                *cell.value += 1;
            }
            expected.iter_mut().filter(|(pos, _)| inside(pos)).for_each(|(_, value)| *value += 1);
            assert_eq!(sorted(grid.view().into_iter()), expected.iter().map(|(pos, value)| (*pos, *value)).collect::<Vec<_>>());
        }
    }

    // Many values at once.
    let keys: Vec<Vec2i> = expected.keys().copied().take(2).collect();
    let [a, b] = grid.get_many_mut([keys[0], keys[1]]).unwrap();
    std::mem::swap(a, b);
    assert_eq!(grid.get(keys[0]), expected.get(&keys[1]));
    assert!(grid.swap(keys[0], keys[1]));
    assert_eq!(grid.try_get_many_mut([keys[0], keys[0]]).unwrap_err(), ManyMutError::OverlappingIndices);
    let empty = (0..).map(|_| rng.pos(spread)).find(|pos| !expected.contains_key(pos)).unwrap();
    assert_eq!(grid.try_get_many_mut([keys[0], empty]).unwrap_err(), ManyMutError::IndexOutOfBounds);
    assert_eq!(grid.try_get(empty), Err(MissingKey::new(empty)));

    // Moved out, borrowed and borrowed mutably: the same cells.
    let owned: Vec<_> = grid.clone().into_iter().map(|cell| (cell.key, cell.value)).collect();
    assert_eq!(owned.len(), grid.len());
    assert!(owned.iter().all(|(pos, value)| grid.get(*pos) == Some(value)));
    for cell in &mut grid {
        *cell.value += 1;
    }
    assert_eq!(sorted((&grid).into_iter()), expected.iter().map(|(pos, value)| (*pos, *value + 1)).collect::<Vec<_>>());
    grid.clear();
    assert!(grid.is_empty() && grid.view().into_iter().next().is_none());
}

#[test]
fn chunk_behaves_like_a_map() {
    behaves_like_a_map::<InfiniteStorageChunk>(100);
    behaves_like_a_map::<InfiniteStorageChunk<3>>(100);
    behaves_like_a_map::<InfiniteStorageChunk<1>>(20);
}

#[test]
fn hash_map_behaves_like_a_map() {
    behaves_like_a_map::<InfiniteStorageHashMap>(1_000);
}

#[test]
fn origin_behaves_like_a_map() {
    behaves_like_a_map::<InfiniteStorageSpanningFromOrigin>(30);
}

#[test]
fn far_and_negative_positions() {
    let mut grid = InfiniteGrid2::<char>::new();
    grid.insert(vec2i(int::MIN, int::MAX), 'a');
    grid.insert(vec2i(-1, -1), 'b');
    grid.insert(vec2i(-16, 15), 'c');
    assert_eq!(grid[vec2i(int::MIN, int::MAX)], 'a');
    assert_eq!(grid.get(vec2i(-1, -1)), Some(&'b'));
    assert_eq!(grid.get(vec2i(15, -16)), None);
    assert_eq!(sorted_chars(in_rect(&grid, rect2i(-16, -1, 16, 17))), [(vec2i(-16, 15), 'c'), (vec2i(-1, -1), 'b')]);
    // The whole grid, the far position included.
    assert_eq!(grid.view().into_iter().count(), 3);
}

fn sorted_chars<'a>(cells: impl Iterator<Item = InfiniteGridEntryRef<'a, char, int, 2>>) -> Vec<(Vec2i, char)> {
    let mut values: Vec<_> = cells.map(|cell| (cell.key, *cell.value)).collect();
    values.sort();
    values
}

#[cfg(feature = "serde")]
#[test]
fn every_storage_serializes_the_same() {
    use hexga_encoding::markup::*;

    let values = [(vec2i(3, -2), 'a'), (vec2i(-7, 0), 'b'), (vec2i(0, 5), 'c')];
    let chunk: InfiniteGrid<char, 2> = values.into_iter().collect();
    let hash_map: InfiniteGrid<char, 2, InfiniteStorageHashMap> = values.into_iter().collect();
    let origin: InfiniteGrid<char, 2, InfiniteStorageSpanningFromOrigin> = values.into_iter().collect();

    let json = chunk.to_json().unwrap();
    assert_eq!(json.split_whitespace().collect::<String>(), r#"[[[-7,0],"b"],[[0,5],"c"],[[3,-2],"a"]]"#);
    assert_eq!(hash_map.to_json().unwrap(), json);
    assert_eq!(origin.to_json().unwrap(), json);

    let back = InfiniteGrid::<char, 2, InfiniteStorageHashMap>::from_json(&json).unwrap();
    assert_eq!(back, chunk);
    assert_eq!(chunk.with_storage::<InfiniteStorageSpanningFromOrigin>(), origin);
}

#[test]
fn origin_storage_refuses_far_positions() {
    let mut grid = InfiniteGrid::<u8, 3, InfiniteStorageSpanningFromOrigin>::new();
    assert_eq!(grid.try_insert(vec3i(int::MAX, 0, 0), 1), Err(1));
    #[cfg(feature = "serde")]
    {
        use hexga_encoding::markup::*;
        let far = format!("[[[{},0,0],1]]", int::MAX);
        assert!(InfiniteGrid::<u8, 3, InfiniteStorageSpanningFromOrigin>::from_json(&far).is_err());
    }
    // Removing the farthest value shrinks the storage.
    grid.insert(vec3i(0, 0, 0), 1);
    grid.insert(vec3i(-5, 2, 3), 2);
    grid.remove(vec3i(-5, 2, 3));
    assert_eq!(grid.len(), 1);
}

#[test]
fn spatial_interface() {
    let mut grid = InfiniteGrid2::<u8>::new();
    assert_eq!(grid.bounding_box(), None);
    grid.insert(vec2i(-2, 3), 1);
    grid.insert(vec2i(5, -1), 2);
    assert_eq!(grid.bounding_box(), Some(rect2i(-2, -1, 8, 5)));

    *grid.get_or_insert_with(vec2i(0, 0), || 10) += 1;
    *grid.get_or_insert_with(vec2i(0, 0), || 100) += 1;
    assert_eq!(grid[vec2i(0, 0)], 12);
    assert_eq!(grid.view().into_iter().count(), 3);

    // The hitbox of a cell is the shape of a cell, its bounding box is the cell.
    let cell = in_rect(&grid, rect2i(5, -1, 1, 1)).next().unwrap();
    let rect = rect2i(5, -1, 1, 1);
    assert_eq!((cell.key, *cell.hitbox, cell.bounding_box, *cell.value), (vec2i(5, -1), Rectangle::SIZED_ONE, rect, 2));
    assert_eq!(in_rect(&grid, rect2i(1, 1, 1, 1)).count(), 0);
    let mut view = grid.view_mut();
    view.crop(rect);
    for cell in view {
        *cell.value = 20;
    }
    assert_eq!(grid[vec2i(5, -1)], 20);

    // Moved out.
    let mut values: Vec<_> = grid.into_iter().map(|entry| entry.value).collect();
    values.sort();
    assert_eq!(values, [1, 12, 20]);
}

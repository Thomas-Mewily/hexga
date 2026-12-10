//! The [`EditPolicy`] stored in a grid, an infinite grid and a spatial: told what changes, never serialized or compared.
use hexga_core::prelude::*;
use hexga_generational::gen_id::Generation;
use hexga_generational::prelude::*;
use hexga_math::prelude::*;
use hexga_spatial::prelude::*;
use hexga_spatial::SpatialAccelerationDefault;
use std::fmt::Debug;

/// Records what it is told.
#[derive(Clone, Default, Debug, PartialEq)]
struct Log(Vec<String>);

impl<K: Debug, H: Debug> EditPolicy<K, H> for Log {
    fn inserted(&mut self, key: K, _: &H) {
        self.0.push(inserted(key));
    }
    fn removed(&mut self, key: K, _: &H) {
        self.0.push(removed(key));
    }
    fn moved(&mut self, key: K, from: &H, to: &H) {
        self.0.push(format!("moved {key:?} {from:?} {to:?}"));
    }
    fn edited(&mut self, key: K, _: &H) {
        self.0.push(edited(key));
    }
    fn changed_all(&mut self) {
        self.0.push(CHANGED_ALL.to_string());
    }
}

const CHANGED_ALL: &str = "changed all";
fn inserted<K: Debug>(key: K) -> String {
    format!("inserted {key:?}")
}
fn removed<K: Debug>(key: K) -> String {
    format!("removed {key:?}")
}
fn edited<K: Debug>(key: K) -> String {
    format!("edited {key:?}")
}
/// What was told since the last call.
fn told(log: &mut Log) -> Vec<String> {
    std::mem::take(&mut log.0)
}

#[test]
fn a_grid_tells_the_cells_it_hands_out_to_change() {
    let mut grid = Grid2::<int>::from_fn(vec2i(4, 4), |p| p.x + 10 * p.y).with_policy(Log::default());
    assert!(told(grid.policy_mut()).is_empty(), "building it tells nothing");

    // Reading tells nothing.
    let _ = (grid[vec2i(1, 1)], grid.get(vec2i(2, 2)), grid.view().cells().count());
    assert!(told(grid.policy_mut()).is_empty());

    // A cell, not an outside one.
    grid[vec2i(1, 2)] = 99;
    assert!(grid.get_mut(vec2i(9, 9)).is_none());
    assert_eq!(told(grid.policy_mut()), [edited(vec2i(1, 2))]);
    let [a, b] = grid.get_many_mut([vec2i(0, 0), vec2i(3, 3)]).unwrap();
    (*a, *b) = (1, 2);
    assert_eq!(told(grid.policy_mut()), [edited(vec2i(0, 0)), edited(vec2i(3, 3))]);
    assert!(grid.get_many_mut([vec2i(0, 0), vec2i(0, 0)]).is_none());
    assert!(told(grid.policy_mut()).is_empty(), "nothing was handed out");

    // A view tells the cells it changes, not the ones it can reach.
    {
        let mut view = grid.view_mut();
        view.crop(Rect2i::new(vec2i(1, 1), vec2i(2, 1)));
        view.for_each_cells_mut(|(_, cell)| *cell += 1);
    }
    assert_eq!(told(grid.policy_mut()), [edited(vec2i(1, 1)), edited(vec2i(2, 1))]);

    // What can't be located.
    grid.values_mut();
    assert_eq!(told(grid.policy_mut()), [CHANGED_ALL]);
    grid[vec2i(0, 0)] = 7;
    assert!(grid.set_rect(Rect2i::new(vec2i(1, 1), vec2i(2, 2))));
    assert_eq!(grid.size(), vec2i(2, 2));
    // The policy is the one of the grid: what it was told before is still there.
    assert_eq!(told(grid.policy_mut()), [edited(vec2i(0, 0)), CHANGED_ALL.to_string()]);
}

#[test]
fn the_policy_follows_the_grid_and_is_ignored_by_the_comparisons() {
    let mut grid = Grid2::<int>::from_fn(vec2i(2, 2), |p| p.x).with_policy(Log::default());
    grid[vec2i(0, 0)] = 5;
    let clone = grid.clone();
    assert_eq!(clone.policy(), grid.policy(), "cloned with the grid");
    assert_eq!(clone, grid);

    // Mapped: the values are new, the policy is the same one and is told.
    let mapped = Map::map(grid.clone(), |cell| cell * 2);
    assert_eq!(mapped.policy().0, [edited(vec2i(0, 0)), CHANGED_ALL.to_string()]);
    let mapped = grid.map_into(|cell| cell as f32);
    assert_eq!(mapped.policy().0, [edited(vec2i(0, 0)), CHANGED_ALL.to_string()]);

    // A grid built from nothing has the default one.
    let copy = mapped.view().subgrid(Rect2i::new(Vec2i::ZERO, Vec2i::ONE));
    assert!(copy.policy().0.is_empty());
}

type WatchedSpatial = SpatialOf<char, int, 2, SpatialAccelerationDefault, Generation, GenVecOf<SpatialEntity<char, int, 2>, Generation>, Log>;

#[test]
fn a_spatial_tells_its_inserts_removals_moves_and_edits() {
    let mut world = WatchedSpatial::new();
    let a = world.insert(rect2i(0, 0, 2, 2), 'a');
    let b = world.insert(rect2i(5, 5, 1, 1), 'b');
    assert_eq!(told(world.policy_mut()), [inserted(a), inserted(b)]);

    // Reading tells nothing.
    let _ = (world[a], world.get(b), world.rect(a), world.query_point(vec2i(0, 0)).count(), world.view().into_iter().count());
    assert!(told(world.policy_mut()).is_empty());

    assert!(world.set_rect(a, rect2i(0, 0, 3, 3)));
    assert!(world.set_rect(a, rect2i(0, 0, 3, 3)), "the same rectangle: nothing moved");
    assert_eq!(told(world.policy_mut()), [format!("moved {a:?} {:?} {:?}", rect2i(0, 0, 2, 2), rect2i(0, 0, 3, 3))]);

    world[b] = 'B';
    assert_eq!(told(world.policy_mut()), [edited(b)]);

    // Everything that can be changed through the entries.
    for mut entry in &mut world {
        *entry = 'x';
    }
    assert_eq!(told(world.policy_mut()), [CHANGED_ALL]);

    // Removed: the value is handed out to the filter first.
    world.retain(|value| *value != 'x');
    assert_eq!(told(world.policy_mut()), [edited(a), removed(a), edited(b), removed(b)]);

    let c = world.insert(rect2i(0, 0, 1, 1), 'c');
    world.clear();
    assert_eq!(told(world.policy_mut()), [inserted(c), CHANGED_ALL.to_string()]);

    // Kept by a clone, and ignored by the comparison.
    world.insert(rect2i(1, 1, 1, 1), 'd');
    told(world.policy_mut());
    let mut clone = world.clone();
    assert_eq!(clone.policy(), world.policy());
    clone.policy_mut().0.push("something else".to_string());
    assert_eq!(clone, world);
}

type WatchedInfinite = InfiniteGrid<char, 2, InfiniteStorageChunk, Log>;

#[test]
fn an_infinite_grid_tells_its_inserts_removals_and_edits() {
    let mut grid = WatchedInfinite::new();
    grid.insert(vec2i(0, 0), 'a');
    grid.insert(vec2i(0, 0), 'b');
    grid.insert(vec2i(5, 5), 'c');
    assert_eq!(told(grid.policy_mut()), [inserted(vec2i(0, 0)), inserted(vec2i(0, 0)), inserted(vec2i(5, 5))]);

    // Reading tells nothing.
    let _ = (grid[vec2i(5, 5)], grid.get(vec2i(0, 0)), grid.get(vec2i(9, 9)), grid.view().into_iter().count());
    assert!(told(grid.policy_mut()).is_empty());

    // A cell, not an empty one.
    grid[vec2i(5, 5)] = 'd';
    assert!(grid.get_mut(vec2i(9, 9)).is_none());
    assert_eq!(told(grid.policy_mut()), [edited(vec2i(5, 5))]);
    let [x, y] = grid.get_many_mut([vec2i(0, 0), vec2i(5, 5)]).unwrap();
    (*x, *y) = ('x', 'y');
    assert_eq!(told(grid.policy_mut()), [edited(vec2i(0, 0)), edited(vec2i(5, 5))]);

    assert_eq!(grid.remove(vec2i(0, 0)), Some('x'));
    assert_eq!(grid.remove(vec2i(0, 0)), None);
    assert_eq!(told(grid.policy_mut()), [removed(vec2i(0, 0))]);

    // What can't be located: a mutable view (its cells are reached through the storage).
    let _ = grid.view_mut();
    assert_eq!(told(grid.policy_mut()), [CHANGED_ALL]);
    grid[vec2i(5, 5)] = 'z';

    // The same values in another storage keep the policy.
    let other = grid.clone().with_storage::<InfiniteStorageHashMap>();
    assert_eq!(other.policy(), grid.policy());
    assert_eq!(other, grid);
    grid.clear();
    assert_eq!(told(grid.policy_mut()), [edited(vec2i(5, 5)), CHANGED_ALL.to_string()]);
}

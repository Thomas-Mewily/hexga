//! An infinite grid: a value at any position, stored with the storage chosen by a zero sized marker.
//!
//! `cargo run -p hexga_spatial --example infinite_grid`
use hexga_core::prelude::*;
use hexga_encoding::markup::*;
use hexga_math::prelude::*;
use hexga_spatial::prelude::*;

/// The values inside the area, with a space for an empty position.
fn print_area<S: InfiniteStorage>(grid: &InfiniteGrid<char, 2, S>, area: Rect2i) {
    let mut image = Grid2::new_uniform(area.size, ' ');
    let mut view = grid.view();
    view.crop(area);
    for cell in view {
        image[cell.key() - area.pos] = *cell.value();
    }
    println!("{image}");
}

fn main() {
    // Square chunks of 16x16 cells by default: good for values close to each other, anywhere.
    let mut world = InfiniteGrid2::<char>::new();
    world.insert(vec2i(0, 0), '@');
    for x in -4..=4 {
        world.insert(vec2i(x, 2), '=');
    }
    // A treasure far away: only its chunk is stored.
    world.insert(vec2i(1_000_000, -300), '$');
    println!("{} values, bounding box: {:?}", world.len(), world.bounding_box());

    // An empty position has no value.
    assert_eq!(world.get(vec2i(5, 5)), None);
    *world.get_or_insert_with(vec2i(3, 0), || '0') = 'o';
    print_area(&world, rect2i(-5, -1, 11, 4));

    // Several values at once: the player swaps with a plank of the bridge.
    world.swap(vec2i(0, 0), vec2i(-4, 2));
    print_area(&world, rect2i(-5, -1, 11, 4));

    // Another storage: the same values, the same behavior.
    let hash_map = world.clone().with_storage::<InfiniteStorageHashMap>();
    assert_eq!(world, hash_map);
    // One vector growing from the origin: only for values packed around it (the treasure would need about 4 * 10^12 cells).
    let near_origin: InfiniteGrid<char, 2, InfiniteStorageSpanningFromOrigin> =
        world.view().into_iter().filter(|cell| cell.key().x.abs() < 10).map(|cell| (cell.key(), *cell.value())).collect();
    println!("{} values near the origin", near_origin.len());

    // The same serialization for every storage: the (position, value), sorted by position.
    println!("{}", hash_map.to_json().unwrap().split_whitespace().collect::<String>());
}

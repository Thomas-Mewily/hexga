//! A dense grid: a value for each cell of its rectangle.
//!
//! `cargo run -p hexga_spatial --example grid`
use hexga_compress::CompressIndexedHash;
use hexga_core::prelude::*;
use hexga_encoding::markup::*;
use hexga_math::prelude::*;
use hexga_spatial::SerdeGrid;
use hexga_spatial::prelude::*;

fn main() {
    // A 10x5 room: walls on the border, floor inside.
    let mut room = Grid2::from_fn(vec2i(10, 5), |p| if p.x == 0 || p.y == 0 || p.x == 9 || p.y == 4 { '#' } else { '.' });
    room[vec2i(2, 2)] = '@';
    println!("{room}");

    // The cells inside a rectangle (its end excluded): the 5x5 cells around the player.
    let around = rect2i(0, 0, 5, 5);
    let walls = room.query(around).filter(|(_, cell)| **cell == '#').count();
    println!("walls around the player: {walls}");

    // Changed through a rectangle: a pond.
    for (_, cell) in room.query_mut(rect2i(5, 1, 3, 2)) {
        *cell = '~';
    }
    println!("{room}");

    // Like every spatial data structure (`ISpatial`): the cell of a value, the bounds of all of them.
    println!("cell of the player: {:?}", room.rect_of(vec2i(2, 2)));
    println!("bounds: {:?}", room.bounds());

    // Serialized as is, or with a palette of the unique values (the tiles repeat a lot).
    let compact = |json: String| json.split_whitespace().collect::<String>();
    println!("as is: {}", compact(room.to_json().unwrap()));
    println!("with a palette: {}", compact(room.with_serde::<SerdeGrid<CompressIndexedHash>>().to_json().unwrap()));
}

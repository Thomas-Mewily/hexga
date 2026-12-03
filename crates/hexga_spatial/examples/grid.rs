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

    for g in room.iter()
    {
        
    }

    for g in hexga_spatial::IGridView::cells(&room)
    {

    }
    for g in hexga_core::iter::IterExt::iter(&room)
    {

    }


    // The cells inside a rectangle (its end excluded): the 5x5 cells around the player.
    let around = rect2i(0, 0, 5, 5);
    let walls = room.iter_rect(around).filter(|cell| *cell.value == '#').count();
    println!("walls around the player: {walls}");

    // Changed through a rectangle: a pond.
    for cell in room.iter_rect_mut(rect2i(5, 1, 3, 2)) {
        *cell.value = '~';
    }
    println!("{room}");

    // Like every spatial data structure: an entry is the key (the position), where it is (its cell) and the value.
    let player = room.at(vec2i(2, 2)).next().unwrap();
    println!("player: {player:?}");
    println!("bounding box: {:?}", room.bounding_box());

    // Serialized as is, or with a palette of the unique values (the tiles repeat a lot).
    let compact = |ron: String| ron.split_whitespace().collect::<String>();
    println!("as is: {}", compact(room.to_ron().unwrap()));
    println!("with a palette: {}", compact(room.with_serde::<SerdeGrid<CompressIndexedHash>>().to_ron().unwrap()));
}

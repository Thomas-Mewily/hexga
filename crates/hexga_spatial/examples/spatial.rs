//! Entities with a rectangle: `SpatialRect` for the ones that don't move, `Spatial` for the ones that move often.
//!
//! `cargo run -p hexga_spatial --example spatial`
use hexga_core::prelude::*;
use hexga_math::prelude::*;
use hexga_spatial::prelude::*;

/// Works with every spatial data structure, grids included.
fn count_in<S: ISpatialRef<float, 2>>(spatial: &S, rect: Rect2) -> usize {
    spatial.iter_rect(rect).count()
}

fn main() {
    // The walls of the level: they never move.
    let mut walls = SpatialRect2::<String>::new();
    walls.insert(rect2(10., -5., 1., 10.), "east wall".to_owned());
    walls.insert(rect2(-11., -5., 1., 10.), "west wall".to_owned());
    walls.insert(rect2(-10., 4., 20., 1.), "roof".to_owned());

    // Bullets, with their velocity as value. They move every frame: their speed (about the distance per second)
    // is a margin around them in the index, so most moves don't move them in the index.
    let mut bullets = Spatial2::<Vec2>::new();
    for (i, velocity) in [vec2(12., 0.), vec2(-8., 1.), vec2(3., 9.), vec2(0.5, 0.)].into_iter().enumerate() {
        let speed = velocity.x.abs().max(velocity.y.abs());
        bullets.insert_with_speed(rect2(0., i as float * 0.5, 0.2, 0.2), speed, velocity);
    }
    let level = rect2(-11., -5., 22., 10.);
    println!("in the level: {} walls, {} bullets", count_in(&walls, level), count_in(&bullets, level));

    let dt: float = 1. / 60.;
    for frame in 1..=180 {
        let moves: Vec<_> = bullets.entries().map(|bullet| (bullet.id, *bullet.value * dt)).collect();
        for (id, delta) in moves {
            bullets.translate(id, delta);
        }

        // A bullet touching a wall is removed.
        let hits: Vec<_> = bullets
            .entries()
            .filter_map(|bullet| walls.iter_rect(bullet.bounding_box).next().map(|wall| (bullet.id, wall.value.to_owned())))
            .collect();
        for (id, wall) in hits {
            let bullet = bullets.remove(id).unwrap();
            println!("frame {frame:3}: a bullet hit the {wall} at {:?}", bullet.rect.pos);
        }
    }
    println!("still flying: {:?}", bullets.entries().map(|bullet| bullet.bounding_box.pos).collect::<Vec<_>>());
}

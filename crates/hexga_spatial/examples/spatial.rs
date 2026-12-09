//! Entities with a rectangle: `Spatial` for the ones that don't move, `Spatial` for the ones that move often.
//!
//! `cargo run -p hexga_spatial --example spatial`
use hexga_core::prelude::*;
use hexga_math::prelude::*;
use hexga_spatial::prelude::*;
// Not in the prelude: its `iter` would be ambiguous with the one of `hexga_core` for a concrete type.
// Its `iter` is sorted by key; `iter_non_determinist` (and `into_iter`) follow the storage.
use hexga_spatial::{ISpatialIter, SpatialNearestSearch};

/// Works with every spatial data structure, grids included.
fn count_in<S, K, V, H>(spatial: &S, rect: Rect2) -> usize
where
    S: ISpatialGetView<K, V, H, float, 2>,
    K: SpatialKey,
    H: SpatialHitbox<float, 2>,
{
    let mut view = spatial.view();
    view.crop(rect);
    // Only counted: the order doesn't matter.
    view.iter_non_determinist().count()
}

fn main() {
    // The walls of the level: they never move.
    let mut walls = Spatial2::<String>::new();
    walls.insert(rect2(10., -5., 1., 10.), "east wall".to_owned());
    walls.insert(rect2(-11., -5., 1., 10.), "west wall".to_owned());
    walls.insert(rect2(-10., 4., 20., 1.), "roof".to_owned());

    // Bullets, with their velocity as value. They move every frame.
    let mut bullets = Spatial2::<Vec2>::new();
    for (i, velocity) in [vec2(12., 0.), vec2(-8., 1.), vec2(3., 9.), vec2(0.5, 0.)].into_iter().enumerate() {
        bullets.insert(rect2(0., i as float * 0.5, 0.2, 0.2), velocity);
    }
    let level = rect2(-11., -5., 22., 10.);
    println!("in the level: {} walls, {} bullets", count_in(&walls, level), count_in(&bullets, level));

    let dt: float = 1. / 60.;
    for frame in 1..=180 {
        // One bullet at a time: a bullet whose rectangle changed is moved in the index when its entry is dropped.
        bullets.for_each_move(|mut bullet| {
            let pos = bullet.pos() + *bullet.value() * dt;
            bullet.set_pos(pos);
        });

        // A bullet touching a wall is removed.
        // Sorted by key: the same hits, in the same order, at every run.
        let hits: Vec<_> = ISpatialIter::iter(&bullets.view())
            .filter_map(|bullet| {
                let mut view = walls.view();
                view.crop(bullet.bounding_box());
                ISpatialIter::iter(&view).next().map(|wall| (bullet.key(), wall.value().to_owned()))
            })
            .collect();
        for (id, wall) in hits {
            let bullet = bullets.remove(id).unwrap();
            println!("frame {frame:3}: a bullet hit the {wall} at {:?}", bullet.rect.pos);
        }
    }
    println!("still flying: {:?}", ISpatialIter::iter(&bullets.view()).map(|bullet| bullet.bounding_box().pos).collect::<Vec<_>>());

    // Many nearest searches: one buffer, so its allocations are reused.
    let mut buffer = SpatialNearestSearch::default();
    for from in [vec2(-10., 0.), vec2(10., 0.)] {
        if let Some(wall) = walls.view().iter_nearest_in(&mut buffer, SpatialNearest::new(from)).next() {
            println!("the wall nearest to {from:?}: {}", wall.value());
        }
    }
}

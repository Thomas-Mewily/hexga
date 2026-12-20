//! Compares the accelerations of a [`Spatial`] ([`SpatialAcceleration`]): walls, and rectangles bouncing
//! on the walls and on each other.
//!
//! - Left / Right: switches to the previous / next acceleration (Linear, HashGrid with cells of 1, 2, 4, 8 and 16, HashGridAdaptive,
//!   TreeBi, TreeR, TreeKD, Adaptive).
//!   The entities keep their ids.
//! - Up / Down: adds movers around the cursor or removes the closest movers, resizing the room.
//!   The step is the greater of 100 movers or 5% of the current movers (rounded down).
//! - P / Enter: pauses or resumes the simulation.
//! - Left click on an entity: shows / hides its bounding box (magenta) and its rectangle in the index (cyan).
//! - Middle click: toggles a path through the 16 nearest neighbors of the clicked entity, the nearest first: each
//!   step is the shortest segment from a hitbox to the next one.
//! - Right click: shows / hides the structure of the acceleration: the cells of a hash grid, or the boxes of a
//!   tree. Colored by their number of entities (blue: few, red: many), the boxes of a tree outlined by depth.
//! - Left mouse button held: drags the view. Scroll: zooms.
//!
//! The window title shows the acceleration and its stats: the entities, how many moved and were moved in the index
//! per frame, the time spent moving them, and the structure of the acceleration. The background lines are every
//! unit, brighter every 10 units.
//!
//! `cargo run -p hexga_spatial --example visual_spatial --release`
use hexga_engine::prelude::*;
use hexga_engine::random::RngDummy64;
use hexga_spatial::{AdaptiveChoice, SpatialHashGridPolicy, HashGridIndex, SpatialHashGridPolicyRuntime, SpatialHashGridPolicyRuntimeOf, SpatialAdaptive, SpatialHashGridAdaptive, SpatialHashGridRuntime, SpatialLinear, SpatialTreeBi, SpatialTreeR, SpatialTreeKD, TreeKDIndex, SpatialTreeKDPolicy, TreeBiIndex, SpatialTreeBiPolicy, TreeRIndex, SpatialTreeRPolicy};

const DEFAULT_MOVERS: usize = 1000;
const MIN_MOVER_STEP: usize = 100;
/// The number of nearest neighbors in the path of a middle click.
const NEAREST_PATH_LEN: usize = 16;
/// Room dimensions at the default mover count, in world units.
const WIDTH: float = 112.;
const HEIGHT: float = 63.;
const MAX_MOVER_SIZE: float = 1.8;
/// The speed of a moving rectangle in the index: a margin kept around it, so it moves about this distance
/// before being moved in the index.
const MOVER_SPEED: float = 1.;
/// The seconds a rectangle stays still after a collision.
const COLLISION_PAUSE: float = 0.0;
/// The seconds a rectangle fades from red back to its color after a collision.
const COLLISION_FLASH: float = 1.;
/// Two rectangles closer than this on an axis are not side by side (a float rounded after a contact).
const EPSILON: float = 1e-4;
/// How often the stats of the title are refreshed.
const STATS_PERIOD: Time = Time::from_secs(0.5);
/// A press moving the cursor less than this (in pixels) is a click, not a drag.
const CLICK_DISTANCE: float = 5.;

/// What is inside the spatial.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Entity {
    kind: Kind,
    /// Toggled by a click.
    show_bounding_box: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Wall,
    Mover {
        velocity: Vec2,
        /// The seconds left without moving, after a collision.
        pause: float,
        /// The seconds left of the red flash, after a collision.
        flash: float,
        /// Its rectangle in the index: grown by [`MOVER_SPEED`] when it was last moved in the index.
        /// Only kept to count the moves in the index and to draw it (the spatial does the same).
        indexed: Rect2,
    },
}

impl Entity {
    fn new(kind: Kind) -> Self {
        Self { kind, show_bounding_box: false }
    }
}

type World<A> = Spatial<Entity, 2, A>;
type EntityID = SpatialID<Entity, float, 2>;

/// The sizes of the cells of the hash grid to compare, in world units.
const CELL_SIZES: [float; 5] = [1., 2., 4., 8., 16.];

/// The same entities, with each acceleration to compare.
enum Worlds {
    Linear(World<SpatialLinear>),
    /// With a size of [`CELL_SIZES`].
    HashGrid(World<SpatialHashGridRuntime>),
    /// Chooses the size of its cells itself.
    HashGridAdaptive(World<SpatialHashGridAdaptive>),
    TreeBi(World<SpatialTreeBi>),
    TreeR(World<SpatialTreeR>),
    TreeKD(World<SpatialTreeKD>),
    /// Chooses itself between an adaptive hash grid, a TreeBi and a TreeR.
    Adaptive(World<SpatialAdaptive>),
}

/// Runs `$body` with `$world` bound to the spatial, whatever its acceleration.
macro_rules! with_world {
    ($worlds:expr, $world:ident => $body:expr) => {
        match $worlds {
            Worlds::Linear($world) => $body,
            Worlds::HashGrid($world) => $body,
            Worlds::HashGridAdaptive($world) => $body,
            Worlds::TreeBi($world) => $body,
            Worlds::TreeR($world) => $body,
            Worlds::TreeKD($world) => $body,
            Worlds::Adaptive($world) => $body,
        }
    };
}

/// A hash grid index with cells of this size.
fn hash_grid(cell_size: float) -> HashGridIndex<float, 2, SpatialHashGridPolicyRuntime> {
    HashGridIndex::new(SpatialHashGridPolicyRuntimeOf::new(cell_size))
}

impl Worlds {
    fn name(&self) -> String {
        match self {
            Worlds::Linear(_) => "Linear".to_owned(),
            Worlds::HashGrid(world) => format!("HashGrid {}", world.index().cell_size()),
            Worlds::HashGridAdaptive(world) => format!("HashGridAdaptive {}", world.index().cell_size()),
            Worlds::TreeBi(_) => "TreeBi".to_owned(),
            Worlds::TreeR(_) => "TreeR".to_owned(),
            Worlds::TreeKD(_) => "TreeKD".to_owned(),
            Worlds::Adaptive(world) => format!("Adaptive ({})", world.index().choice().name()),
        }
    }

    /// Switches acceleration while keeping the same entities and ids.
    fn cycle(self, forward: bool) -> Self {
        match self {
            Worlds::Linear(world) if forward => Worlds::HashGrid(World::from_entities_with_index(world.into_entities(), hash_grid(CELL_SIZES[0]))),
            Worlds::Linear(world) => Worlds::Adaptive(World::from_entities(world.into_entities())),
            Worlds::HashGrid(mut world) => {
                let size = world.index().cell_size();
                let step = if forward { 1 } else { -1 };
                let next_size = CELL_SIZES.iter()
                    .position(|&s| s == size)
                    .and_then(|i| i.checked_add_signed(step))
                    .and_then(|i| CELL_SIZES.get(i));
                match next_size {
                    Some(&next) => {
                        world.set_index(hash_grid(next));
                        Worlds::HashGrid(world)
                    }
                    None if forward => Worlds::HashGridAdaptive(World::from_entities(world.into_entities())),
                    None => Worlds::Linear(World::from_entities(world.into_entities())),
                }
            }
            Worlds::HashGridAdaptive(world) if forward => Worlds::TreeBi(World::from_entities(world.into_entities())),
            Worlds::HashGridAdaptive(world) => Worlds::HashGrid(World::from_entities_with_index(world.into_entities(), hash_grid(CELL_SIZES[CELL_SIZES.len() - 1]))),
            Worlds::TreeBi(world) if forward => Worlds::TreeR(World::from_entities(world.into_entities())),
            Worlds::TreeBi(world) => Worlds::HashGridAdaptive(World::from_entities(world.into_entities())),
            Worlds::TreeR(world) if forward => Worlds::TreeKD(World::from_entities(world.into_entities())),
            Worlds::TreeR(world) => Worlds::TreeBi(World::from_entities(world.into_entities())),
            Worlds::TreeKD(world) if forward => Worlds::Adaptive(World::from_entities(world.into_entities())),
            Worlds::TreeKD(world) => Worlds::TreeR(World::from_entities(world.into_entities())),
            Worlds::Adaptive(world) if forward => Worlds::Linear(World::from_entities(world.into_entities())),
            Worlds::Adaptive(world) => Worlds::TreeKD(World::from_entities(world.into_entities())),
        }
    }

    /// Draws the structure of the acceleration: filled `under` the entities, outlined over them.
    fn draw_structure(&self, camera: &Camera, under: bool) {
        match self {
            Worlds::Linear(_) => {}
            Worlds::HashGrid(world) => draw_cells(world.index(), camera, under),
            Worlds::HashGridAdaptive(world) => draw_cells(world.index(), camera, under),
            Worlds::TreeBi(world) => draw_tree_bi(world.index(), camera, under),
            Worlds::TreeR(world) => draw_tree_r(world.index(), camera, under),
            Worlds::TreeKD(world) => draw_tree_kd(world.index(), camera, under),
            Worlds::Adaptive(world) => match world.index().choice() {
                AdaptiveChoice::HashGrid(index) => draw_cells(index, camera, under),
                AdaptiveChoice::TreeBi(index) => draw_tree_bi(index, camera, under),
                AdaptiveChoice::TreeR(index) => draw_tree_r(index, camera, under),
            },
        }
    }

    /// The structure of the acceleration, for the title.
    fn structure_stats(&self) -> String {
        match self {
            Worlds::Linear(_) => "every entity checked by every query".to_owned(),
            Worlds::HashGrid(world) => cells_stats(world.index()),
            Worlds::HashGridAdaptive(world) => cells_stats(world.index()),
            Worlds::TreeBi(world) => tree_bi_stats(world.index()),
            Worlds::TreeR(world) => tree_r_stats(world.index()),
            Worlds::TreeKD(world) => tree_kd_stats(world.index()),
            Worlds::Adaptive(world) => match world.index().choice() {
                AdaptiveChoice::HashGrid(index) => format!("cells of {}, {}", index.cell_size(), cells_stats(index)),
                AdaptiveChoice::TreeBi(index) => tree_bi_stats(index),
                AdaptiveChoice::TreeR(index) => tree_r_stats(index),
            },
        }
    }
}

/// From blue (`0`) to red (`1`), `dim` darker.
fn heat(t: float, dim: float) -> Color {
    let t = t.clamp(0., 1.);
    Color::rgb((0.2 + 0.8 * t) * dim, (0.5 - 0.3 * t) * dim, (1. - 0.8 * t) * dim)
}

/// The used cells of a hash grid, colored by their number of entities.
fn draw_cells<Policy: SpatialHashGridPolicy>(index: &HashGridIndex<float, 2, Policy>, camera: &Camera, under: bool) {
    let visible = camera.visible();
    for (cell, count) in index.cells() {
        let rect = index.cell_rect(cell);
        if !visible.intersect(rect).is_some() {
            continue;
        }
        let t = count as float / 12.;
        if under {
            camera.fill(rect, heat(t, 0.3));
        } else {
            camera.outline(rect, heat(t, 1.));
        }
    }
}

fn cells_stats<Policy: SpatialHashGridPolicy>(index: &HashGridIndex<float, 2, Policy>) -> String {
    let (cells, fullest) = index.cells().fold((0, 0), |(cells, fullest), (_, count)| (cells + 1, Ord::max(fullest, count)));
    format!("{cells} cells used, up to {fullest} entities in a cell, {} checked by every query", index.big_len())
}

/// The boxes of a tree, given by `for_each_box`: filled by their number of entities (out of `full`), outlined by
/// their depth (out of `deepest`).
fn draw_boxes(for_each_box: impl FnOnce(&mut dyn FnMut(&Rect2, usize, usize)), full: usize, deepest: usize, camera: &Camera, under: bool) {
    let visible = camera.visible();
    for_each_box(&mut |rect, depth, count| {
        if visible.intersect(*rect).is_none() {
            return;
        }
        if under {
            if count > 0 {
                camera.fill(*rect, heat(count as float / Ord::max(full, 1) as float, 0.3));
            }
        } else {
            camera.outline(*rect, heat(depth as float / Ord::max(deepest, 1) as float, if count > 0 { 1. } else { 0.5 }));
        }
    });
}

/// The number of boxes, the depth of the deepest, and the most entities in a box.
fn boxes_stats(for_each_box: impl FnOnce(&mut dyn FnMut(&Rect2, usize, usize))) -> (usize, usize, usize) {
    let (mut boxes, mut depth, mut fullest) = (0, 0, 0);
    for_each_box(&mut |_, box_depth, count| {
        boxes += 1;
        depth = Ord::max(depth, box_depth);
        fullest = Ord::max(fullest, count);
    });
    (boxes, depth, fullest)
}

fn draw_tree_bi<Policy: SpatialTreeBiPolicy>(index: &TreeBiIndex<float, 2, Policy>, camera: &Camera, under: bool) {
    draw_boxes(|f| index.for_each_box(f), index.policy().max_entities(), 6, camera, under);
}

fn tree_bi_stats<Policy: SpatialTreeBiPolicy>(index: &TreeBiIndex<float, 2, Policy>) -> String {
    let (boxes, depth, fullest) = boxes_stats(|f| index.for_each_box(f));
    format!("{boxes} boxes, depth {depth}, up to {fullest} entities in a box, {} outside the root", index.outside_len())
}

/// The nodes of an R-tree: the leaves filled by their number of entities, every node outlined by its depth (the
/// root is the deepest, all the leaves at the same depth).
fn draw_tree_r<Policy: SpatialTreeRPolicy>(index: &TreeRIndex<float, 2, Policy>, camera: &Camera, under: bool) {
    let (_, deepest, _) = boxes_stats(|f| index.for_each_box(f));
    draw_boxes(|f| index.for_each_box(f), index.policy().max_children(), deepest, camera, under);
}

fn tree_r_stats<Policy: SpatialTreeRPolicy>(index: &TreeRIndex<float, 2, Policy>) -> String {
    let (nodes, depth, fullest) = boxes_stats(|f| index.for_each_box(f));
    format!("{nodes} nodes, depth {depth}, up to {fullest} entities in a leaf, {} checked by every query", index.outside_len())
}

/// The boxes of a k-d tree: the leaves filled by their number of entities, every box outlined by its depth.
fn draw_tree_kd<Policy: SpatialTreeKDPolicy>(index: &TreeKDIndex<float, 2, Policy>, camera: &Camera, under: bool) {
    let (_, deepest, _) = boxes_stats(|f| index.for_each_box(f));
    draw_boxes(|f| index.for_each_box(f), index.policy().max_entities(), deepest, camera, under);
}

fn tree_kd_stats<Policy: SpatialTreeKDPolicy>(index: &TreeKDIndex<float, 2, Policy>) -> String {
    let (boxes, depth, _) = boxes_stats(|f| index.for_each_box(f));
    format!("{boxes} boxes, depth {depth}, {} checked by every query", index.outside_len())
}

/// What happened during the updates since the last refresh of the title.
#[derive(Default)]
struct Stats {
    updates: u32,
    /// The time spent in [`update`].
    time: Time,
    /// The rectangles that changed.
    moved: usize,
    /// The rectangles that left their margin, so were moved in the index.
    reindexed: usize,
    collisions: usize,
    /// The rectangles waiting after a collision.
    paused: usize,
}

impl Stats {
    fn add(&mut self, other: Stats) {
        self.updates += other.updates;
        self.time += other.time;
        self.moved += other.moved;
        self.reindexed += other.reindexed;
        self.collisions += other.collisions;
        self.paused += other.paused;
    }

    fn title<A: SpatialAcceleration>(&self, name: &str, world: &World<A>) -> String {
        let movers = world.view().into_iter().filter(|entry| matches!(entry.value().kind, Kind::Mover { .. })).count();
        let updates = Ord::max(self.updates, 1) as f64;
        let per_update = |count: usize| count as f64 / updates;
        format!(
            "{name} | {} entities, {movers} moving | per frame: {:.0} moved, {:.1} moved in the index, {:.1} collisions, {:.0} paused | update {:.3} ms",
            world.len(),
            per_update(self.moved),
            per_update(self.reindexed),
            per_update(self.collisions),
            per_update(self.paused),
            self.time.millis() as f64 / updates,
        )
    }
}

struct Simulation<'a, A: SpatialAcceleration> {
    world: &'a mut World<A>,
    movers: usize,
}

impl<'a, A: SpatialAcceleration> Simulation<'a, A> {
    /// The rectangles overlap on this axis, by more than [`EPSILON`].
    fn overlaps_on(a: Rect2, b: Rect2, axis: usize) -> bool {
        a.pos[axis] < b.pos[axis] + b.size[axis] - EPSILON && b.pos[axis] < a.pos[axis] + a.size[axis] - EPSILON
    }

    /// The rectangles overlap, by more than [`EPSILON`] on each axis.
    fn overlaps(a: Rect2, b: Rect2) -> bool {
        (0..2).all(|axis| Self::overlaps_on(a, b, axis))
    }

    fn room_scale(movers: usize) -> float {
        (movers as float / DEFAULT_MOVERS as float).sqrt().max(0.5)
    }

    /// Accesses a world with the current room size.
    fn new(world: &'a mut World<A>, movers: usize) -> Self {
        Self { world, movers }
    }

    /// Repositions surviving movers in free slots as the room changes size.
    fn resize_room(&mut self, cursor: Option<Vec2>) {
        let movers = self.movers;
        let world = &mut *self.world;
        let scale = Self::room_scale(movers);
        let width = WIDTH * scale;
        let height = HEIGHT * scale;
        let mut walls = [
            rect2(0., 0., width, 1.),
            rect2(0., height - 1., width, 1.),
            rect2(0., 1., 1., height - 2.),
            rect2(width - 1., 1., 1., height - 2.),
            rect2(20., 12., 2., 14.),
            rect2(40., 30., 18., 2.),
            rect2(70., 8., 3., 20.),
            rect2(30., 42., 2., 8.),
            rect2(78., 38., 10., 3.),
        ];
        for wall in &mut walls[4..] {
            *wall = Rect2::new(wall.pos * scale, wall.size * scale);
        }

        let (wall_ids, mut mover_ids): (Vec<_>, Vec<_>) =
            world.ids().partition(|&id| matches!(world[id].kind, Kind::Wall));
        for (index, rect) in walls.into_iter().enumerate() {
            if let Some(&id) = wall_ids.get(index) {
                world.set_rect(id, rect);
            } else {
                world.insert(rect, Entity::new(Kind::Wall));
            }
        }
        if mover_ids.len() > movers {
            if let Some(cursor) = cursor {
                mover_ids.sort_by_cached_key(|&id| {
                    let rect = world.rect(id).unwrap();
                    let dx = (rect.pos.x - cursor.x).max(cursor.x - rect.pos.x - rect.size.x).max(0.);
                    let dy = (rect.pos.y - cursor.y).max(cursor.y - rect.pos.y - rect.size.y).max(0.);
                    std::cmp::Reverse((dx * dx + dy * dy).to_bits())
                });
            }
            for id in mover_ids.drain(movers..) {
                world.remove(id);
            }
        }

        // Two-unit slots fit every mover size. Exclude slots that intersect an interior wall.
        let columns = ((width - 2.) / 2.) as usize;
        let rows = ((height - 2.) / 2.) as usize;
        let mut slots: Vec<_> = (0..rows)
            .flat_map(|y| (0..columns).map(move |x| vec2(1. + 2. * x as float, 1. + 2. * y as float)))
            .filter(|&pos| {
                let slot = Rect2::new(pos, Vec2::splat(MAX_MOVER_SIZE));
                walls[4..].iter().all(|&wall| !Self::overlaps(slot, wall))
            })
            .collect();
        let added = movers - mover_ids.len();
        let half_slot = Vec2::splat(MAX_MOVER_SIZE / 2.);
        if let Some(cursor) = cursor.filter(|_| added > 0) {
            slots.sort_by(|&a, &b| {
                let a = a + half_slot - cursor;
                let b = b + half_slot - cursor;
                (a.x * a.x + a.y * a.y).total_cmp(&(b.x * b.x + b.y * b.y))
            });

            let centered = Rect2::new(cursor - half_slot, Vec2::splat(MAX_MOVER_SIZE));
            let interior = rect2(1., 1., width - 2., height - 2.);
            if interior.is_rect_inside(centered) && walls[4..].iter().all(|&wall| !Self::overlaps(centered, wall)) {
                let overlaps_centered = |pos| Self::overlaps(centered, Rect2::new(pos, centered.size));
                let blocked = slots.iter().filter(|&&pos| overlaps_centered(pos)).count();
                if slots.len() - blocked + 1 >= movers {
                    slots.retain(|&pos| !overlaps_centered(pos));
                    slots.insert(0, centered.pos);
                }
            }
            // Reserve the closest slots for new movers, after the slots assigned to survivors.
            slots.truncate(movers);
            slots.rotate_left(added);
        }
        let mut slots = slots.into_iter();
        let mut rng = RngDummy64::from_seed(movers as u64);
        for index in 0..movers {
            let pos = slots.next().expect("room dimensions provide a free slot for every mover");
            if let Some(&id) = mover_ids.get(index) {
                let rect = Rect2::new(pos, world.rect(id).unwrap().size);
                world.set_rect(id, rect);
                if let Kind::Mover { indexed: bounds, .. } = &mut world[id].kind {
                    *bounds = rect.expand(MOVER_SPEED);
                }
            } else {
                let size = vec2(rng.random_inside(&(0.6..MAX_MOVER_SIZE)), rng.random_inside(&(0.6..MAX_MOVER_SIZE)));
                let rect = Rect2::new(pos + half_slot - size / 2., size);
                let angle = rng.random_inside(&(0. ..std::f32::consts::TAU as float));
                let velocity = vec2(angle.cos(), angle.sin()) * rng.random_inside::<float, _>(&(2. ..6.));
                let mover = Kind::Mover { velocity, pause: 0., flash: 0., indexed: rect.expand(MOVER_SPEED) };
                world.insert(rect, Entity::new(mover));
            }
        }
    }

    /// How far `rect` can move along `axis`, up to `delta` (signed): until it touches another entity in the way.
    ///
    /// In the way: side by side on the other axis, and its center ahead. Two rectangles already overlapping can
    /// still separate.
    fn free_move(&self, id: EntityID, rect: Rect2, axis: usize, delta: float) -> float {
        // The rectangle swept by the move.
        let mut swept = rect;
        swept.size[axis] += delta.abs();
        if delta < 0. {
            swept.pos[axis] += delta;
        }
        // The view performs the side-overlap test. Keep its perpendicular interval inside the
        // mover by EPSILON, so a near touch on that axis does not count as a collision.
        let side_axis = 1 - axis;
        swept.pos[side_axis] += EPSILON;
        swept.size[side_axis] -= 2. * EPSILON;

        let mut view = self.world.view();
        view.crop(swept);
        let mut free = delta.abs();
        for other in view {
            let other_rect = other.bounding_box();
            let ahead = (other_rect.center()[axis] - rect.center()[axis]) * delta > 0.;
            if other.key() == id || !ahead {
                continue;
            }
            let gap = if delta > 0. {
                other_rect.pos[axis] - (rect.pos[axis] + rect.size[axis])
            } else {
                rect.pos[axis] - (other_rect.pos[axis] + other_rect.size[axis])
            };
            free = free.min(gap.max(0.));
        }
        free * delta.signum()
    }

    /// Moves every rectangle in turn, one axis at a time: a rectangle that can't move fully goes until it touches,
    /// bounces, and stays still for [`COLLISION_PAUSE`]. Each one moves against the new positions of the previous ones,
    /// so the rectangles never overlap.
    fn update(&mut self, dt: float) -> Stats {
        let start = Time::since_launch();
        let mut stats = Stats { updates: 1, ..Default::default() };

        let ids: Vec<EntityID> = self.world.ids().collect();
        for id in ids {
            let Kind::Mover { mut velocity, mut pause, mut flash, mut indexed } = self.world[id].kind else {
                continue;
            };
            flash = (flash - dt).max(0.);

            if pause > 0. {
                pause = (pause - dt).max(0.);
                stats.paused += 1;
            } else {
                let old = self.world.rect(id).unwrap();
                let mut rect = old;
                let mut collided = false;
                for axis in 0..2 {
                    let delta = velocity[axis] * dt;
                    if delta == 0. {
                        continue;
                    }
                    let free = self.free_move(id, rect, axis, delta);
                    rect.pos[axis] += free;
                    if free.abs() < delta.abs() {
                        velocity[axis] = -velocity[axis];
                        collided = true;
                    }
                }
                if collided {
                    pause = COLLISION_PAUSE;
                    flash = COLLISION_FLASH;
                    stats.collisions += 1;
                }
                if rect != old {
                    stats.moved += 1;
                    self.world.set_rect(id, rect);
                    // Like the spatial: moved in the index only when it leaves its margin.
                    if !indexed.is_rect_inside(rect) {
                        indexed = rect.expand(MOVER_SPEED);
                        stats.reindexed += 1;
                    }
                }
            }
            self.world[id].kind = Kind::Mover { velocity, pause, flash, indexed };
        }

        stats.time = start.elapsed_since_launch();
        stats
    }

    /// Shows / hides the bounding box of the entities under the world position.
    fn toggle_at(&mut self, pos: Vec2) {
        let ids: Vec<EntityID> = self.world.query_point(pos).map(|entry| entry.key()).collect();
        for id in ids {
            self.world[id].show_bounding_box ^= true;
        }
    }

}

fn draw_entities<A: SpatialAcceleration>(world: &World<A>, camera: &Camera) {
    let mut view = world.view();
    view.crop(camera.visible());
    for entry in view {
        let rect = entry.bounding_box();
        match entry.value().kind {
            Kind::Wall => camera.fill(rect, Color::rgb(0.45, 0.45, 0.5)),
            Kind::Mover { flash, .. } => {
                // Red after a collision, fading back to orange.
                let t = flash / COLLISION_FLASH;
                camera.fill(rect, Color::rgb(1., 0.55 * (1. - t), 0.1 * (1. - t)));
            }
        }
    }
}

fn draw_bounding_boxes<A: SpatialAcceleration>(world: &World<A>, camera: &Camera) {
    let mut view = world.view();
    view.crop(camera.visible());
    for entry in view {
        if entry.value().show_bounding_box {
            if let Kind::Mover { indexed, .. } = entry.value().kind {
                camera.outline(indexed, Color::CYAN);
            }
            camera.outline(entry.bounding_box(), Color::MAGENTA);
        }
    }
}

/// The closest point of the rectangle to `point` (`point` itself when inside).
fn closest_point(rect: Rect2, point: Vec2) -> Vec2 {
    point - rect.direction_to(&point)
}

/// The shortest segment from the hitbox `a` to the hitbox `b`: its two ends are the closest points of `a` and `b`
/// (the same point, inside both, when they overlap).
fn shortest_segment(a: Rect2, b: Rect2) -> (Vec2, Vec2) {
    // Separable on each axis: the side of `a` toward `b`, then the side of `b` toward it, then back to `a`.
    let to_b = closest_point(b, closest_point(a, b.pos + b.size / 2.));
    (closest_point(a, to_b), to_b)
}

/// A path through the nearest neighbors of the hitbox of `origin`, the nearest first: each step is the shortest
/// segment from a hitbox to the next one (not from center to center).
fn draw_nearest_path<A: SpatialAcceleration>(world: &World<A>, camera: &Camera, origin: EntityID) {
    let Some(origin_hitbox) = world.rect(origin) else {
        return;
    };

    let half = camera.half();
    let mut previous = origin_hitbox;
    for entry in world.iter_nearest(origin_hitbox).filter(|entry| entry.key() != origin).take(NEAREST_PATH_LEN) {
        let next = *entry.hitbox();
        let (from, to) = shortest_segment(previous, next);
        let (from, to) = ((from - camera.center) / half, (to - camera.center) / half);
        DrawLine::new(from, to).with_thickness(0.003).with(Color::rgb(0.5, 1., 0.3)).draw();
        previous = next;
    }
}

/// What part of the world is seen: drag with the left mouse button to move, scroll to zoom.
struct Camera {
    /// The world position at the center of the window.
    center: Vec2,
    /// The world height seen in the window.
    height: float,
    /// The window size, in pixels.
    window: Vec2,
}

impl Camera {
    fn fit_room(&mut self, movers: usize) {
        let size = vec2(WIDTH, HEIGHT) * Simulation::<SpatialTreeBi>::room_scale(movers);
        let aspect = self.window.x / self.window.y;
        self.center = size / 2.;
        self.height = (size.y + 2.).max((size.x + 2.) / aspect);
    }

    /// Half of the world size seen: the width follows the window, so the world is not stretched.
    fn half(&self) -> Vec2 {
        let aspect = self.window.x / self.window.y;
        vec2(self.height * aspect, self.height) / 2.
    }

    /// The world rectangle seen in the window.
    fn visible(&self) -> Rect2 {
        let half = self.half();
        Rect2::new(self.center - half, half * 2.)
    }

    /// The pixels per world unit.
    fn zoom(&self) -> float {
        self.window.y / self.height
    }

    /// From a pixel of the window (`(0, 0)` top left) to the world.
    fn to_world(&self, pixel: Vec2) -> Vec2 {
        let ndc = vec2(pixel.x / self.window.x * 2. - 1., 1. - pixel.y / self.window.y * 2.);
        self.center + ndc * self.half()
    }

    /// From the world to the normalized device coordinates: `(-1, -1)` bottom left, `(1, 1)` top right.
    fn to_ndc(&self, rect: Rect2) -> Rect2 {
        let half = self.half();
        Rect2::new((rect.pos - self.center) / half, rect.size / half)
    }

    fn update(&mut self) {
        let size = CurrentWindow.size();
        self.window = vec2((size.x as float).max(1.), (size.y as float).max(1.));

        // Drag: the world follows the cursor.
        if Input.is_down(MouseButton::Left) {
            let delta = Input.mouse_delta();
            let half = self.half();
            self.center -= vec2(delta.x / self.window.x * 2. * half.x, -delta.y / self.window.y * 2. * half.y);
        }

        // Scroll: zooms around the cursor, which stays above the same world position.
        let wheel = Input.mouse_wheel().y.clamp(-3., 3.);
        if wheel != 0. {
            let cursor = Input.mouse_pos();
            let before = self.to_world(cursor);
            self.height = (self.height * (0.9 as float).powf(wheel)).clamp(2., 1000.);
            self.center += before - self.to_world(cursor);
        }
    }

    fn fill(&self, rect: Rect2, color: Color) {
        self.to_ndc(rect).with(color).draw();
    }

    fn outline(&self, rect: Rect2, color: Color) {
        let rect = self.to_ndc(rect);
        let (min, max) = (rect.pos, rect.pos + rect.size);
        let corners = [min, vec2(max.x, min.y), max, vec2(min.x, max.y)];
        for i in 0..4 {
            DrawLine::new(corners[i], corners[(i + 1) % 4]).with_thickness(0.003).with(color).draw();
        }
    }

    /// A line every `step` world units on each axis, hidden when they would be too close.
    fn grid_lines(&self, step: float, color: Color) {
        if step * self.zoom() < 6. {
            return;
        }
        let visible = self.visible();
        let (min, max) = (visible.pos, visible.pos + visible.size);
        let thickness = 1. / self.zoom();
        let mut x = (min.x / step).floor() * step;
        while x <= max.x {
            self.fill(rect2(x - thickness / 2., min.y, thickness, max.y - min.y), color);
            x += step;
        }
        let mut y = (min.y / step).floor() * step;
        while y <= max.y {
            self.fill(rect2(min.x, y - thickness / 2., max.x - min.x, thickness), color);
            y += step;
        }
    }
}

#[hexga_engine::main]
async fn main() {
    // The acceleration used by default (`SpatialAccelerationDefault`) first: `SpatialLinear` is slow with this many
    // rectangles.
    let mut movers = DEFAULT_MOVERS;
    let mut worlds = {
        let mut world = World::<SpatialTreeBi>::new();
        Simulation::new(&mut world, movers).resize_room(None);
        Worlds::TreeBi(world)
    };
    let mut camera = Camera { center: Vec2::ZERO, height: HEIGHT + 2., window: vec2(1., 1.) };

    let mut stats = Stats::default();
    // `None`: the title is refreshed at the next frame.
    let mut last_title: Option<Time> = None;
    // The distance the cursor moved since the left button was pressed: a click when small.
    let mut dragged: float = 0.;
    // Toggled by a right click.
    let mut show_structure = true;
    let mut nearest_origin = None;
    // Toggled by P or Enter.
    let mut paused = false;

    let mut fit_room = true;
    loop {
        let frame = AppLoop.next_frame().await;
        let dt = frame.dt.secs().min(0.1);
        camera.update();

        let previous = Input.is_pressed(KeyCode::Left);
        let next = Input.is_pressed(KeyCode::Right);
        if previous != next {
            worlds = worlds.cycle(next);
            stats = Stats::default();
            last_title = None;
        }

        let mover_step = Ord::max(MIN_MOVER_STEP, movers / 20);
        let mut next_movers = movers;
        if Input.is_pressed(KeyCode::Up) {
            next_movers = next_movers.saturating_add(mover_step);
        }
        if Input.is_pressed(KeyCode::Down) {
            next_movers = next_movers.saturating_sub(mover_step);
        }
        if next_movers != movers {
            let mouse = Input.mouse_pos();
            let mut cursor = camera.to_world(mouse);
            camera.fit_room(next_movers);
            if next_movers > movers {
                cursor = camera.to_world(mouse);
            }
            movers = next_movers;
            with_world!(&mut worlds, world => Simulation::new(world, movers).resize_room(Some(cursor)));
            fit_room = false;
            stats = Stats::default();
            last_title = None;
        }
        if fit_room {
            camera.fit_room(movers);
            fit_room = false;
        }

        if Input.is_pressed(KeyCode::P) || Input.is_pressed(KeyCode::Enter) {
            paused.toggle();
        }

        if Input.is_pressed(MouseButton::Left) {
            dragged = 0.;
        }
        if Input.is_down(MouseButton::Left) {
            dragged += Input.mouse_delta().length();
        }
        if Input.is_released(MouseButton::Left) && dragged < CLICK_DISTANCE {
            let pos = camera.to_world(Input.mouse_pos());
            with_world!(&mut worlds, world => Simulation::new(world, movers).toggle_at(pos));
        }
        if Input.is_pressed(MouseButton::Middle) {
            let pos = camera.to_world(Input.mouse_pos());
            let clicked = with_world!(&worlds, world => world.query_point(pos).next().map(|entry| entry.key()));
            nearest_origin = clicked.filter(|&id| Some(id) != nearest_origin);
        }
        if Input.is_pressed(MouseButton::Right) {
            show_structure ^= true;
        }

        if !paused
        {
            stats.add(with_world!(&mut worlds, world => Simulation::new(world, movers).update(dt)));
        }

        if last_title.is_none_or(|time| time.elapsed_since_launch() >= STATS_PERIOD) {
            let title = with_world!(&worlds, world => stats.title(&worlds.name(), world));
            let title = format!("{title} | {}", worlds.structure_stats());
            CurrentWindow.set_title(title);
            stats = Stats::default();
            last_title = Some(Time::since_launch());
        }

        camera.grid_lines(1., Color::rgb(0.13, 0.13, 0.15));
        camera.grid_lines(10., Color::rgb(0.25, 0.25, 0.3));
        if show_structure {
            worlds.draw_structure(&camera, true);
        }
        with_world!(&worlds, world => draw_entities(world, &camera));
        if show_structure {
            worlds.draw_structure(&camera, false);
        }
        if let Some(origin) = nearest_origin {
            with_world!(&worlds, world => draw_nearest_path(world, &camera, origin));
        }
        with_world!(&worlds, world => draw_bounding_boxes(world, &camera));
    }
}

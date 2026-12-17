//! Integer tiles and float entities, each one with its own acceleration, seen as one spatial: [`SpatialIntFloatWorld`].
//!
//! - WASD: moves the yellow entity. The policy refuses the overlaps, with the tiles and with the other entities.
//! - Arrow keys: move the whole world by one cell. Nothing moves in the spatial: only its matrix changes.
//!
//! What touches the area around the yellow entity is outlined: one query gives the tiles and the entities.
//!
//! `cargo run -p hexga_spatial --example visual_int_float`
use hexga_engine::prelude::*;
use hexga_spatial::{SpatialHashGrid, SpatialIntFloatHitbox, SpatialIntFloatKey, SpatialIntFloatWorld, SpatialPolicyNoOverlap, SpatialTreeBi};

const LEVEL: [&str; 9] = [
    "################",
    "#..............#",
    "#..##......##..#",
    "#..#....o...#..#",
    "#.......#......#",
    "#..#..o.....#..#",
    "#..##......##..#",
    "#......o.......#",
    "################",
];
const SPEED: float = 5.;

/// Both spatials have the same type of value, so they can be seen as one.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Item {
    Wall,
    Crate,
    Player,
}

type World = SpatialIntFloatWorld<Item, Item, 2, SpatialPolicyNoOverlap, int, float, SpatialHashGrid<4>, SpatialTreeBi>;

fn load() -> World {
    let mut world = World::default();
    for (line, cells) in LEVEL.iter().rev().enumerate() {
        for (column, cell) in cells.chars().enumerate() {
            let pos = vec2i(column as int, line as int);
            match cell {
                '#' => world.insert(SpatialIntFloatHitbox::Int(Rect2i::new(pos, Vec2i::ONE)), Item::Wall).unwrap(),
                'o' => world.insert(SpatialIntFloatHitbox::Float(Rect2::new(pos.to_float() + vec2(0.15, 0.3), vec2(0.7, 0.7))), Item::Crate).unwrap(),
                _ => continue,
            };
        }
    }
    world
}

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("SpatialIntFloat | WASD: move the entity | arrows: move the world".to_string());
    let mut world = load();
    let size = vec2(LEVEL[0].len() as float, LEVEL.len() as float);
    let player = world.insert(SpatialIntFloatHitbox::Float(rect2(1.5, 1.5, 0.8, 0.8)), Item::Player).unwrap();

    // Where the world is. One cell for each press, not for each frame.
    let mut origin = Vec2i::ZERO;
    let mut world_keys = DpadAction::arrows();
    for key in [&mut world_keys.up, &mut world_keys.down, &mut world_keys.left, &mut world_keys.right] {
        key.toggle = ButtonToggle::Toggle;
    }
    let player_keys = DpadAction::wasd();

    loop {
        let frame = AppLoop.next_frame().await;
        origin += Input.direction_int(world_keys);

        // One axis at a time, to slide along the walls.
        let delta = Input.direction_float(player_keys) * SPEED * frame.dt.secs().min(0.05);
        for delta in [vec2(delta.x, 0.), vec2(0., delta.y)] {
            let rect = world.view().get_hitbox(player).unwrap().moved_by(delta);
            let _ = world.move_to(player, SpatialIntFloatHitbox::Float(rect));
        }

        let focused = Draw.focus(Rect2::new(-Vec2::ONE, size + Vec2::splat(2.)));
        (Color::rgb(0.005, 0.006, 0.012), focused.got).draw();
        Draw.push_matrix(Draw.matrix() * Mat4::from_translation(vec4(origin.x as float, origin.y as float, 0., 0.)));
        (Color::rgb(0.012, 0.014, 0.025), Rect2::new(Vec2::ZERO, size)).draw();

        // The entries of both spatials, with the key of the spatial they are in.
        for entry in &world.view() {
            let color = match (entry.key(), entry.value()) {
                (SpatialIntFloatKey::Int(_), _) => Color::rgb(0.04, 0.11, 0.19),
                (_, Item::Player) => Color::YELLOW,
                _ => Color::rgb(0.5, 0.2, 0.07),
            };
            (color, entry.bounding_box().expand(-0.02)).draw();
        }

        let around = world.view().get_hitbox(player).unwrap().expand(1.);
        Draw.set_thickness(UiNumber::pixel(2.).to_world());
        DrawOutline::new(around).with_color(Color::rgb(0.2, 0.2, 0.25)).draw();
        let mut near = world.view();
        near.crop(around);
        for entry in near.iter().filter(|entry| entry.key() != player) {
            DrawOutline::new(entry.bounding_box()).with_color(Color::GREEN).draw();
        }
        Draw.pop_matrix();
    }
}

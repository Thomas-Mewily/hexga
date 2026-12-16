//! Integer tiles and floating entities in a movable composite world.
//! Arrow keys move the whole world. WASD moves the yellow entity inside it.
//! `cargo run -p hexga_spatial --example visual_layers`
use hexga_engine::prelude::*;
use hexga_spatial::{SpatialHashGrid, SpatialIntFloatWorld, SpatialLayer, SpatialPolicyDefault, SpatialTreeBi, SpatialWorld};

const WIDTH: float = 20.;
const HEIGHT: float = 14.;

#[derive(Clone, Copy, Debug)]
struct Actor;

type Tiles = SpatialOf<u8, int, 2, SpatialHashGrid<4>>;
type Actors = SpatialOf<Actor, float, 2, SpatialTreeBi>;
type World = SpatialIntFloatWorld<u8, Actor, 2, int, float, SpatialHashGrid<4>, SpatialTreeBi>;

fn ndc(rect: Rect2) -> Rect2 {
    let scale = vec2(2. / WIDTH, 2. / HEIGHT);
    Rect2::new((rect.pos - vec2(WIDTH, HEIGHT) / 2.) * scale, rect.size * scale)
}

fn draw(rect: Rect2, color: Color) {
    DrawQuad::new(ndc(rect), color).draw();
}

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("Spatial layers | arrows: move world | WASD: move entity".to_string());
    let mut world = World::new(
        SpatialLayer::new(SpatialWorld::new(Tiles::new(), SpatialPolicyDefault)),
        SpatialLayer::new(SpatialWorld::new(Actors::new(), SpatialPolicyDefault)),
    );

    for y in 0..7 {
        for x in 0..11 {
            let tile = if (x + y) % 2 == 0 { 0 } else { 1 };
            world.integer_mut().insert(rect2i(x, y, 1, 1), tile).unwrap();
        }
    }
    let actor = world.float_mut().insert(rect2(4.1, 3.1, 0.8, 0.8), Actor).unwrap();
    world.translate(vec2i(4, 3), vec2(4., 3.));

    loop {
        let frame = AppLoop.next_frame().await;
        let mut shift = vec2i(0, 0);
        if Input.is_pressed(KeyCode::Left) {
            shift.x -= 1;
        }
        if Input.is_pressed(KeyCode::Right) {
            shift.x += 1;
        }
        if Input.is_pressed(KeyCode::Down) {
            shift.y -= 1;
        }
        if Input.is_pressed(KeyCode::Up) {
            shift.y += 1;
        }
        world.translate_integer(shift);

        let mut velocity = vec2(0., 0.);
        if Input.is_down(KeyCode::A) {
            velocity.x -= 1.;
        }
        if Input.is_down(KeyCode::D) {
            velocity.x += 1.;
        }
        if Input.is_down(KeyCode::S) {
            velocity.y -= 1.;
        }
        if Input.is_down(KeyCode::W) {
            velocity.y += 1.;
        }
        let rect = world.float().rect(actor).unwrap();
        let next = Rect2::new(rect.pos + velocity * frame.dt.secs().min(0.1) * 4., rect.size);
        world.float_mut().move_to(actor, next).unwrap();

        DrawQuad::new(Rect2::NDC, Color::rgb(0.08, 0.09, 0.13)).draw();
        for tile in world.integer().world().view() {
            let local = tile.bounding_box();
            let world_rect = world.integer().to_world(local);
            let color = if *tile.value() == 0 {
                Color::rgb(0.18, 0.3, 0.4)
            } else {
                Color::rgb(0.21, 0.35, 0.46)
            };
            draw(Rect2::new(world_rect.pos.to_float(), world_rect.size.to_float()), color);
        }
        for entity in world.float().world().view() {
            draw(world.float().to_world(entity.bounding_box()), Color::YELLOW);
        }
    }
}

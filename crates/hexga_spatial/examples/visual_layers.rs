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

    // One cell per press, not per frame.
    let mut world_keys = DpadAction::arrows();
    for key in [&mut world_keys.up, &mut world_keys.down, &mut world_keys.left, &mut world_keys.right] {
        key.toggle = ButtonToggle::Toggle;
    }
    let actor_keys = DpadAction::wasd();

    loop {
        let frame = AppLoop.next_frame().await;
        world.translate_integer(Input.direction_int(world_keys));

        let velocity = Input.direction_float(actor_keys) * 4.;
        let rect = world.float().rect(actor).unwrap();
        let next = Rect2::new(rect.pos + velocity * frame.dt.secs().min(0.1), rect.size);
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

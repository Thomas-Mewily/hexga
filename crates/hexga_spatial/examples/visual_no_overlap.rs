//! Squares that can't overlap: a [`SpatialWorld`] whose policy refuses every move onto another square
//! ([`SpatialPolicyNoOverlap`]), and counts the moves itself.
//!
//! - The squares move on their own: a refused move bounces the square (red flash).
//! - Left click on a square: drags it with the cursor. It follows only where it fits: outlined red while blocked.
//! - Up / Down: adds / removes squares. P / Enter: pauses or resumes.
//!
//! The window title shows the squares and the moves refused per frame (counted by the policy).
//!
//! `cargo run -p hexga_spatial --example visual_no_overlap --release`
use hexga_engine::{prelude::*, random::RngDummy64};
use hexga_spatial::{SpatialPolicy, SpatialPolicyNoOverlap, SpatialPolicyNoOverlapError, SpatialWorld};

const WIDTH: float = 64.;
const HEIGHT: float = 36.;
const SQUARE: float = 1.;
const DEFAULT_SQUARES: usize = 300;
const SQUARE_STEP: usize = 50;
/// The seconds a square stays red after a refused move.
const FLASH: float = 0.5;

/// A moving square.
#[derive(Clone, Copy, Debug)]
struct Square {
    velocity: Vec2,
    /// The seconds left of the red flash.
    flash: float,
}

type Squares = Spatial<Square, 2>;
type SquareID = SpatialID<Square, float, 2>;

/// [`SpatialPolicyNoOverlap`], also refusing to leave the room, and counting the moves: the policy keeps its own data.
#[derive(Default)]
struct RoomPolicy {
    refused: usize,
    accepted: usize,
}

/// The room: a move must stay inside it.
fn room() -> Rect2 {
    rect2(0., 0., WIDTH, HEIGHT)
}

impl SpatialPolicy<Squares> for RoomPolicy {
    type Key = SquareID;
    type Value = Square;
    type Hitbox = Rect2;
    type Error = Refused;

    fn insert(&mut self, spatial: &mut Squares, hitbox: Rect2, value: Square) -> Result<SquareID, (Self::Error, Square)> {
        SpatialPolicyNoOverlap.insert(spatial, hitbox, value).map_err(|(error, value)| (Refused::Other(error), value))
    }
    fn move_to(&mut self, spatial: &mut Squares, key: SquareID, hitbox: Rect2) -> Result<(), Self::Error> {
        let inside = (0..2).all(|axis| room().pos[axis] <= hitbox.pos[axis] && hitbox.pos[axis] + hitbox.size[axis] <= room().pos[axis] + room().size[axis]);
        let result = if inside {
            SpatialPolicyNoOverlap.move_to(spatial, key, hitbox).map_err(Refused::Other)
        } else {
            Err(Refused::OutsideRoom)
        };
        match result {
            Ok(()) => self.accepted += 1,
            Err(_) => self.refused += 1,
        }
        result
    }
    fn remove(&mut self, spatial: &mut Squares, key: SquareID) -> Result<Square, Self::Error> {
        SpatialPolicyNoOverlap.remove(spatial, key).map_err(Refused::Other)
    }
}

/// Why [`RoomPolicy`] refused a change.
#[allow(dead_code)] // Only read by `Debug`.
#[derive(Clone, Copy, Debug)]
enum Refused {
    OutsideRoom,
    /// An overlap with another square, or a missing square.
    Other(SpatialPolicyNoOverlapError<SquareID>),
}

/// Drags the square toward `target` in small steps, each one checked by the policy: it can't jump over another
/// square. Returns `true` when it was blocked before reaching `target`.
fn drag_to(world: &mut World, id: SquareID, target: Vec2) -> bool {
    const STEP: float = SQUARE / 4.;
    let Some(rect) = world.rect(id) else { return false };
    let delta = target - rect.pos;
    let steps = (delta.x.abs().max(delta.y.abs()) / STEP).ceil().max(1.) as usize;
    let mut pos = rect.pos;
    for _ in 0..steps {
        let next = pos + delta / steps as float;
        if world.move_to(id, Rect2::new(next, rect.size)).is_err() {
            return true;
        }
        pos = next;
    }
    false
}

type World = SpatialWorld<Squares, RoomPolicy>;

/// Adds a square at a free random place (refused by the policy where it would overlap: tried again).
fn add_square(world: &mut World, rng: &mut RngDummy64) {
    for _ in 0..100 {
        let pos = vec2(rng.random_inside(&(0. ..WIDTH - SQUARE)), rng.random_inside(&(0. ..HEIGHT - SQUARE)));
        let angle = rng.random_inside(&(0. ..std::f32::consts::TAU as float));
        let square = Square { velocity: vec2(angle.cos(), angle.sin()) * rng.random_inside::<float, _>(&(2. ..8.)), flash: 0. };
        if world.insert(Rect2::new(pos, Vec2::splat(SQUARE)), square).is_ok() {
            return;
        }
    }
}

/// Moves every square: a refused move reverses its velocity on the axis that failed.
fn update(world: &mut World, dt: float) {
    
    let ids: Vec<SquareID> = world.ids().collect();
    for id in ids {
        let rect = world.rect(id).unwrap();
        let mut square = world[id];
        square.flash = (square.flash - dt).max(0.);
        let mut pos = rect.pos;
        // One axis at a time: slides along a blocked axis.
        for axis in 0..2 {
            let mut moved = pos;
            moved[axis] += square.velocity[axis] * dt;
            if world.move_to(id, Rect2::new(moved, rect.size)).is_ok() {
                pos = moved;
            } else {
                square.velocity[axis] = -square.velocity[axis];
                square.flash = FLASH;
            }
        }
        // Changing the value can't move the square: no policy needed.
        world[id] = square;
    }
}

/// From the world to the window, keeping the room visible and not stretched.
struct View {
    window: Vec2,
}
impl View {
    fn half(&self) -> Vec2 {
        let aspect = self.window.x / self.window.y;
        let height = (HEIGHT + 2.).max((WIDTH + 2.) / aspect);
        vec2(height * aspect, height) / 2.
    }
    fn center(&self) -> Vec2 {
        vec2(WIDTH, HEIGHT) / 2.
    }
    fn to_ndc(&self, rect: Rect2) -> Rect2 {
        let half = self.half();
        Rect2::new((rect.pos - self.center()) / half, rect.size / half)
    }
    /// From a pixel of the window (`(0, 0)` top left) to the world.
    fn to_world(&self, pixel: Vec2) -> Vec2 {
        let ndc = vec2(pixel.x / self.window.x * 2. - 1., 1. - pixel.y / self.window.y * 2.);
        self.center() + ndc * self.half()
    }
    fn fill(&self, rect: Rect2, color: Color) {
        DrawQuad::new(self.to_ndc(rect), color).draw();
    }
    fn outline(&self, rect: Rect2, color: Color) {
        let rect = self.to_ndc(rect);
        let (min, max) = (rect.pos, rect.pos + rect.size);
        let corners = [min, vec2(max.x, min.y), max, vec2(min.x, max.y)];
        for i in 0..4 {
            DrawLine::new(corners[i], corners[(i + 1) % 4], color).with_thickness(0.003).draw();
        }
    }
}

#[hexga_engine::main]
async fn main() {
    let mut world = World::new(Squares::new(), RoomPolicy::default());
    let mut rng = RngDummy64::from_seed(0);
    for _ in 0..DEFAULT_SQUARES {
        add_square(&mut world, &mut rng);
    }
    let mut view = View { window: vec2(1., 1.) };
    let mut paused = false;
    // The dragged square, and where the cursor holds it.
    let mut dragged: Option<(SquareID, Vec2)> = None;
    let mut blocked = false;
    let mut frames = 0;

    loop {
        let frame = AppLoop.next_frame().await;
        let dt = frame.dt.secs().min(0.1);
        let size = CurrentWindow.size();
        view.window = vec2((size.x as float).max(1.), (size.y as float).max(1.));
        let cursor = view.to_world(Input.mouse_pos());

        if Input.is_pressed(KeyCode::P) || Input.is_pressed(KeyCode::Enter) {
            paused.toggle();
        }
        if Input.is_pressed(KeyCode::Up) {
            for _ in 0..SQUARE_STEP {
                add_square(&mut world, &mut rng);
            }
        }
        if Input.is_pressed(KeyCode::Down) {
            let removed: Vec<SquareID> = world.ids().take(SQUARE_STEP).collect();
            for id in removed {
                let _ = world.remove(id);
            }
        }

        if Input.is_pressed(MouseButton::Left) {
            dragged = world.query_point(cursor).next().map(|entry| (entry.key(), cursor - entry.bounding_box().pos));
        }
        if Input.is_released(MouseButton::Left) {
            dragged = None;
            blocked = false;
        }
        if !paused {
            update(&mut world, dt);
        }
        if let Some((id, offset)) = dragged {
            blocked = drag_to(&mut world, id, cursor - offset);
        }

        frames += 1;
        if frames % 30 == 0 {
            let counters = std::mem::take(world.policy_mut());
            let title = format!(
                "No overlap | {} squares | per frame: {:.0} moves accepted, {:.0} refused by the policy",
                world.len(),
                counters.accepted as f64 / 30.,
                counters.refused as f64 / 30.,
            );
            CurrentWindow.set_title(title);
        }

        view.fill(room(), Color::rgb(0.1, 0.1, 0.12));
        for entry in world.view() {
            let t = entry.value().flash / FLASH;
            view.fill(entry.bounding_box(), Color::rgb(0.3 + 0.7 * t, 0.7 * (1. - t), 1. - 0.8 * t));
        }
        if let Some((id, _)) = dragged {
            if let Some(rect) = world.rect(id) {
                view.outline(rect, if blocked { Color::RED } else { Color::WHITE });
            }
        }
    }
}

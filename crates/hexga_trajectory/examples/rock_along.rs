//! A texture bent along a trajectory ([`DrawAlong`]): a long rock, following the mouse like a snake.
//!
//! - The trail of the mouse is a Catmull-Rom curve through its last positions. The rock is bent along its end: each part of
//!   its length is on the curve, its height along the normal there.
//! - Below, on hills: bent (its cuts chosen from its size on the screen, [`SegmentPrecision::AUTO`]), half bent (`bend = 0.5`), not
//!   bent (`bend = 0`: its sides stay upright), and one deformed quad (`Count(0)`: its 4 corners on the hill).
//! - When the mouse doesn't move, it follows a figure eight.
//!
//! Run with `cargo run -p hexga_trajectory --example rock_along`
use hexga_engine::prelude::*;

/// What is shown: from -1 to 1 on `y`, as wide as a 16:9 window on `x`.
const WORLD: Rect2 = rect2(-16. / 9., -1., 32. / 9., 2.);
/// How many positions the trail keeps.
const TRAIL: usize = 24;
/// How far the mouse moves before the trail gets a new position.
const STEP: float = 0.05;
/// The length and the height of the rock.
const ROCK: Vec2 = vec2(0.9, 0.18);
const HILL_NAMES: [&str; 4] = ["bent (auto cuts)", "half bent", "not bent", "one deformed quad"];

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("../../experimental/hexga_engine/asset", "experimental/hexga_engine/asset");
    let rock = Texture::load("experimental/hexga_engine/asset/rock").expect("failed to read the rock");
    let mut trail: Trajectory = Trajectory::new().with_interpolation(TrajectoryInterpolation::CatmullRom);
    trail.points_mut().reserve(TRAIL + 1);
    let hills: [Trajectory; 4] = std::array::from_fn(|i| {
        let x = WORLD.pos.x + 0.2 + i as float * 0.85;
        Trajectory::from_points([vec2(x, -0.85), vec2(x + 0.35, -0.62), vec2(x + 0.7, -0.85)]).with_interpolation(TrajectoryInterpolation::CatmullRom)
    });
    let mut time: float = 0.;
    // When the mouse moved last.
    let mut mouse_time: float = -10.;

    loop {
        let frame = AppLoop.next_frame().await;
        time += frame.dt.secs();
        Draw.clear_target(Color::rgb(0.06, 0.07, 0.1));
        let _focus = Draw.focus(WORLD);

        if Input.mouse_delta() != Vec2::ZERO {
            mouse_time = time;
        }
        let target = if time - mouse_time < 2. {
            Input.mouse_pos_world()
        } else {
            let t = time * 0.8;
            vec2(t.sin() * 1.2, (t * 2.).sin() * 0.35 + 0.2)
        };
        let moved = trail.points().last().is_none_or(|last| (last.pos - target).length() >= STEP);
        if moved {
            let points = trail.points_mut();
            if points.len() > TRAIL {
                points.remove(0);
            }
            points.push(TrajectoryPoint::new(target));
        }

        DrawOutline::new(Curve::new(&trail)).with_thickness(0.006).with_color(Color::rgb(0.3, 0.4, 0.6)).draw();
        let length = trail.lap_length();
        if length > 0. {
            // Its end on the end of the trail.
            let distance = float::max(length - ROCK.x / 2., ROCK.x / 2.);
            DrawAlong::new(&trail, distance, ROCK).with_texture(&rock).draw();
        }

        // On hills, to compare the bend and the cuts. Going right, the normal is up: `align = 1` is on the hill.
        for (i, (hill, name)) in hills.iter().zip(HILL_NAMES).enumerate() {
            let (bend, splits) = [(1., SegmentPrecision::AUTO), (0.5, SegmentPrecision::AUTO), (0., SegmentPrecision::AUTO), (1., SegmentPrecision::exactly(0))][i];
            DrawOutline::new(Curve::new(hill)).with_thickness(0.004).with_color(Color::rgb(0.3, 0.4, 0.6)).draw();
            let middle = hill.lap_length() / 2.;
            DrawAlong::new(hill, middle, vec2(0.6, 0.12)).with_bend(bend).with_splits(splits).with_align(1.).with_texture(&rock).draw();
            DrawText::new(name, hill.points()[0].pos + vec2(0.05, -0.1), 0.04).with_color(Color::GRAY).draw();
        }
    }
}

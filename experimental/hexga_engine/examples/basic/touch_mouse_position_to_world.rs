//! The mouse and the touchs in the world: `Input.mouse_pos_world()`, `touch.pos_world()`.
//!
//! - Top left: the original position of the mouse, in pixels from the top left of the window, and its position in each world.
//! - The grid is a world that moves, turns and zooms. The cells under the mouse and the touchs are yellow, and the mouse draws a
//!   trail in it.
//! - The blue square is another world inside the grid, with its own matrix: its center is `(0, 0)`, its corners are at `0.5`.
//! - Each touch is a circle (green for a finger, orange for the mouse, which is a touch while its left button is down), linked to where it went down (`origin`), with the same positions next to it.
//!
//! Left button or a finger: drag the blue square. Right button: clear the trail.
//!
//! Run with `cargo run -p hexga_engine --example touch_mouse_position_to_world`
use hexga_engine::prelude::*;

fn push_transform(pos: Vec2, angle: Angle, scale: float) {
    let local = Mat4::from_translation(vec4(pos.x, pos.y, 0., 0.)) * Mat4::from_rotation_z(angle) * Mat4::from_scale(vec4(scale, scale, 1., 1.));
    Draw.push_mul(local);
}

#[hexga_engine::main]
async fn main() {
    const HALF_GRID: i32 = 4;
    let mut time: float = 0.;
    let mut square = vec2(1.5, 1.);
    // The mouse or a finger.
    let mut dragged_by: Option<TouchID> = None;
    // In the grid: it moves with it.
    let mut trail: Vec<Vec2> = Vec::new();

    loop {
        let frame = AppLoop.next_frame().await;
        time += frame.dt.secs();
        Draw.clear_target(Color::rgb(0.01, 0.01, 0.02));

        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let screen_pos = Input.mouse_pos_world();
        let touchs: Vec<(TouchID, Touch)> = Input.touchs().down().collect();
        // Like for the mouse: in each world, the same touch has another position.
        let touchs_screen: Vec<Vec2> = touchs.iter().map(|(_, touch)| touch.pos_world()).collect();

        // The grid: the same mouse has another position as soon as the matrix changes.
        push_transform(vec2(8., 3.8) + vec2((time * 0.3).sin(), 0.), ((time * 0.2).sin() * 0.06).turn(), 0.9 + 0.1 * (time * 0.5).sin());
        let grid_pos = Input.mouse_pos_world();
        let touchs_grid: Vec<Vec2> = touchs.iter().map(|(_, touch)| touch.pos_world()).collect();
        for y in -HALF_GRID..HALF_GRID {
            for x in -HALF_GRID..HALF_GRID {
                let cell = rect2(x as float, y as float, 1., 1.);
                let touched = cell.is_inside(grid_pos) || touchs_grid.iter().any(|pos| cell.is_inside(*pos));
                let color = match (touched, (x + y) % 2 == 0) {
                    (true, _) => Color::YELLOW,
                    (false, true) => Color::rgb(0.05, 0.06, 0.1),
                    (false, false) => Color::rgb(0.08, 0.1, 0.16),
                };
                cell.with_color(color).draw();
            }
        }

        if Input.is_pressed(MouseButton::Right) {
            trail.clear();
        }
        if Input.is_mouse_inside() && trail.last().is_none_or(|last| (grid_pos - *last).length() > 0.05) {
            trail.push(grid_pos);
        }
        for points in trail.windows(2) {
            DrawLine::new(points[0], points[1]).with_thickness(0.05).with_color(Color::ORANGE).draw();
        }

        // The square, a world inside the grid.
        let (square_pos, touchs_square) = {
            push_transform(square, (time * 0.1).turn(), 1.5);
            let pos = Input.mouse_pos_world();
            let touchs_square: Vec<Vec2> = touchs.iter().map(|(_, touch)| touch.pos_world()).collect();
            let rect = rect2(-0.5, -0.5, 1., 1.);
            if let Some((id, _)) = touchs.iter().find(|(_, touch)| touch.is_pressed() && rect.is_inside(touch.pos_world())) {
                dragged_by = Some(*id);
            }
            let touched = rect.is_inside(pos) || touchs_square.iter().any(|pos| rect.is_inside(*pos));
            rect.with_color(if touched { Color::AZURE } else { Color::BLUE }).draw();
            Draw.pop_matrix();
            (pos, touchs_square)
        };
        // How much it moved in the grid, where the square is. `None`: not dragged anymore.
        match dragged_by.and_then(|id| Input.touchs().get(id).map(|touch| touch.delta_world())) {
            Some(delta) => square += delta,
            None => dragged_by = None,
        }

        for (_, touch) in &touchs {
            let color = match touch.touch_origin {
                TouchOrigin::Mouse => Color::ORANGE,
                TouchOrigin::Finger => Color::GREEN,
            };
            DrawLine::new(touch.origin_world(), touch.pos_world()).with_thickness(0.05).with_color(color).draw();
            DrawCircle::new(touch.pos_world(), 0.4).with_color(color).draw();
        }
        Draw.pop_matrix();

        // Under the cursor.
        DrawCircle::new(screen_pos, 0.12).with_color(Color::RED).draw();

        let pixel = Input.mouse_pos();
        for (i, (name, pos, color)) in [
            ("mouse_pos, in pixels", pixel, Color::WHITE),
            ("mouse_pos_world, 16x9", screen_pos, Color::RED),
            ("mouse_pos_world, grid", grid_pos, Color::YELLOW),
            ("mouse_pos_world, square", square_pos, Color::AZURE),
        ]
        .into_iter()
        .enumerate()
        {
            DrawText::new(format!("{name}: ({:.2}, {:.2})", pos.x, pos.y), vec2(0.2, 8.5 - 0.9 * i as float), 0.8).with_color(color).draw();
        }

        for (i, (_, touch)) in touchs.iter().enumerate() {
            for (line, (name, pos, color)) in [
                ("pos, in pixels", touch.pos, Color::WHITE),
                ("origin, in pixels", touch.origin, Color::GRAY),
                ("pos_world, 16x9", touchs_screen[i], Color::GREEN),
                ("pos_world, grid", touchs_grid[i], Color::YELLOW),
                ("pos_world, square", touchs_square[i], Color::AZURE),
            ]
            .into_iter()
            .enumerate()
            {
                let text_pos = touchs_screen[i] + vec2(0.6, 0.6 - 0.35 * line as float);
                DrawText::new(format!("{name}: ({:.2}, {:.2})", pos.x, pos.y), text_pos, 0.3).with_color(color).draw();
            }
        }
    }
}

//! The gestures of a touch screen, to move a camera: scroll, zoom and rotate, with `Input.gestures()`.
//!
//! - One finger moves the map.
//! - Two fingers move, zoom and rotate it: what is under them stays under them.
//! - Without a touch screen: the left button of the mouse moves the map, the wheel zooms, and the right button rotates.
//! - `R` or a double tap goes back to the start.
//!
//! An app that handles its events receives the gestures one by one: `AppEventAction::Gesture`.
//!
//! Run with `cargo run -p hexga_engine --example gestures`
use hexga_engine::prelude::*;

/// Where the map is looked at.
struct MapCamera {
    pos: Vec2,
    zoom: Vec2,
    angle: Angle,
}
impl Default for MapCamera {
    fn default() -> Self {
        Self { pos: Vec2::ZERO, zoom: Vec2::ONE, angle: Angle::ZERO }
    }
}
impl MapCamera {
    /// The map in the world around it: its point `pos` is at `center`.
    fn matrix(&self, center: Vec2) -> Mat4 {
        Mat4::from_translation(vec4(center.x, center.y, 0., 0.))
            * Mat4::from_rotation_z(self.angle)
            * Mat4::from_scale(vec4(self.zoom.x, self.zoom.y, 1., 1.))
            * Mat4::from_translation(vec4(-self.pos.x, -self.pos.y, 0., 0.))
    }

    /// `at` is where the fingers are, and `scroll` how much they moved, in the world around the map.
    fn apply(&mut self, center: Vec2, at: Vec2, scroll: Vec2, zoom: Vec2, rotate: Angle) {
        let under = self.to_map(at - scroll - center);
        self.zoom = (self.zoom * zoom).map(|zoom| zoom.clamp(0.2, 8.));
        self.angle += rotate;
        // What was under the fingers goes back under them.
        self.pos += under - self.to_map(at - center);
    }
    /// The point of the map at `offset` from the center.
    fn to_map(&self, offset: Vec2) -> Vec2 {
        let (cos, sin) = (-self.angle).cos_sin();
        self.pos + vec2(offset.x * cos - offset.y * sin, offset.x * sin + offset.y * cos) / self.zoom
    }
}

#[hexga_engine::main]
async fn main() {
    let center = Rect2::ASPECT_16_9.center();
    let mut camera = MapCamera::default();
    let mut since_tap = Duration::from_secs(1.);

    loop {
        let frame = AppLoop.next_frame().await;
        since_tap += frame.dt;
        if Input.touchs().down().any(|(_, touch)| touch.is_pressed() && touch.touch_origin == TouchOrigin::Finger) {
            if since_tap.secs() < 0.3 {
                camera = MapCamera::default();
            }
            since_tap = Duration::ZERO;
        }
        Draw.clear_target(Color::rgb(0.01, 0.01, 0.02));
        let _focus = Draw.focus(Rect2::ASPECT_16_9);

        // All the gestures of the frame together.
        let gestures = Input.gestures();
        camera.apply(center, gestures.pos_world(), gestures.scroll_world(), gestures.zoom, gestures.rotate);

        // The same with the mouse.
        let mouse = Input.mouse_pos_world();
        if Input.is_down(MouseButton::Left) && !Input.is_pressed(MouseButton::Left) {
            camera.apply(center, mouse, Input.mouse_delta_world(), Vec2::ONE, Angle::ZERO);
        }
        if Input.is_down(MouseButton::Right) {
            camera.angle += (Input.mouse_delta().x * 0.2).degree();
        }
        camera.apply(center, mouse, Vec2::ZERO, Vec2::splat((Input.mouse_wheel().y * 0.1).exp()), Angle::ZERO);
        if Input.is_pressed(KeyCode::R) {
            camera = MapCamera::default();
        }

        // The map.
        Draw.push_mul(camera.matrix(center));
        for y in -8..8 {
            for x in -8..8 {
                let color = match (x, y) {
                    (0, 0) => Color::ORANGE,
                    _ if (x + y) % 2 == 0 => Color::rgb(0.05, 0.09, 0.14),
                    _ => Color::rgb(0.08, 0.14, 0.2),
                };
                rect2(x as float, y as float, 1., 1.).with_color(color).draw();
            }
        }
        for (x, y, color) in [(-3., 1.5, Color::RED), (2.5, -2., Color::GREEN), (5., 2.5, Color::AZURE), (-5.5, -2.5, Color::YELLOW)] {
            DrawCircle::new(vec2(x, y), 0.4).with_color(color).draw();
        }
        Draw.pop_matrix();

        // The fingers, and their center.
        for (_, touch) in Input.touchs().down() {
            if touch.touch_origin == TouchOrigin::Finger {
                DrawCircle::new(touch.pos_world(), 0.5).with_color(Color::WHITE.with_a(0.4)).draw();
            }
        }
        if gestures.is_active() {
            DrawCircle::new(gestures.pos_world(), 0.15).with_color(Color::WHITE).draw();
        }

        let started = [("scroll", gestures.is_scrolling), ("zoom", gestures.is_zooming), ("rotate", gestures.is_rotating)];
        for (i, (name, active)) in started.into_iter().enumerate() {
            DrawText::new(name, vec2(0.3, 8.6 - 0.7 * i as float), 0.6).with_color(if active { Color::YELLOW } else { Color::GRAY }).draw();
        }
        DrawText::new(format!("zoom x{:.2}, turned by {:.0} deg", camera.zoom.x, camera.angle.degree()), vec2(0.3, 1.3), 0.45).draw();
        DrawText::new("fingers, or the mouse: left, right, wheel", vec2(0.3, 0.7), 0.45).with_color(Color::GRAY).draw();
    }
}

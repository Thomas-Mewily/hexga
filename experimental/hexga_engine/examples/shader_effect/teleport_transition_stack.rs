//! Overlapping circular camera transitions: spam E while standing on a pad.
//!
//! Each teleport adds a new circle over the entire previous blend. Every older
//! circle keeps growing independently, with its departure camera fixed. Only the
//! newest camera follows the player. Completed layers discard the history they
//! fully cover. Three reusable render targets suffice, regardless of layer count.
//!
//! WASD / arrows: move. E: teleport instantly, including during a transition.
//! Run with `cargo run -p hexga_engine --example teleport_transition_stack`.
use hexga_engine::prelude::*;

#[path = "support/teleport_world.rs"]
mod teleport_world;
use teleport_world::*;

struct Reveal {
    camera: Vec2,
    elapsed: float,
}

struct Transitions {
    base_camera: Vec2,
    layers: Vec<Reveal>,
}

impl Transitions {
    fn new(camera: Vec2) -> Self {
        Self {
            base_camera: camera,
            layers: Vec::new(),
        }
    }

    fn follow(&mut self, player: Vec2) {
        if let Some(newest) = self.layers.last_mut() {
            newest.camera = player;
        } else {
            self.base_camera = player;
        }
    }

    fn advance(&mut self, dt: float) {
        for layer in &mut self.layers {
            layer.elapsed += dt;
        }
        // A completed circle covers everything below it. Preserve all newer
        // circles and their clocks, so cleanup never restarts a visible reveal.
        if let Some(index) = self.layers.iter().rposition(|layer| layer.elapsed >= DURATION) {
            self.base_camera = self.layers[index].camera;
            self.layers.drain(..=index);
        }
    }

    fn teleport(&mut self, destination: Vec2) {
        self.layers.push(Reveal {
            camera: destination,
            elapsed: 0.,
        });
    }
}

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("Stacked teleport transitions | WASD / arrows: move | Spam E: teleport".to_string());
    let shader = Shader::wgsl(include_str!("teleport_transition.wgsl")).expect("invalid teleport shader");
    let size = CurrentWindow.size().max(vec2i(1, 1));
    let mut accumulated = RenderTarget::new(size);
    let mut output = RenderTarget::new(size);
    let mut camera_view = RenderTarget::new(size);
    let mut player = vec2(-0.9, 0.);
    let mut area = 0;
    let mut transitions = Transitions::new(player);
    let mut time = 0.;

    loop {
        let frame = AppLoop.next_frame().await;
        let dt = frame.dt.secs().min(0.05);
        time += dt;
        let direction = Input.direction_float(DpadActions::arrows_wasd());
        player += direction / direction.length().max(1.) * (4. * dt);
        let local = player - PORTALS[area];
        player = PORTALS[area] + vec2(local.x.clamp(-11., 11.), local.y.clamp(-8., 8.));

        transitions.advance(dt);
        transitions.follow(player);
        if (player - PORTALS[area]).length() <= REACH && Input.is_pressed(KeyCode::E) {
            area = 1 - area;
            player = PORTALS[area];
            transitions.teleport(player);
        }

        let size = CurrentWindow.size().max(vec2i(1, 1));
        if accumulated.size() != size {
            accumulated = RenderTarget::new(size);
            output = RenderTarget::new(size);
            camera_view = RenderTarget::new(size);
        }

        render_world(&accumulated, transitions.base_camera, player, time);
        for layer in &transitions.layers {
            render_world(&camera_view, layer.camera, player, time);
            let previous = Texture::from(&accumulated);
            let destination = Texture::from(&camera_view);
            let quad = Rect2::NDC.with_textures([
                DrawTexture::new(&previous),
                DrawTexture::new(&destination),
                DrawTexture::NONE,
                DrawTexture::NONE,
            ]);
            let params = [
                gvec4(0.5, 0.5, (layer.elapsed / DURATION) as Gfloat, 0.),
                gvec4(size.x as Gfloat, size.y as Gfloat, 0., 0.),
                GVec4::ZERO,
                GVec4::ZERO,
                GVec4::ZERO,
                GVec4::ZERO,
            ];
            // Ping-pong: never sample a texture while rendering into it.
            Draw.with_render_target(output.clone_handle(), |pen| {
                pen.clear_target(Color::BLACK);
                pen.with_shader(shader.clone(), params, |pen| quad.draw_in(pen));
            });
            std::mem::swap(&mut accumulated, &mut output);
        }
        Rect2::NDC.with_texture(Texture::from(&accumulated)).draw();

        let hud = Draw.focus(Rect2::ASPECT_16_9);
        let pos = hud.got.pos + vec2(0.3, 0.3);
        Rect2::new(pos - vec2(0.1, 0.15), vec2(14., 1.)).with_color(rgb(0.018, 0.025, 0.04)).draw();
        DrawText::new("WASD / arrows: move    Spam E on a pad: teleport", pos + vec2(0., 0.4), 0.28).draw();
        let status = format!("Active circles: {}    Each circle keeps growing independently", transitions.layers.len());
        DrawText::new(status, pos, 0.26).with_color(Color::CYAN).draw();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spam_preserves_old_circles_and_only_newest_camera_follows() {
        let start = vec2(-0.9, 0.);
        let mut transitions = Transitions::new(start);
        transitions.teleport(PORTALS[1]);
        transitions.advance(0.25);
        transitions.teleport(PORTALS[0]);
        transitions.advance(0.125);
        let moved = vec2(0.5, 0.);
        transitions.follow(moved);
        assert_eq!(transitions.base_camera, start);
        assert_eq!(transitions.layers.len(), 2);
        assert_eq!(transitions.layers[0].camera, PORTALS[1]);
        assert_eq!(transitions.layers[0].elapsed, 0.375);
        assert_eq!(transitions.layers[1].camera, moved);
        assert_eq!(transitions.layers[1].elapsed, 0.125);

        transitions.advance(DURATION - 0.375);
        assert_eq!(transitions.base_camera, PORTALS[1]);
        assert_eq!(transitions.layers.len(), 1);
        assert_eq!(transitions.layers[0].elapsed, DURATION - 0.25);
        transitions.advance(0.25);
        assert!(transitions.layers.is_empty());
        assert_eq!(transitions.base_camera, moved);
    }

    #[test]
    fn sustained_spam_retires_covered_history_and_finishes_at_latest_destination() {
        let mut transitions = Transitions::new(PORTALS[0]);
        for index in 0..1000 {
            transitions.advance(0.125);
            transitions.teleport(PORTALS[(index + 1) % 2]);
            assert!(transitions.layers.len() <= 10);
        }
        transitions.advance(DURATION);
        assert!(transitions.layers.is_empty());
        assert_eq!(transitions.base_camera, PORTALS[0]);
        transitions.follow(vec2(1., 2.));
        assert_eq!(transitions.base_camera, vec2(1., 2.));
    }
}

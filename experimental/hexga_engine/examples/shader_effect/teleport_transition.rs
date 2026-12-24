//! Instant teleportation, with a circular reveal between two camera renders.
//!
//! WASD / arrows: move the square. E near a pad: teleport in either direction.
//! The old camera stays at departure while the new camera follows the player.
//! Movement remains available during the reveal; E is ignored until it finishes.
//! No assets or engine changes are needed.
//!
//! Run with `cargo run -p hexga_engine --example teleport_transition`.
use hexga_engine::prelude::*;

#[path = "support/teleport_world.rs"]
mod teleport_world;
use teleport_world::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transition_shader_validates_without_a_gpu() {
        // Shader::wgsl parses and validates the whole shader before checking GPU
        // initialization. A syntax/type error must not be mistaken for no GPU.
        match Shader::wgsl(include_str!("teleport_transition.wgsl")) {
            Err(ShaderError::GpuNotInit) | Ok(_) => {}
            Err(error) => panic!("invalid transition shader: {error}"),
        }
    }
}

struct Transition {
    old_camera: Vec2,
    elapsed: float,
}

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("Teleport transition | WASD / arrows: move | E: teleport".to_string());
    let shader = Shader::wgsl(include_str!("teleport_transition.wgsl")).expect("invalid teleport shader");
    let size = CurrentWindow.size().max(vec2i(1, 1));
    let mut old_view = RenderTarget::new(size);
    let mut new_view = RenderTarget::new(size);
    let mut player = vec2(-0.9, 0.);
    let mut area = 0;
    let mut transition: Option<Transition> = None;
    let mut time = 0.;

    loop {
        let frame = AppLoop.next_frame().await;
        let dt = frame.dt.secs().min(0.05);
        time += dt;
        let direction = Input.direction_float(DpadActions::arrows_wasd());
        player += direction / direction.length().max(1.) * (4. * dt);
        let local = player - PORTALS[area];
        player = PORTALS[area] + vec2(local.x.clamp(-11., 11.), local.y.clamp(-8., 8.));

        if let Some(active) = &mut transition {
            active.elapsed += dt;
            if active.elapsed >= DURATION {
                transition = None;
            }
        }
        let near_portal = (player - PORTALS[area]).length() <= REACH;
        if transition.is_none() && near_portal && Input.is_pressed(KeyCode::E) {
            transition = Some(Transition {
                old_camera: player,
                elapsed: 0.,
            });
            area = 1 - area;
            player = PORTALS[area]; // Gameplay teleports now, not at the end of the animation.
        }

        let size = CurrentWindow.size().max(vec2i(1, 1));
        if new_view.size() != size {
            old_view = RenderTarget::new(size);
            new_view = RenderTarget::new(size);
        }
        render_world(&new_view, player, player, time);
        if let Some(active) = &transition {
            // Keep the departure camera fixed, but render the current world: the
            // player has already left. Re-rendering also handles window resizing.
            render_world(&old_view, active.old_camera, player, time);
            let params = [
                // Both cameras center on the player at the instant of teleportation.
                gvec4(0.5, 0.5, (active.elapsed / DURATION) as Gfloat, 0.),
                gvec4(size.x as Gfloat, size.y as Gfloat, 0., 0.),
                GVec4::ZERO,
                GVec4::ZERO,
                GVec4::ZERO,
                GVec4::ZERO,
            ];
            let old_texture = Texture::from(&old_view);
            let new_texture = Texture::from(&new_view);
            let quad = Rect2::NDC.with_textures([
                DrawTexture::new(&old_texture),
                DrawTexture::new(&new_texture),
                DrawTexture::NONE,
                DrawTexture::NONE,
            ]);
            Draw.with_shader(shader.clone(), params, |pen| quad.draw_in(pen));
        } else {
            Rect2::NDC.with_texture(Texture::from(&new_view)).draw();
        }

        // Draw instructions after compositing, so they never get wiped away.
        let hud = Draw.focus(Rect2::ASPECT_16_9);
        let pos = hud.got.pos + vec2(0.3, 0.3);
        Rect2::new(pos - vec2(0.1, 0.15), vec2(12., 1.)).with_color(rgb(0.018, 0.025, 0.04)).draw();
        DrawText::new("WASD / arrows: move    E: teleport", pos + vec2(0., 0.4), 0.28).draw();
        let status = if transition.is_some() {
            "Two cameras + an expanding circle mask"
        } else if near_portal {
            "Press E to travel to the other pad"
        } else {
            "Walk to the glowing pad"
        };
        DrawText::new(status, pos, 0.26).with_color(Color::CYAN).draw();
    }
}

//! Draws moving bunnies and reports the sprite count and FPS in the window title.
//!
//! Left click or press Space to add 250 bunnies at the cursor, up to 50,000.
//! Right click to keep just one bunny.
//! Press Control + Shift + F12 to export the profiler to `diagnostics/profiler`.
//! Run with `cargo run -p hexga_engine --example bunny_mark`.
use hexga_engine::prelude::*;

const BUNNIES_PER_BATCH: usize = 250;
const MAX_BUNNIES: usize = 50_000;

struct Bunny {
    position: Vec2,
    velocity: Vec2,
}

impl Bunny {
    fn step(&mut self, dt: float, half_size: Vec2) {
        self.position += self.velocity * dt;

        let min_x = -1.0 + half_size.x;
        let max_x = 1.0 - half_size.x;
        let min_y = -1.0 + half_size.y;
        let max_y = 1.0 - half_size.y;

        if self.position.x < min_x {
            self.position.x = min_x;
            self.velocity.x = self.velocity.x.abs();
        } else if self.position.x > max_x {
            self.position.x = max_x;
            self.velocity.x = -self.velocity.x.abs();
        }

        if self.position.y < min_y {
            self.position.y = min_y;
            self.velocity.y = self.velocity.y.abs();
        } else if self.position.y > max_y {
            self.position.y = max_y;
            self.velocity.y = -self.velocity.y.abs();
        }
    }
}

fn random_unit(seed: &mut u32) -> float {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    (*seed >> 8) as float / 16_777_216.0
}

fn add_bunnies(bunnies: &mut Vec<Bunny>, count: usize, position: Vec2, seed: &mut u32) {
    for _ in 0..count {
        let velocity = vec2(random_unit(seed) * 1.6 - 0.8, random_unit(seed) * 1.6 - 0.8);
        bunnies.push(Bunny { position, velocity });
    }
}

#[hexga_engine::main]
async fn main() {
    let bunny = Texture::load("experimental/hexga_engine/asset/bunny_from_notan_repo_tmp.png")
        .expect("failed to load the bunny mark texture");
    let bunny_pixels = bunny.size().to_float();
    CurrentWindow.set_title("BunnyMark — LMB/Space add, RMB keep one".to_owned());

    let mut bunnies = Vec::new();
    let mut seed = 0xB00B_1E5;
    add_bunnies(&mut bunnies, BUNNIES_PER_BATCH, vec2(0.0, 0.0), &mut seed);

    let mut fps_elapsed: float = 0.0;
    let mut fps_frames = 0;

    loop {
        let frame = AppLoop.next_frame().await;
        fps_elapsed += frame.dt.secs();
        fps_frames += 1;

        let window = CurrentWindow.size().to_float();
        if Input.is_pressed(MouseButton::Right) {
            bunnies.truncate(1);
        } else if Input.is_pressed(MouseButton::Left) || Input.is_pressed(KeyCode::Space) {
            let mouse = Input.mouse_pos();
            let position = vec2(2.0 * mouse.x / window.x.max(1.0) - 1.0, 1.0 - 2.0 * mouse.y / window.y.max(1.0));
            let count = std::cmp::min(BUNNIES_PER_BATCH, MAX_BUNNIES.saturating_sub(bunnies.len()));
            add_bunnies(&mut bunnies, count, position, &mut seed);
        }

        if fps_elapsed >= 0.5 {
            let fps = fps_frames as float / fps_elapsed;
            CurrentWindow.set_title(format!("BunnyMark — {} bunnies — {fps:.0} FPS | LMB/Space add, RMB keep one", bunnies.len()));
            fps_elapsed = 0.0;
            fps_frames = 0;
        }

        let sprite_size = vec2(2.0 * bunny_pixels.x / window.x.max(1.0), 2.0 * bunny_pixels.y / window.y.max(1.0));
        let half_size = sprite_size / 2.0;
        let dt = frame.dt.secs().min(0.05);

        Draw.set_sampler(Sampler::NEAREST);
        for bunny_state in &mut bunnies {
            bunny_state.step(dt, half_size);
            let bounds = Rect2::new(bunny_state.position - half_size, sprite_size);
            Draw.quad(DrawQuad::new(bounds, Color::WHITE).with_texture(&bunny));
        }
    }
}

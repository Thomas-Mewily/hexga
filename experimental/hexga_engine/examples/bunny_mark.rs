//! Draws moving bunnies, each tinted with a random color, and reports the sprite count and FPS in the window title.
//!
//! Left click or press Space to add 250 bunnies at the cursor, up to 50,000.
//! Right click to keep just one bunny.
//! Press Control + Shift + F12 to export the profiler to `diagnostics/profiler`.
//! Run with `cargo run -p hexga_engine --example bunny_mark --release`.
use hexga_engine::random::RngDummy64;
use hexga_engine::prelude::*;

const BUNNIES_PER_BATCH: usize = 100;
/// The speed of a bunny on each axis is random in `-MAX_SPEED..MAX_SPEED`: the window is 2 units wide and 2 units high.
const MAX_SPEED: float = 0.8;

struct Bunny {
    position: Vec2,
    velocity: Vec2,
    /// Multiplied by the texture.
    color: Color,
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

/// A bright color with a random hue: any hue, but never dark, so the bunny stays readable.
fn random_color(rng: &mut RngDummy64) -> Color {
    let hue: float = rng.random();
    hsl(hue, 1.0, 0.6).to_color()
}

fn add_bunnies(bunnies: &mut Vec<Bunny>, count: usize, position: Vec2, rng: &mut RngDummy64) {
    for _ in 0..count {
        let velocity = vec2(rng.random_inside(&(-MAX_SPEED..MAX_SPEED)), rng.random_inside(&(-MAX_SPEED..MAX_SPEED)));
        let color = random_color(rng);
        bunnies.push(Bunny { position, velocity, color });
    }
}

fn app_param() -> AppParam {
    let mut param = AppParam::default();
    // Off, so that the `Batched` toggle compares drawing with and without a batch.
    param.gpu.batch_draw = false;
    param
}

#[hexga_engine::main(app_param)]
async fn main() {
    let bunny = Texture::load("experimental/hexga_engine/asset/bunny_from_notan_repo_tmp.png")
        .expect("failed to load the bunny mark texture");
    let bunny_pixels = bunny.size().to_float();
    CurrentWindow.set_title("BunnyMark : LMB/Space add, RMB keep one".to_owned());

    let mut bunnies = Vec::new();
    let mut rng = RngDummy64::from_seed(0xB00B_1E5);
    add_bunnies(&mut bunnies, BUNNIES_PER_BATCH, vec2(0.0, 0.0), &mut rng);

    let mut batched = true;

    loop {
        let frame = AppLoop.next_frame().await;

        let window = CurrentWindow.size().to_float();
        if Input.is_pressed(MouseButton::Right) {
            bunnies.truncate(1);
        } else if Input.is_down(MouseButton::Left | KeyCode::Space) {
            let mouse = Input.mouse_pos();
            let position = vec2(2.0 * mouse.x / window.x.max(1.0) - 1.0, 1.0 - 2.0 * mouse.y / window.y.max(1.0));
            add_bunnies(&mut bunnies, BUNNIES_PER_BATCH, position, &mut rng);
        }
        if Input.is_pressed(KeyCode::Enter)
        {
            batched ^= true;
        }

        // The stats of the last second: the title only changes when they (or the bunny count) do.
        CurrentWindow.set_title(format!("BunnyMark : {} bunnies : {} | LMB/Space add, RMB keep one, Batched: {} (Enter to toggle)", bunnies.len(), Diagnostics.frame_stats(), batched));

        let sprite_size = vec2(2.0 * bunny_pixels.x / window.x.max(1.0), 2.0 * bunny_pixels.y / window.y.max(1.0));
        let half_size = sprite_size / 2.0;
        let dt = frame.dt.secs().min(0.05);

        Draw.set_sampler(Sampler::NEAREST);

        if batched
        {
            // The graphics are locked once for every bunny.
            Draw.batch(|draw| {
                for bunny_state in &mut bunnies {
                    bunny_state.step(dt, half_size);
                    let bounds = Rect2::new(bunny_state.position - half_size, sprite_size);
                    draw.quad(DrawQuad::new(bounds, bunny_state.color).with_texture(&bunny));
                }
            });
        }else {
            for bunny_state in &mut bunnies {
                bunny_state.step(dt, half_size);
                let bounds = Rect2::new(bunny_state.position - half_size, sprite_size);
                Draw.quad(DrawQuad::new(bounds, bunny_state.color).with_texture(&bunny));
            }           
        }
    }
}

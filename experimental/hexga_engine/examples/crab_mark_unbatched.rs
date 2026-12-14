//! Press Control + Shift + F12 to export the profiler to `diagnostics/profiler`.
//! Run with `cargo run -p hexga_engine --example crab_mark_unbatched --release`.
use hexga_engine::random::RngDummy64;
use hexga_engine::prelude::*;

const CRAB_PER_BATCH: usize = 100;
const MAX_SPEED: float = 0.8;

struct Rustaceane {
    position: Vec2,
    velocity: Vec2,
    /// Multiplied by the texture.
    color: Color,
}

impl Rustaceane {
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

fn random_color(rng: &mut RngDummy64) -> Color {
    let hue: float = rng.random();
    hsl(hue, 1.0, 0.6).to_color()
}

fn add_crabs(crabs: &mut Vec<Rustaceane>, count: usize, position: Vec2, rng: &mut RngDummy64) {
    for _ in 0..count {
        let velocity = vec2(rng.random_inside(&(-MAX_SPEED..MAX_SPEED)), rng.random_inside(&(-MAX_SPEED..MAX_SPEED)));
        let color = random_color(rng);
        crabs.push(Rustaceane { position, velocity, color });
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
    // On the web there is no disk: the assets are embedded in the binary (elsewhere, they are read from the disk)
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    let ferris = Texture::load("experimental/hexga_engine/asset/ferris.png")
        .expect("failed to load the ferris texture");
    let ferris_pixels = ferris.size().to_float();
    CurrentWindow.set_title("CrabMark : LMB/Space add, RMB keep one".to_owned());

    let mut rustaceanes = Vec::new();
    let mut rng = RngDummy64::default();
    add_crabs(&mut rustaceanes, CRAB_PER_BATCH, vec2(0.0, 0.0), &mut rng);

    let mut batched = true;

    loop {
        let frame = AppLoop.next_frame().await;

        let window = CurrentWindow.size().to_float();
        if Input.is_pressed(MouseButton::Right) {
            rustaceanes.truncate(1);
        } else if Input.is_down(MouseButton::Left | KeyCode::Space) {
            let mouse = Input.mouse_pos();
            let position = vec2(2.0 * mouse.x / window.x.max(1.0) - 1.0, 1.0 - 2.0 * mouse.y / window.y.max(1.0));
            add_crabs(&mut rustaceanes, CRAB_PER_BATCH, position, &mut rng);
        }
        if Input.is_pressed(KeyCode::Enter)
        {
            batched ^= true;
        }

        let stats = Profiler.frame_stats();
        let draws_per_ms = if stats.draw.millis() > 0.0 { rustaceanes.len() as float / stats.draw.millis() } else { 0.0 };
        CurrentWindow.set_title(format!("CrabMark : {} crab : {:.0} draws/ms : {} | LMB/Space add, RMB keep one, Batched: {} (Enter to toggle)", rustaceanes.len(), draws_per_ms, stats, batched));

        let sprite_size = vec2(2.0 * ferris_pixels.x / window.x.max(1.0), 2.0 * ferris_pixels.y / window.y.max(1.0));
        let half_size = sprite_size / 2.0;
        let dt = frame.dt.secs();

        Draw.set_sampler(Sampler::NEAREST);

        if batched
        {
            // The graphics singleton is locked once for every crab. Other thread can't use Draw during that time.
            Draw.batch(|draw| {
                for crab in &mut rustaceanes {
                    crab.step(dt, half_size);
                    let bounds = Rect2::new(crab.position - half_size, sprite_size);
                    draw.quad(DrawQuad::new(bounds, crab.color).with_texture(&ferris));
                }
            });
        }else {
            for crab in &mut rustaceanes {
                crab.step(dt, half_size);
                let bounds = Rect2::new(crab.position - half_size, sprite_size);
                Draw.quad(DrawQuad::new(bounds, crab.color).with_texture(&ferris));
            }           
        }
    }
}

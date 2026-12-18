//! A player: Larry, moved with the keyboard. All its animations come from one sprite sheet, `asset/larry.png`.
//!
//! The folder `asset/player` is a pack, which mixes the formats it can load: gifs, Aseprite files, images, sprite sheets
//! (`.ron` and `.json`), made of `larry.png` by the `player_assets` example. Its `animations.ron` cuts the other ones
//! from `larry.png` directly, and the one of the sub folder `small` does it for every animation of the small Larry
//! (`small/walk`...).
//!
//! The example only changes the name of the animation played, depending on what Larry does, whatever its format. The
//! window title says which file it comes from.
//!
//! The animations of the current size are all shown below, the one played with a lighter background.
//!
//! | Key | |
//! |---|---|
//! | Left / Right, A / D | walk (turning while walking skids) |
//! | Space, Up, W | jump |
//! | Down, S | squat |
//! | H | hold something, or not |
//! | K | kick |
//! | T | spin, or stop |
//! | L | lose, lose differently (big only), play again |
//! | C | climb (then Up / Down), or stop |
//! | M | small, or big |
//!
//! Larry is by Thomas / Mewily, under the CC BY-SA 4.0 license.
//!
//! Run with `cargo run -p hexga_animation --example player`
// The gpu types (wgpu) are deep: checking that they are `Sync` goes past the default recursion limit (128).
#![recursion_limit = "256"]
use hexga_engine::prelude::*;

/// The pack: in the folder of the crate, from any working directory. On the web, at `asset/player`, where it is embedded (see
/// `main`): the folder of the crate on the computer that built it is not a path of every platform (`D:\...` on Windows).
const PACK: &str = if cfg!(target_arch = "wasm32") { "asset/player" } else { concat!(env!("CARGO_MANIFEST_DIR"), "/asset/player") };
/// The size of the frames, in pixels.
const FRAME: float = 32.;
// The speeds are in pixels of the sprite, by second.
const WALK: float = 60.;
const CLIMB: float = 40.;
const JUMP: float = 170.;
const GRAVITY: float = 450.;
/// How long the skid and the kick last, in seconds.
const TURN: float = 0.15;
const KICK: float = 0.3;

#[derive(Default)]
struct Player {
    /// In pixels of the sprite: from the middle of the window, and above the ground.
    pos: Vec2,
    speed_y: float,
    facing_left: bool,
    walking: bool,
    holding: bool,
    climbing: bool,
    spinning: bool,
    small: bool,
    /// 0: playing, then the animations of losing.
    lost: u8,
    /// The time left to skid and to kick.
    turn: float,
    kick: float,
}

/// What is shown of the player.
struct Pose {
    animation: &'static str,
    mirrored: bool,
    /// `false`: stays on its frame.
    moving: bool,
}

impl Player {
    /// Moves it with the keyboard. `half_width`: how far it can go from the middle.
    fn update(&mut self, dt: float, half_width: float) -> Pose {
        if Input.is_pressed(KeyCode::M) {
            self.small = !self.small;
        }
        if Input.is_pressed(KeyCode::L) {
            // The small one has a single way to lose.
            self.lost = (self.lost + 1) % if self.small { 2 } else { 3 };
        }
        if Input.is_pressed(KeyCode::H) {
            self.holding = !self.holding;
        }
        if Input.is_pressed(KeyCode::T) {
            self.spinning = !self.spinning;
        }
        if Input.is_pressed(KeyCode::C) {
            self.climbing = !self.climbing;
            self.speed_y = 0.;
        }
        if Input.is_pressed(KeyCode::K) {
            self.kick = KICK;
        }
        self.turn -= dt;
        self.kick -= dt;

        let lost = Ord::min(self.lost, if self.small { 1 } else { 2 });
        let up = Input.is_down(KeyCode::Up | KeyCode::W);
        let down = Input.is_down(KeyCode::Down | KeyCode::S);
        let squat = down && !self.climbing && self.pos.y <= 0.;
        let mut direction = 0.;
        if lost == 0 && !squat {
            if Input.is_down(KeyCode::Left | KeyCode::A) {
                direction -= 1.;
            }
            if Input.is_down(KeyCode::Right | KeyCode::D) {
                direction += 1.;
            }
        }
        if direction != 0. {
            let left = direction < 0.;
            if left != self.facing_left && self.walking && self.pos.y <= 0. {
                self.turn = TURN;
            }
            self.facing_left = left;
        }
        self.walking = direction != 0.;
        self.pos.x = (self.pos.x + direction * WALK * dt).clamp(-half_width, half_width);

        if self.climbing {
            let climb = (up as i32 - down as i32) as float;
            self.pos.y = (self.pos.y + climb * CLIMB * dt).clamp(0., 80.);
        } else {
            if lost == 0 && self.pos.y <= 0. && Input.is_pressed(KeyCode::Space | KeyCode::Up | KeyCode::W) {
                self.speed_y = JUMP;
            }
            self.speed_y -= GRAVITY * dt;
            self.pos.y += self.speed_y * dt;
            if self.pos.y <= 0. {
                self.pos.y = 0.;
                self.speed_y = 0.;
            }
        }

        // Which way it faces: the sheet faces right, and only the skid faces left.
        let pose = |animation| Pose { animation, mirrored: self.facing_left, moving: true };
        // From the front or the back: not mirrored.
        let front = |animation| Pose { animation, mirrored: false, moving: true };
        let held = |held: &'static str, free: &'static str| if self.holding { held } else { free };
        match lost {
            1 => front("lose"),
            2 => front("lose2"),
            _ if self.spinning => front("spin"),
            _ if self.climbing => Pose { moving: up || down || direction != 0., ..front("climb") },
            _ if self.kick > 0. => pose("kick"),
            _ if self.pos.y > 0. && self.speed_y > 0. => pose(held("jump_hold", "jump")),
            _ if self.pos.y > 0. => pose(held("fall_hold", "fall")),
            _ if squat => pose(held("squat_hold", "squat")),
            _ if self.turn > 0. => Pose { mirrored: !self.facing_left, ..pose("revert") },
            _ if self.walking => pose(held("walk_hold", "walk")),
            _ => pose("base"),
        }
    }

    /// The name, in the pack, of this animation for its size.
    fn name_of(&self, animation: &str) -> String {
        match self.small {
            true => format!("small/{animation}"),
            false => animation.to_owned(),
        }
    }
}

/// A rectangle of the window (from `-1` to `1` on each axis), of `pixels` pixels, its bottom middle at `bottom`.
fn pixel_rect(bottom: Vec2, pixels: Vec2, window: Vec2) -> Rect2 {
    let size = vec2(2. * pixels.x / window.x.max(1.), 2. * pixels.y / window.y.max(1.));
    Rect2::new(bottom - vec2(size.x / 2., 0.), size)
}

/// Draws a frame on a rectangle, from right to left if `mirrored`.
fn draw_frame(frame: &TextureRegion, rect: Rect2, mirrored: bool) {
    let mut uv = frame.texture_uv();
    if mirrored {
        uv.pos.x += uv.size.x;
        uv.size.x = -uv.size.x;
    }
    Draw.quad(DrawQuad::new(rect, Color::WHITE).with_texture_region(frame).with_uv(uv));
}

#[hexga_engine::main]
async fn main() {
    // On the web there is no disk: the assets are embedded in the binary, at `asset` (elsewhere, they are read from the
    // disk). All of `asset`: the pack uses `asset/larry.png`, outside of its folder.
    wasm_embbed_dir!("asset");
    let mut larry = SpriteAnimation::load(PACK).expect("failed to load the folder of Larry");

    // One preview for each animation, sharing the loaded pack (an asset).
    let mut previews: Vec<(String, SpriteAnimation)> = larry
        .model
        .value()
        .names()
        .map(|name| {
            let mut preview = SpriteAnimation::from(larry.model.clone_handle());
            preview.play(name);
            (name.to_owned(), preview)
        })
        .collect();

    let mut player = Player::default();
    let mut title = String::new();

    loop {
        let frame = AppLoop.next_frame().await;
        let dt = frame.dt.secs();
        let window = CurrentWindow.size().to_float();
        // Pixel art: each pixel of the sprite is a square of pixels of the window.
        let scale = (window.y * 0.4 / FRAME).floor().max(1.);

        let pose = player.update(dt, (window.x / scale - FRAME).max(0.) / 2.);
        let name = player.name_of(pose.animation);
        // Does nothing if it is already the one played.
        larry.transition_to(&name);
        larry.player.paused = !pose.moving;

        // Updating and drawing are separated: update with the time of the frame, then draw the current frame.
        larry.update(frame.dt);
        for (_, preview) in &mut previews {
            preview.update(frame.dt);
        }

        // The animations without a file of their own are written in `animations.ron`.
        let file = larry.model.value().file_of(&name).map_or_else(|| "animations.ron".to_owned(), |file| file.display().to_string());
        let new_title = format!(
            "Larry : {name}{}, from {file} | Left/Right walk, Space jump, Down squat, H hold, K kick, T spin, L lose, C climb, M small",
            if player.holding { " (holding)" } else { "" },
        );
        if new_title != title {
            CurrentWindow.set_title(new_title.clone());
            title = new_title;
        }

        Draw.set_sampler(Sampler::NEAREST);

        // The sky, and the ground under Larry.
        let ground = -0.35;
        Draw.quad(DrawQuad::new(Rect2::new(vec2(-1., -1.), vec2(2., 2.)), Color::rgb(0.45, 0.65, 0.85)));
        Draw.quad(DrawQuad::new(Rect2::new(vec2(-1., -1.), vec2(2., 1. + ground)), Color::rgb(0.35, 0.25, 0.2)));
        let pixel = vec2(2. * scale / window.x.max(1.), 2. * scale / window.y.max(1.));
        let feet = vec2(player.pos.x.round() * pixel.x, ground + player.pos.y.round() * pixel.y);
        if let Some(value) = larry.value() {
            draw_frame(&value, pixel_rect(feet, Vec2::splat(FRAME * scale), window), pose.mirrored);
        }

        // The animations of the current size, in a row at the bottom.
        let shown: Vec<_> = previews.iter().filter(|(name, _)| name.starts_with("small/") == player.small).collect();
        let count = (shown.len() as float).max(1.);
        let small = (window.x * 0.95 / (count * FRAME)).min(window.y * 0.2 / FRAME).floor().max(1.);
        let cell = 2. * FRAME * small / window.x.max(1.);
        for (index, (preview_name, preview)) in shown.into_iter().enumerate() {
            let x = (index as float - (count - 1.) / 2.) * cell;
            let rect = pixel_rect(vec2(x, -0.9), Vec2::splat(FRAME * small), window);
            if *preview_name == name {
                Draw.quad(DrawQuad::new(rect, Color::rgb(0.55, 0.42, 0.34)));
            }
            if let Some(value) = preview.value() {
                draw_frame(&value, rect, false);
            }
        }
    }
}

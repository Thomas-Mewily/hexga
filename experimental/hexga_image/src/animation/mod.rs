//! An animation: a sequence of frames (images, textures...), each one shown during its duration.
//!
//! - [`AnimationOf<T, S>`] stores the frames. Like a grid, its `S` marker chooses how it is serialized, saved and loaded:
//!   - [`Animation<T>`] ([`SerdeAnimation`]): the sequence of frames, with any serde format.
//!   - [`ImageAnimation`] ([`SerdeImageAnimation`]): a gif file.
//! - [`AnimationPlayer`] is the playback state (time, speed, pause, repeat), separated from the frames
//!   so the same animation can be played by many players.
//!
//! ```ignore
//! let walk = ImageAnimation::load_from_fs_at("player_walk.gif")?;
//! let walk: Animation<Texture> = walk.map_ref(Texture::from).with_serde();
//!
//! player.update(dt);
//! let texture = player.value(&walk);
//! ```
use super::*;

// TODO: review it

mod animation;
pub use animation::*;

mod player;
pub use player::*;

mod animated;
pub use animated::*;

mod details;
pub use details::*;

mod gif;
pub use gif::*;

pub mod prelude {
    pub use super::animation::{Animation, AnimationFrame, AnimationOf, ImageAnimation, ImageAnimationOf};
    pub use super::player::AnimationPlayer;
    pub use super::animated::{Animated, AnimatedOf};
    pub use super::traits::*;
}

pub mod traits {}

#[cfg(test)]
mod tests;

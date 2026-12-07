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
#![allow(unused_mut)]
#![allow(unused_variables)]
#![allow(dead_code)]
#![allow(unused_imports)]

use std::{
    io::Write,
    marker::PhantomData,
    ops::{Deref, DerefMut, Index, IndexMut, Range},
};

use hexga_core::{cfg::*, prelude::*};
use hexga_encoding::prelude::*;
use hexga_spatial::grid::*;
use hexga_spatial::prelude::*;
use hexga_math::prelude::*;
use hexga_image::image::*;
use hexga_image::prelude::*;

#[allow(unused_imports)]
#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Visitor, ser::SerializeStruct};

use std::ops::*;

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

pub mod easing;

// Needs `hexga_time` (its time and duration types): disabled until then.
//mod tween;
//pub use tween::Tween;

pub mod prelude {
    pub use super::easing::prelude::*;
    pub use super::animation::{Animation, AnimationFrame, AnimationOf, ImageAnimation, ImageAnimationOf};
    pub use super::player::AnimationPlayer;
    pub use super::animated::{Animated, AnimatedOf};
    pub use super::traits::*;
}

pub mod traits {
    pub use super::easing::traits::*;
}

#[cfg(test)]
mod tests;

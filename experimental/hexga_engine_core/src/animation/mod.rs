//! Animations of textures: [`TextureAnimation`] (gif, image, sprite sheet, Aseprite...), and the packs of them
//! ([`SpriteAnimation`]): the animations of a character, loaded from a folder.
//!
//! The animations themselves (models, players, packs...) are the ones of [`hexga::animation`].
use super::*;

mod sprite_file;
pub use sprite_file::{FrameDuration, SpriteFrame, SpriteFrames, SpriteGrid, SpriteSheetFile};

mod sprite_sheet;
pub use sprite_sheet::SpriteSheet;

mod texture_animation;
pub use texture_animation::{TextureAnimation, TextureAnimationFormat};

#[cfg(all(test, feature = "serde"))]
mod tests;

/// A pack of animations of textures (see [`Animations`]).
pub type SpriteAnimations = Animations<TextureAnimation>;

/// The animations of a character, of a button...: a pack of animations of textures loaded from a folder (shared as an
/// [`Asset`]), played by name.
///
/// ```ignore
/// let mut slime = SpriteAnimation::load("slime")?;
/// slime.transition_to("jump");
/// slime.update(dt);
/// slime.draw(); // the current frame, or `DrawQuad::new(rect, Color::WHITE).with_texture_region(&slime.value()?)`
/// ```
///
/// See the documentation of [`hexga::animation`] for the folder.
pub type SpriteAnimation = AnimationPack<Asset<SpriteAnimations>>;

pub mod prelude {
    pub use super::{FrameDuration, SpriteAnimation, SpriteAnimations, SpriteFrame, SpriteFrames, SpriteGrid, SpriteSheet, SpriteSheetFile, TextureAnimation, TextureAnimationFormat};
}

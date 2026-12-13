#![doc = include_str!("../README.md")]

use std::{
    collections::BTreeMap,
    fmt::{Debug, Display},
    ops::{Deref, DerefMut},
    rc::Rc,
    sync::Arc,
};

use hexga_asset::prelude::*;
use hexga_calendar::prelude::*;
use hexga_core::{cfg::*, prelude::*};
use hexga_encoding::prelude::*;
use hexga_image::prelude::*;
use hexga_io::prelude::*;
use hexga_math::prelude::*;
use hexga_spatial::prelude::*;
use hexga_random::RngDummy64;

#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[cfg(feature = "serde")]
mod serde_fields;
#[cfg(feature = "serde")]
use serde_fields::*;

/// The animations without rendering.
pub use hexga_animation_core::*;


mod pack;
pub use pack::*;

mod gif;
pub use gif::*;

#[cfg(feature = "aseprite")]
mod aseprite;
#[cfg(feature = "aseprite")]
pub use aseprite::*;


pub mod prelude {
    pub use super::traits::*;
    pub use hexga_animation_core::prelude::*;
    pub use super::{AnimationNode, AnimationPack, AnimationTransition, Animations, AnimationsPlayer, Dated, Gif, Weighted};
    #[cfg(feature = "aseprite")]
    pub use super::{Aseprite, AsepriteDirection, AsepriteTag};
}

pub mod traits {
    pub use hexga_animation_core::traits::*;
    pub use super::{AnimationFile, AnimationFileLoadSave, IAnimationModels, IntoAnimationNode, PlayAnimation};
}

#[cfg(test)]
mod tests;

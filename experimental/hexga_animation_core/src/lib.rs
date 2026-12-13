#![doc = include_str!("../README.md")]

use std::{
    fmt::{Debug, Formatter, Result as FmtResult},
    ops::{Index, IndexMut},
    rc::Rc,
    sync::Arc,
};

use hexga_asset::prelude::*;
use hexga_core::{cfg::*, prelude::*};
use hexga_easing::prelude::*;
use hexga_encoding::prelude::*;
use hexga_io::prelude::*;
use hexga_number::prelude::*;
use hexga_time::prelude::*;
use hexga_typedef::float;
use hexga_utils::{
    Restart,
    non_empty_stack::{NonEmptyStackOf, NonEmptyStackPolicy},
    non_empty_vec_deque::{NonEmptyVecDequeOf, NonEmptyVecDequePolicy},
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[cfg(feature = "serde")]
mod serde_fields;
#[cfg(feature = "serde")]
use serde_fields::*;

mod model;
pub use model::*;

mod interpolation;
pub use interpolation::*;

mod animation_model;
pub use animation_model::*;

mod player;
pub use player::*;

mod animation;
pub use animation::*;


pub mod prelude {
    pub use super::traits::*;
    pub use super::{Animation, AnimationFrame, AnimationModel, AnimationPlayer, Crossfade, Interpolation, Keyframes, Step};
    pub use hexga_utils::{
        non_empty_stack::{NonEmptyStack, NonEmptyStackOf},
        non_empty_vec_deque::{NonEmptyVecDeque, NonEmptyVecDequeOf},
    };
}

pub mod traits {
    pub use hexga_core::collections::Length;
    pub use hexga_time::{Finishable, Update, UpdateDt};
    pub use hexga_utils::Restart;
    pub use hexga_easing::IAnimation;
    pub use super::{FromModelOrName, IAnimationModel, IAnimationPlayer, IInterpolation, IntoNode};
}

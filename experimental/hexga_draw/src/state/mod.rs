//! The state of a [`Drawer`], with a stack for each part: the color and its [`ColorMix`], the thickness ([`style`]), the
//! [`viewport`], the [`scissor`]... and the drawables that change it ([`DrawWith`], [`DrawPush`]...).
use super::*;

mod draw_state;
pub use draw_state::*;

pub mod style;
pub use style::*;

pub mod viewport;
pub use viewport::*;

pub mod scissor;
pub use scissor::*;

//! The input: its events and its state are in `hexga_app_event`. Here: the clipboard, and the gamepads read with gilrs.
use super::*;

pub use hexga_app_event::input::*;

mod clipboard;
pub use clipboard::*;

#[cfg(feature = "gamepad")]
mod gamepad_gilrs;
#[cfg(feature = "gamepad")]
pub(crate) use gamepad_gilrs::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::clipboard::prelude::*;
    pub use hexga_app_event::input::prelude::*;
}

pub mod traits {
    pub use super::clipboard::traits::*;
    pub use hexga_app_event::input::traits::*;
}

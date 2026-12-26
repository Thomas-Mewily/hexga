//! The input: its events (keys, mouse, touches, gamepads) and its state ([`InputState`]).
use super::*;

mod keycode;
pub use keycode::*;

mod key;
pub use key::*;

mod buttons;
pub use buttons::*;

mod keyboard;
pub use keyboard::*;

mod input_trait;
pub use input_trait::*;

mod state;
pub use state::*;

mod event;
pub use event::*;

mod mouse;
pub use mouse::*;

mod touch;
pub use touch::*;

mod gesture;
pub use gesture::*;

mod action;
pub use action::*;

#[cfg(feature = "gamepad")]
mod gamepad;
#[cfg(feature = "gamepad")]
pub use gamepad::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{
        event::prelude::*, input_trait::prelude::*, key::prelude::*, keyboard::prelude::*, keycode::prelude::*, mouse::prelude::*, state::prelude::*,
        touch::prelude::*, gesture::prelude::*, action::prelude::*,
    };
    pub use super::buttons::{AnyButton, Buttons};
    #[cfg(feature = "gamepad")]
    pub use super::gamepad::{GamepadAxis, GamepadAxisEvent, GamepadButton, GamepadButtonEvent, GamepadEvent, GamepadEventKind, GamepadID};
}

pub mod traits {
    pub use super::{
        event::traits::*, input_trait::traits::*, key::traits::*, keyboard::traits::*, keycode::traits::*, mouse::traits::*, state::traits::*,
        touch::traits::*, action::traits::*,
    };
}

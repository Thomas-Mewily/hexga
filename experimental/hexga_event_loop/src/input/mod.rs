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

mod clipboard;
pub use clipboard::*;

mod mouse;
pub use mouse::*;

mod touch;
pub use touch::*;

pub mod prelude {
    pub use super::clipboard::Clipboard;
    pub use super::event::{KeyAction, KeyEvent, KeyRepeat, KeyShortcut, KeyState};
    pub use super::key::{Key, KeyModifiers, KeyModifiersFlags};
    pub use super::keyboard::Keyboard;
    pub use super::keycode::{KeyCode, KeyCodeNative, KeyLocation};
    pub use super::mouse::{Mouse, MouseButton, MouseClick, MouseWheel, TouchPhase};
    pub use super::state::InputState;
    pub use super::touch::Touch;
    pub use super::traits::*;
}

pub mod traits {
    pub use super::clipboard::Clipboardable;
    pub use super::event::{KeyConstants, KeyboardShortcuts};
    pub use super::input_trait::{ButtonInput, MouseInput};
    pub use super::key::KeyModifiersExtension;
    pub use super::mouse::TouchPhaseExtension;
}

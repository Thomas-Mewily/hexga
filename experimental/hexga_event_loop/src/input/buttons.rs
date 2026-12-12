use super::*;
use std::collections::HashSet;
use std::ops::BitOr;

pub type KeyCodeManager = ButtonManager<KeyCode>;
pub type MouseButtonManager = ButtonManager<MouseButton>;

/// A set of buttons: what `|` builds, see [`AnyButton`].
pub type Buttons<T> = HashSet<T>;

/// A button of any kind, to mix them in a set.
///
/// `|` builds a [`Buttons`] set of them, which [`ButtonInput`] reads as "any of these": down, pressed or released when one of them is.
///
/// ```ignore
/// if Input.is_down(MouseButton::Left | KeyCode::Space) { shoot(); }
///
/// let jump = KeyCode::Space | KeyCode::Up;
/// if Input.is_pressed(&jump) { jump_now(); } // `&`: the set is kept for the next frames
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum AnyButton {
    Key(KeyCode),
    Mouse(MouseButton),
    #[cfg(feature = "gamepad")]
    Gamepad(GamepadButton),
}
impl From<KeyCode> for AnyButton {
    fn from(button: KeyCode) -> Self {
        Self::Key(button)
    }
}
impl From<MouseButton> for AnyButton {
    fn from(button: MouseButton) -> Self {
        Self::Mouse(button)
    }
}
#[cfg(feature = "gamepad")]
impl From<GamepadButton> for AnyButton {
    fn from(button: GamepadButton) -> Self {
        Self::Gamepad(button)
    }
}

/// `button | button`: the set of both.
macro_rules! impl_button_bit_or {
    ($($button:ty),*) => {$(
        impl<R: Into<AnyButton>> BitOr<R> for $button {
            type Output = Buttons<AnyButton>;
            fn bitor(self, rhs: R) -> Self::Output {
                HashSet::from([self.into(), rhs.into()])
            }
        }
    )*};
}
impl_button_bit_or!(KeyCode, MouseButton, AnyButton);

/// `set | button`: to chain them.
macro_rules! impl_set_bit_or {
    ($($button:ty),*) => {$(
        impl BitOr<$button> for Buttons<AnyButton> {
            type Output = Buttons<AnyButton>;
            fn bitor(mut self, rhs: $button) -> Self::Output {
                self.insert(rhs.into());
                self
            }
        }
    )*};
}
impl_set_bit_or!(KeyCode, MouseButton, AnyButton);
#[cfg(feature = "gamepad")]
impl_set_bit_or!(GamepadButton);

/// Gamepad buttons already have a `|` between themselves (from `#[bit_index]`), which gives [`GamepadButtonFlags`].
/// These are the `|` with the other kinds of buttons.
#[cfg(feature = "gamepad")]
macro_rules! impl_gamepad_bit_or {
    ($($rhs:ty),*) => {$(
        impl BitOr<$rhs> for GamepadButton {
            type Output = Buttons<AnyButton>;
            fn bitor(self, rhs: $rhs) -> Self::Output {
                HashSet::from([self.into(), rhs.into()])
            }
        }
        impl BitOr<$rhs> for GamepadButtonFlags {
            type Output = Buttons<AnyButton>;
            fn bitor(self, rhs: $rhs) -> Self::Output {
                self.map(AnyButton::from).chain([rhs.into()]).collect()
            }
        }
    )*};
}
#[cfg(feature = "gamepad")]
impl_gamepad_bit_or!(KeyCode, MouseButton, AnyButton);

impl ButtonInput<AnyButton> for InputState {
    fn button_state(&self, button: AnyButton) -> ButtonState {
        match button {
            AnyButton::Key(key) => self.button_state(key),
            AnyButton::Mouse(mouse) => self.button_state(mouse),
            #[cfg(feature = "gamepad")]
            AnyButton::Gamepad(gamepad) => self.button_state(gamepad),
        }
    }
    fn old_button_state(&self, button: AnyButton) -> ButtonState {
        match button {
            AnyButton::Key(key) => self.old_button_state(key),
            AnyButton::Mouse(mouse) => self.old_button_state(mouse),
            #[cfg(feature = "gamepad")]
            AnyButton::Gamepad(gamepad) => self.old_button_state(gamepad),
        }
    }
    fn is_pressed(&self, button: AnyButton) -> bool {
        match button {
            AnyButton::Key(key) => ButtonInput::is_pressed(self, key),
            AnyButton::Mouse(mouse) => ButtonInput::is_pressed(self, mouse),
            #[cfg(feature = "gamepad")]
            AnyButton::Gamepad(gamepad) => ButtonInput::is_pressed(self, gamepad),
        }
    }
    fn is_released(&self, button: AnyButton) -> bool {
        match button {
            AnyButton::Key(key) => ButtonInput::is_released(self, key),
            AnyButton::Mouse(mouse) => ButtonInput::is_released(self, mouse),
            #[cfg(feature = "gamepad")]
            AnyButton::Gamepad(gamepad) => ButtonInput::is_released(self, gamepad),
        }
    }
}

/// Any button of the set.
impl<'a> ButtonInput<&'a Buttons<AnyButton>> for InputState {
    fn button_state(&self, buttons: &'a Buttons<AnyButton>) -> ButtonState {
        buttons.iter().any(|&button| self.is_down(button)).into()
    }
    fn old_button_state(&self, buttons: &'a Buttons<AnyButton>) -> ButtonState {
        buttons.iter().any(|&button| self.was_down(button)).into()
    }
    fn is_pressed(&self, buttons: &'a Buttons<AnyButton>) -> bool {
        buttons.iter().any(|&button| ButtonInput::is_pressed(self, button))
    }
    fn is_released(&self, buttons: &'a Buttons<AnyButton>) -> bool {
        buttons.iter().any(|&button| ButtonInput::is_released(self, button))
    }
}
/// Any button of the set.
impl ButtonInput<Buttons<AnyButton>> for InputState {
    fn button_state(&self, buttons: Buttons<AnyButton>) -> ButtonState {
        self.button_state(&buttons)
    }
    fn old_button_state(&self, buttons: Buttons<AnyButton>) -> ButtonState {
        self.old_button_state(&buttons)
    }
    fn is_pressed(&self, buttons: Buttons<AnyButton>) -> bool {
        ButtonInput::is_pressed(self, &buttons)
    }
    fn is_released(&self, buttons: Buttons<AnyButton>) -> bool {
        ButtonInput::is_released(self, &buttons)
    }
}

/// Any button of the flags, ex: `GamepadButton::South | GamepadButton::East`.
#[cfg(feature = "gamepad")]
impl ButtonInput<GamepadButtonFlags> for InputState {
    fn button_state(&self, mut buttons: GamepadButtonFlags) -> ButtonState {
        buttons.any(|button| self.is_down(button)).into()
    }
    fn old_button_state(&self, mut buttons: GamepadButtonFlags) -> ButtonState {
        buttons.any(|button| self.was_down(button)).into()
    }
    fn is_pressed(&self, mut buttons: GamepadButtonFlags) -> bool {
        buttons.any(|button| ButtonInput::is_pressed(self, button))
    }
    fn is_released(&self, mut buttons: GamepadButtonFlags) -> bool {
        buttons.any(|button| ButtonInput::is_released(self, button))
    }
}

//! Keyboard and mouse [`ButtonAction`]s / [`ButtonActions`] of `hexga_utils`.
use super::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{KeyAction, KeyActions, MouseAction, MouseActions};
}
pub mod traits {
    pub use super::{KeyActionsPresets, KeyDpadPresets};
}

pub type KeyAction = ButtonAction<KeyCode>;
pub type MouseAction = ButtonAction<MouseButton>;
/// `let jump: KeyActions = ButtonActions::new(KeyCode::Space.into(), KeyCode::Up.into());`
pub type KeyActions = ButtonActions<KeyAction>;
pub type MouseActions = ButtonActions<MouseAction>;

/// Common keyboard actions: `KeyActions::shift()`, `Dpad::arrows_wasd()`...
pub trait KeyActionsPresets: Sized {
    fn alt() -> Self;
    fn shift() -> Self;
    fn control() -> Self;
    fn meta() -> Self;
}
impl KeyActionsPresets for KeyActions {
    fn alt() -> Self {
        Self::new(KeyCode::AltLeft.into(), KeyCode::AltRight.into())
    }
    fn shift() -> Self {
        Self::new(KeyCode::ShiftLeft.into(), KeyCode::ShiftRight.into())
    }
    fn control() -> Self {
        Self::new(KeyCode::ControlLeft.into(), KeyCode::ControlRight.into())
    }
    fn meta() -> Self {
        Self::new(KeyCode::SuperLeft.into(), KeyCode::SuperRight.into())
    }
}

pub trait KeyDpadPresets: Sized {
    /// The arrow keys (primary) or `WASD` (secondary).
    ///
    /// Uses [`KeyCode`]'s *physical* key positions, so on a non QWERTY layout the
    /// WASD keys map to whatever letters sit in those physical positions.
    /// (ex: `ZQSD` on a French AZERTY keyboard, while the returned values are unchanged.)
    fn arrows_wasd() -> Self;
}
impl KeyDpadPresets for Dpad<KeyActions> {
    fn arrows_wasd() -> Self {
        Self {
            up: KeyActions::new(KeyCode::Up.into(), KeyCode::W.into()),
            down: KeyActions::new(KeyCode::Down.into(), KeyCode::S.into()),
            left: KeyActions::new(KeyCode::Left.into(), KeyCode::A.into()),
            right: KeyActions::new(KeyCode::Right.into(), KeyCode::D.into()),
        }
    }
}

impl ButtonActionInput<KeyCode> for Keyboard {
    fn button_evolution(&self, button: KeyCode, repeat: ButtonRepeat) -> ButtonEvolution {
        self.key_manager(repeat).evolution(button)
    }
}
/// The mouse buttons have no auto repeat: `repeat` is ignored.
impl ButtonActionInput<MouseButton> for Mouse {
    fn button_evolution(&self, button: MouseButton, _repeat: ButtonRepeat) -> ButtonEvolution {
        self.buttons.evolution(button)
    }
}
impl ButtonActionInput<KeyCode> for InputState {
    fn button_evolution(&self, button: KeyCode, repeat: ButtonRepeat) -> ButtonEvolution {
        self.keyboard.button_evolution(button, repeat)
    }
}
impl ButtonActionInput<MouseButton> for InputState {
    fn button_evolution(&self, button: MouseButton, repeat: ButtonRepeat) -> ButtonEvolution {
        self.mouse.button_evolution(button, repeat)
    }
}

// Old version, with the `or` / `and` / `xor` / `not` tree (see `hexga_utils::action`):
//
// pub type KeysAction = ButtonsAction<KeyCode>;
// pub type MousesAction = ButtonsAction<MouseButton>;
//
// impl Button for KeyCode {}
// impl Button for MouseButton {}
//
// hexga_utils::impl_button_trigger_ops!(KeyCode);
// hexga_utils::impl_button_trigger_ops!(MouseButton);
//
// #[cfg(test)]
// mod tests {
//     use super::*;
//
//     #[test]
//     fn key_ops() {
//         let jump: KeysAction = KeyCode::Space | KeyCode::Up;
//         let mut fire: KeysAction = !KeyCode::ShiftLeft & KeyAction::new(KeyCode::F) ^ jump.clone();
//         fire |= KeyCode::Enter;
//         fire &= KeyAction::new(KeyCode::A);
//         let _click: MousesAction = MouseButton::Left | MouseButton::Right;
//         assert!(matches!(jump, Trigger::Or(_)));
//     }
// }

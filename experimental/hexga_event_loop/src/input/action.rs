//! Keyboard and mouse [`ButtonAction`]s / [`ButtonActions`] of `hexga_utils`.
use super::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{KeyAction, KeyActions, MouseAction, MouseActions};
}
pub mod traits {
    pub use super::{KeyActionsCommon, KeyDpadPresets};
}

pub type KeyAction = ButtonAction<KeyCode>;
pub type MouseAction = ButtonAction<MouseButton>;
/// `let jump: KeyActions = ButtonActions::new().with_primary(Some(KeyCode::Space)).with_secondary(Some(KeyCode::Up));`
pub type KeyActions = ButtonActions<KeyAction>;
pub type MouseActions = ButtonActions<MouseAction>;

/// Common keyboard actions: `KeyActions::shift()`, `Dpad::arrows_wasd()`...
pub trait KeyActionsCommon: Sized {
    fn alt() -> Self;
    fn shift() -> Self;
    fn control() -> Self;
    fn meta() -> Self;
}
impl KeyActionsCommon for KeyActions {
    fn alt() -> Self {
        Self::new().with_primary(Some(KeyCode::AltLeft)).with_secondary(Some(KeyCode::AltRight))
    }
    fn shift() -> Self {
        Self::new().with_primary(Some(KeyCode::ShiftLeft)).with_secondary(Some(KeyCode::ShiftRight))
    }
    fn control() -> Self {
        Self::new().with_primary(Some(KeyCode::ControlLeft)).with_secondary(Some(KeyCode::ControlRight))
    }
    fn meta() -> Self {
        Self::new().with_primary(Some(KeyCode::SuperLeft)).with_secondary(Some(KeyCode::SuperRight))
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
            up: KeyActions::new().with_primary(Some(KeyCode::Up)).with_secondary(Some(KeyCode::W)),
            down: KeyActions::new().with_primary(Some(KeyCode::Down)).with_secondary(Some(KeyCode::S)),
            left: KeyActions::new().with_primary(Some(KeyCode::Left)).with_secondary(Some(KeyCode::A)),
            right: KeyActions::new().with_primary(Some(KeyCode::Right)).with_secondary(Some(KeyCode::D)),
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

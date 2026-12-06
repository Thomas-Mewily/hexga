//! Keyboard and mouse leaves for the generic [`Triggers`] of `hexga_utils`.
use super::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{KeyTrigger, KeyTriggers, MouseTrigger, MouseTriggers};
}
pub mod traits {
    pub use super::{KeyTriggerDpadPresets, KeyTriggerPresets};
}

pub type KeyTrigger = ButtonTrigger<KeyCode>;
pub type MouseTrigger = ButtonTrigger<MouseButton>;
/// `let jump: KeyTriggers = KeyCode::Space | KeyCode::Up;`
pub type KeyTriggers = ButtonTriggers<KeyCode>;
pub type MouseTriggers = ButtonTriggers<MouseButton>;

impl Button for KeyCode {}
impl Button for MouseButton {}

hexga_utils::impl_button_trigger_ops!(KeyCode);
hexga_utils::impl_button_trigger_ops!(MouseButton);

/// Common keyboard triggers: `Triggers::shift()`, `TriggerDpad::arrows_wasd()`...
pub trait KeyTriggerPresets: Sized {
    fn alt() -> Self;
    fn shift() -> Self;
    fn control() -> Self;
    fn meta() -> Self;
}

impl<C: TriggerChildren<KeyTrigger> + PartialEq> KeyTriggerPresets for Triggers<KeyTrigger, C> {
    fn alt() -> Self {
        Self::from(KeyCode::AltLeft).or(KeyCode::AltRight)
    }
    fn shift() -> Self {
        Self::from(KeyCode::ShiftLeft).or(KeyCode::ShiftRight)
    }
    fn control() -> Self {
        Self::from(KeyCode::ControlLeft).or(KeyCode::ControlRight)
    }
    fn meta() -> Self {
        Self::from(KeyCode::SuperLeft).or(KeyCode::SuperRight)
    }
}

pub trait KeyTriggerDpadPresets: Sized {
    /// The arrow keys or `WASD`.
    ///
    /// Uses [`KeyCode`]'s *physical* key positions, so on a non QWERTY layout the
    /// WASD keys map to whatever letters sit in those physical positions.
    /// (ex: `ZQSD` on a French AZERTY keyboard, while the returned values are unchanged.)
    fn arrows_wasd() -> Self;
}
impl<C: TriggerChildren<KeyTrigger> + PartialEq> KeyTriggerDpadPresets for TriggerDpad<KeyTrigger, C> {
    fn arrows_wasd() -> Self {
        Self {
            up: Triggers::from(KeyCode::Up).or(KeyCode::W),
            down: Triggers::from(KeyCode::Down).or(KeyCode::S),
            left: Triggers::from(KeyCode::Left).or(KeyCode::A),
            right: Triggers::from(KeyCode::Right).or(KeyCode::D),
        }
    }
}

impl ButtonTriggerInput<KeyCode> for Keyboard {
    fn button_evolution(&self, button: KeyCode, repeat: ButtonRepeat) -> ButtonEvolution {
        self.key_manager(repeat).evolution(button)
    }
}
/// The mouse buttons have no auto repeat: `repeat` is ignored.
impl ButtonTriggerInput<MouseButton> for Mouse {
    fn button_evolution(&self, button: MouseButton, _repeat: ButtonRepeat) -> ButtonEvolution {
        self.buttons.evolution(button)
    }
}
impl ButtonTriggerInput<KeyCode> for InputState {
    fn button_evolution(&self, button: KeyCode, repeat: ButtonRepeat) -> ButtonEvolution {
        self.keyboard.button_evolution(button, repeat)
    }
}
impl ButtonTriggerInput<MouseButton> for InputState {
    fn button_evolution(&self, button: MouseButton, repeat: ButtonRepeat) -> ButtonEvolution {
        self.mouse.button_evolution(button, repeat)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_ops() {
        let jump: KeyTriggers = KeyCode::Space | KeyCode::Up;
        let mut fire: KeyTriggers = !KeyCode::ShiftLeft & KeyTrigger::new(KeyCode::F) ^ jump.clone();
        fire |= KeyCode::Enter;
        fire &= KeyTrigger::new(KeyCode::A);
        let _click: MouseTriggers = MouseButton::Left | MouseButton::Right;
        assert!(matches!(jump, Triggers::Or(_)));
    }
}

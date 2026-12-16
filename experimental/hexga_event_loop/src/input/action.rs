//! Keyboard and mouse [`ButtonAction`]s / [`ButtonActions`] of `hexga_utils`.
use super::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{DpadAction, DpadActions, KeyAction, KeyActions, MouseAction, MouseActions};
}
pub mod traits {
    pub use super::{InputDirection, KeyActionsCommon};
    pub use hexga_utils::control::{KeyDpadPreset, KeyDpadPresets};
}

pub type KeyAction = ButtonAction<KeyCode>;
pub type MouseAction = ButtonAction<MouseButton>;
/// `let jump: KeyActions = ButtonActions::new().with_primary(Some(KeyCode::Space)).with_secondary(Some(KeyCode::Up));`
pub type KeyActions = ButtonActions<KeyAction>;
pub type MouseActions = ButtonActions<MouseAction>;
/// One key for each of 4 directions, `WASD` by default (see [`KeyDpadPreset`]).
pub type DpadAction = Dpad<KeyAction>;
/// The keys of 4 directions, a primary and a secondary one. By default the arrows or `WASD` (see [`KeyDpadPresets`]).
pub type DpadActions = Dpad<KeyActions>;

/// The direction asked by the player: `x` to the right and `y` up. Opposite directions cancel each other.
///
/// Implemented both ways, by an input with a [`Dpad`] and by a [`Dpad`] with an input:
///
/// ```ignore
/// player.pos += Input.direction_float(DpadAction::wasd()) * speed * dt;
/// cursor += dpad.direction_int(Input);
/// ```
pub trait InputDirection<Other>: Sized {
    /// Each axis is `-1`, `0` or `1`. Ex: to move on a grid.
    fn direction_int(&self, other: Other) -> Vec2i;
    /// The same as [`Self::direction_int`] in float. Not normalized: a diagonal is longer than `1`.
    fn direction_float(&self, other: Other) -> Vec2 {
        self.direction_int(other).to_float()
    }
}
impl<T: Requestable<Ctx>, Ctx: ?Sized> InputDirection<&Ctx> for Dpad<T> {
    fn direction_int(&self, input: &Ctx) -> Vec2i {
        let axis = |positive: &T, negative: &T| positive.is_requested_in(input) as int - negative.is_requested_in(input) as int;
        vec2i(axis(&self.right, &self.left), axis(&self.up, &self.down))
    }
}
impl<T: Requestable<Self>> InputDirection<&Dpad<T>> for InputState {
    fn direction_int(&self, dpad: &Dpad<T>) -> Vec2i {
        dpad.direction_int(self)
    }
    fn direction_float(&self, dpad: &Dpad<T>) -> Vec2 {
        dpad.direction_float(self)
    }
}
impl<T: Requestable<Self>> InputDirection<Dpad<T>> for InputState {
    fn direction_int(&self, dpad: Dpad<T>) -> Vec2i {
        dpad.direction_int(self)
    }
    fn direction_float(&self, dpad: Dpad<T>) -> Vec2 {
        dpad.direction_float(self)
    }
}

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

/// Uses [`KeyCode`]'s *physical* key positions, so on a non QWERTY layout the
/// WASD keys map to whatever letters sit in those physical positions.
/// (ex: `ZQSD` on a French AZERTY keyboard, while the returned values are unchanged.)
impl KeyDpadPreset<KeyCode> for DpadAction {
    fn arrows() -> Self {
        Self { up: KeyCode::Up.into(), down: KeyCode::Down.into(), left: KeyCode::Left.into(), right: KeyCode::Right.into() }
    }
    fn wasd() -> Self {
        Self { up: KeyCode::W.into(), down: KeyCode::S.into(), left: KeyCode::A.into(), right: KeyCode::D.into() }
    }
}

impl KeyDpadPresets<KeyCode> for DpadActions {
    fn arrows_wasd() -> Self {
        let (arrows, wasd) = (DpadAction::arrows(), DpadAction::wasd());
        let both = |primary, secondary| KeyActions::new().with_primary(Some(primary)).with_secondary(Some(secondary));
        Self {
            up: both(arrows.up, wasd.up),
            down: both(arrows.down, wasd.down),
            left: both(arrows.left, wasd.left),
            right: both(arrows.right, wasd.right),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dpad_direction() {
        struct Down(&'static [KeyCode]);
        impl ButtonActionInput<KeyCode> for Down {
            fn button_evolution(&self, button: KeyCode, _: ButtonRepeat) -> ButtonEvolution {
                let state = ButtonState::from(self.0.contains(&button));
                PreviousValue::new(state, state)
            }
        }
        let dpad = DpadActions::arrows_wasd();
        assert_eq!(dpad.direction_int(&Down(&[])), vec2i(0, 0));
        assert_eq!(dpad.direction_int(&Down(&[KeyCode::Right, KeyCode::W])), vec2i(1, 1));
        assert_eq!(dpad.direction_int(&Down(&[KeyCode::A, KeyCode::Down])), vec2i(-1, -1));
        assert_eq!(dpad.direction_int(&Down(&[KeyCode::Left, KeyCode::Right])), vec2i(0, 0));

        assert_eq!(dpad.direction_float(&Down(&[])), vec2(0., 0.));
        assert_eq!(dpad.direction_float(&Down(&[KeyCode::A])), vec2(-1., 0.));
        assert_eq!(dpad.direction_float(&Down(&[KeyCode::Right, KeyCode::W])), vec2(1., 1.));

        let mut input = InputState::default();
        input.keyboard.handle_event(&KeyEvent {
            code: KeyCode::D,
            state: KeyState::Down,
            modifiers: KeyModifiersFlags::EMPTY,
            repeat: KeyRepeat::NotRepeated,
            key: Key::Unknow(KeyNative::Unknow),
            location: KeyLocation::Unknow,
            text: None,
        });
        assert_eq!(input.direction_int(&dpad), vec2i(1, 0));
        assert_eq!(input.direction_int(dpad), dpad.direction_int(&input));
        assert_eq!(input.direction_int(DpadAction::arrows()), vec2i(0, 0));
    }

    #[test]
    fn dpad_presets_and_defaults() {
        assert_eq!(DpadAction::default(), DpadAction::wasd());
        assert_eq!(DpadActions::default(), DpadActions::arrows_wasd());
        assert_eq!(Dpad::<bool>::default(), Dpad { up: false, down: false, left: false, right: false });
        assert_eq!(Dpad::<i32>::default(), Dpad { up: 0, down: 0, left: 0, right: 0 });
        let primary = DpadActions::wasd();
        assert_eq!((primary.up.primary, primary.up.secondary), (Some(DpadAction::wasd().up), None));

        let (arrows, wasd, both) = (DpadAction::arrows(), DpadAction::wasd(), DpadActions::arrows_wasd());
        assert_eq!((arrows.up.button, wasd.up.button), (KeyCode::Up, KeyCode::W));
        assert_eq!((both.left.primary, both.left.secondary), (Some(arrows.left), Some(wasd.left)));
        assert_eq!((both.right.primary, both.down.secondary), (Some(arrows.right), Some(wasd.down)));
    }
}

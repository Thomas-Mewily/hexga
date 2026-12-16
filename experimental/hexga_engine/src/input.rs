//! [`Input`]: the keyboard and the mouse of the current frame, like [`Draw`] is for drawing.
use super::*;

/// Every item of the input of the event loop. Its `prelude` and `traits` are shadowed by the ones below, which extend them.
pub use crate::event_loop::input::*;



singleton_zst!(
    /// The keyboard and the mouse during the current frame (a frame ends after each draw).
    ///
    /// A singleton like [`Draw`]: read it anywhere with [`ButtonInput`] and [`MouseInput`].
    ///
    /// ```ignore
    /// if Input.is_pressed(KeyCode::Space) { jump(); }
    /// if Input.is_down(MouseButton::Left) { shoot_at(Input.mouse_pos()); }
    /// ```
    ///
    /// [`ButtonInput::is_pressed`] stays true until the end of the frame, so with several updates
    /// before a draw, every update sees the press.
    pub struct Input;
);

impl Input {
    /// A copy of the whole state (keyboard, mouse).
    pub fn state(&self) -> InputState {
        INPUT.get_mut().clone()
    }
}

impl<B> ButtonInput<B> for Input
where
    InputState: ButtonInput<B>,
{
    fn button_state(&self, button: B) -> ButtonState {
        INPUT.get_mut().button_state(button)
    }
    fn old_button_state(&self, button: B) -> ButtonState {
        INPUT.get_mut().old_button_state(button)
    }
    fn is_pressed(&self, button: B) -> bool {
        INPUT.get_mut().is_pressed(button)
    }
    fn is_released(&self, button: B) -> bool {
        INPUT.get_mut().is_released(button)
    }
}

impl<B> ButtonActionInput<B> for Input
where
    InputState: ButtonActionInput<B>,
{
    fn button_evolution(&self, button: B, repeat: ButtonRepeat) -> ButtonEvolution {
        INPUT.get_mut().button_evolution(button, repeat)
    }
}

/// Evaluates an action with the current [`Input`]:
///
/// ```ignore
/// let jump = KeyActions::new().with_primary(Some(KeyCode::Space)).with_secondary(Some(KeyCode::Up));
/// if jump.is_requested() { jump(); }
/// ```
pub trait InputRequestable: Requestable<Input> {
    fn is_requested(&self) -> bool {
        self.is_requested_in(&Input)
    }
    fn requested_by(&self) -> Option<&Self::Item> { self.requested_by_in(&Input) }
}
impl<T: Requestable<Input> + ?Sized> InputRequestable for T {}

impl<T: Requestable<Self>> InputDirection<&Dpad<T>> for Input {
    fn direction_int(&self, dpad: &Dpad<T>) -> Vec2i {
        dpad.direction_int(self)
    }
    fn direction_float(&self, dpad: &Dpad<T>) -> Vec2 {
        dpad.direction_float(self)
    }
}
impl<T: Requestable<Self>> InputDirection<Dpad<T>> for Input {
    fn direction_int(&self, dpad: Dpad<T>) -> Vec2i {
        dpad.direction_int(self)
    }
    fn direction_float(&self, dpad: Dpad<T>) -> Vec2 {
        dpad.direction_float(self)
    }
}
/// `dpad.direction_int(Input)`, without the `&`.
impl<T: Requestable<Input>> InputDirection<Input> for Dpad<T> {
    fn direction_int(&self, input: Input) -> Vec2i {
        self.direction_int(&input)
    }
    fn direction_float(&self, input: Input) -> Vec2 {
        self.direction_float(&input)
    }
}

impl MouseInput for Input {
    fn mouse_pos(&self) -> Vec2 {
        INPUT.get_mut().mouse_pos()
    }
    fn mouse_delta(&self) -> Vec2 {
        INPUT.get_mut().mouse_delta()
    }
    fn mouse_wheel(&self) -> Vec2 {
        INPUT.get_mut().mouse_wheel()
    }
    fn is_mouse_inside(&self) -> bool {
        INPUT.get_mut().is_mouse_inside()
    }
}

pub mod prelude {
    pub use super::traits::*;
    pub use super::Input;
    pub use crate::event_loop::input::prelude::*;
}

pub mod traits {
    pub use super::InputRequestable;
    pub use crate::event_loop::input::traits::*;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Requested or not, whatever the input is.
    struct Fixed(bool);
    impl Requestable<Input> for Fixed {
        type Item = Self;
        fn requested_by_in(&self, _: &Input) -> Option<&Self> {
            self.0.then_some(self)
        }
    }

    #[test]
    fn direction_from_the_input_or_the_dpad() {
        let dpad = Dpad { up: Fixed(false), down: Fixed(true), left: Fixed(false), right: Fixed(false) };
        assert_eq!(dpad.direction_int(Input), vec2i(0, -1));
        assert_eq!(dpad.direction_int(&Input), vec2i(0, -1));
        assert_eq!(Input.direction_int(&dpad), vec2i(0, -1));
        assert_eq!(Input.direction_float(dpad), vec2(0., -1.));
    }
}

//! [`Input`]: the keyboard and the mouse of the current frame, like [`Draw`] is for drawing.
use super::*;

/// Updated by the engine runner from the events, before the app receives them. Reset after each draw.
pub(crate) static INPUT: hexga::singleton::SingletonLazyMutex<InputState> = hexga::singleton::SingletonLazyMutex::default();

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
    pub use hexga_event_loop::input::prelude::*;
}

pub mod traits {
    pub use super::InputRequestable;
    pub use hexga_event_loop::input::traits::*;
}

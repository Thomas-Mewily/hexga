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

impl<B> ButtonTriggerInput<B> for Input
where
    InputState: ButtonTriggerInput<B>,
{
    fn button_evolution(&self, button: B, repeat: ButtonRepeat) -> ButtonEvolution {
        INPUT.get_mut().button_evolution(button, repeat)
    }
}

/// Evaluates a trigger with the current [`Input`]:
///
/// ```ignore
/// let jump: KeyTriggers = KeyCode::Space | KeyCode::Up;
/// if jump.is_triggered() { jump(); }
/// ```
pub trait InputTriggerable: Triggerable<Input> {
    fn is_triggered(&self) -> bool {
        self.is_triggered_in(&Input)
    }
    /// The leaves that cause the trigger, see [`Triggerable::triggered_by_in`].
    fn triggered_by(&self) -> Self::TriggeredBy<'_> {
        self.triggered_by_in(&Input)
    }
}
impl<T: Triggerable<Input> + ?Sized> InputTriggerable for T {}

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
    pub use super::Input;
    pub use super::InputTriggerable;
    pub use hexga_event_loop::input::prelude::*;
}

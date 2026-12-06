use super::*;

pub mod prelude {
    pub use super::traits::*;
}
pub mod traits {
    pub use super::{ButtonInput, MouseInput};
}

/// Reads the state of buttons during the current frame: keys ([`KeyCode`]), mouse buttons ([`MouseButton`])...
///
/// Implemented by the state ([`InputState`], [`Keyboard`], [`Mouse`]...) and by a singleton like `Input` in the engine:
///
/// ```ignore
/// if Input.is_pressed(KeyCode::Space) { jump(); }
/// if Input.is_down(MouseButton::Left) { shoot(); }
/// ```
pub trait ButtonInput<B> {
    /// Down or up now.
    fn button_state(&self, button: B) -> ButtonState;
    /// Down or up at the end of the previous frame.
    fn old_button_state(&self, button: B) -> ButtonState;

    /// Went down during the frame, even if it was released since.
    fn is_pressed(&self, button: B) -> bool;
    /// Went up during the frame.
    fn is_released(&self, button: B) -> bool;

    fn is_down(&self, button: B) -> bool {
        self.button_state(button).is_down()
    }
    fn is_up(&self, button: B) -> bool {
        self.button_state(button).is_up()
    }
    /// Down at the end of the previous frame.
    fn was_down(&self, button: B) -> bool {
        self.old_button_state(button).is_down()
    }
    /// Up at the end of the previous frame.
    fn was_up(&self, button: B) -> bool {
        self.old_button_state(button).is_up()
    }
}

/// Reads the state of the mouse during the current frame.
pub trait MouseInput {
    /// Position of the cursor in the window, in pixels.
    fn mouse_pos(&self) -> Vec2;
    /// Moved since the previous frame, in pixels.
    fn mouse_delta(&self) -> Vec2;
    /// Scrolled during the frame.
    fn mouse_wheel(&self) -> Vec2;
    /// The cursor is inside the window.
    fn is_mouse_inside(&self) -> bool;
}

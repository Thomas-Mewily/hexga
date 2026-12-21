use super::*;

pub use hexga_utils::button::{ButtonInput, ButtonReleaseAll, EndFrame};

pub mod prelude {
    pub use super::traits::*;
}
pub mod traits {
    pub use super::{ButtonInput, ButtonReleaseAll, EndFrame, MouseInput};
}

/// Reads the state of the mouse during the current frame.
pub trait MouseInput {
    /// Position of the cursor in the window, in pixels.
    fn mouse_pos(&self) -> Vec2;
    /// Position at the end of the previous frame, in pixels.
    fn mouse_old_pos(&self) -> Vec2;
    /// Moved since the previous frame, in pixels.
    fn mouse_delta(&self) -> Vec2;
    /// Scrolled during the frame.
    fn mouse_wheel(&self) -> Vec2;
    /// The cursor is inside the window.
    fn is_mouse_inside(&self) -> bool;
}

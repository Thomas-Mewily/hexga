use super::*;

/// A change of the window, or a request about it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WindowEvent {
    /// The window was resized
    Resize(Vec2i),
    /// The window was moved
    Move(Vec2i),
    /// The window is open
    Open,
    /// The window will be closed
    Close,
    /// The window has been destroyed
    Destroy,
    /// Toggle the window fullscreen: asked by the fullscreen shortcut of `hexga_event_loop` (`F11`), and done by the engine,
    /// which has the window.
    ToggleFullScreen,
    /// The window gain/lose focus
    Focus(bool),
}

use super::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{Mouse, MouseButton, MouseClick, MouseWheel, TouchPhase};
}
pub mod traits {
    pub use super::TouchPhaseExtension;
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, PartialEq, PartialOrd, Debug)]
pub struct MouseWheel {
    pub delta: Vec2,
    pub phase: TouchPhase,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct MouseClick {
    pub button: MouseButton,
    pub state: ButtonState,
}

/// Describes a button of a mouse controller.
///
/// ## Platform-specific
///
/// **macOS:** `Back` and `Forward` might not work with all hardware.
/// **Orbital:** `Back` and `Forward` are unsupported due to orbital not supporting them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Back,
    Forward,
    Other(u16),
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub enum TouchPhase {
    #[default]
    Begin,
    Move,
    End,
    Cancel,
}

pub trait TouchPhaseExtension {
    fn is_begin(&self) -> bool;
    fn is_move(&self) -> bool;
    fn is_end(&self) -> bool;
    fn is_cancel(&self) -> bool;
}

impl TouchPhaseExtension for MouseWheel {
    fn is_begin(&self) -> bool {
        self.phase.is_begin()
    }

    fn is_move(&self) -> bool {
        self.phase.is_move()
    }

    fn is_end(&self) -> bool {
        self.phase.is_end()
    }

    fn is_cancel(&self) -> bool {
        self.phase.is_cancel()
    }
}

impl TouchPhaseExtension for TouchPhase {
    fn is_begin(&self) -> bool {
        matches!(self, Self::Begin)
    }

    fn is_move(&self) -> bool {
        matches!(self, Self::Move)
    }

    fn is_end(&self) -> bool {
        matches!(self, Self::End)
    }

    fn is_cancel(&self) -> bool {
        matches!(self, Self::Cancel)
    }
}

/// The state of the mouse during a frame. Read it with [`MouseInput`] and [`ButtonInput<MouseButton>`].
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Mouse {
    pub(crate) pos: Vec2,
    /// Position at the end of the previous frame.
    pub(crate) old_pos: Vec2,
    /// Scrolled during the frame.
    pub(crate) wheel: Vec2,
    pub(crate) inside: bool,
    pub(crate) buttons: MouseButtonManager,
}

impl Mouse {
    pub fn buttons(&self) -> &MouseButtonManager {
        &self.buttons
    }
    pub fn buttons_mut(&mut self) -> &mut MouseButtonManager {
        &mut self.buttons
    }

    pub fn handle_move(&mut self, pos: Vec2) {
        self.pos = pos;
    }
    pub fn handle_wheel(&mut self, wheel: &MouseWheel) {
        self.wheel += wheel.delta;
    }
    pub fn handle_click(&mut self, click: MouseClick) {
        self.buttons.handle_event(click.button, click.state);
    }
    pub fn handle_focus(&mut self, inside: bool) {
        self.inside = inside;
    }

    /// Starts the next frame (see [`ButtonManager::end_frame`]).
    pub fn end_frame(&mut self) {
        self.old_pos = self.pos;
        self.wheel = zero();
        self.buttons.end_frame();
    }
}

impl ButtonInput<MouseButton> for Mouse {
    fn button_state(&self, button: MouseButton) -> ButtonState {
        self.buttons.button_state(button)
    }
    fn old_button_state(&self, button: MouseButton) -> ButtonState {
        self.buttons.old_button_state(button)
    }
    fn is_pressed(&self, button: MouseButton) -> bool {
        self.buttons.is_pressed(button)
    }
    fn is_released(&self, button: MouseButton) -> bool {
        self.buttons.is_released(button)
    }
}

impl MouseInput for Mouse {
    fn mouse_pos(&self) -> Vec2 {
        self.pos
    }
    fn mouse_delta(&self) -> Vec2 {
        self.pos - self.old_pos
    }
    fn mouse_wheel(&self) -> Vec2 {
        self.wheel
    }
    fn is_mouse_inside(&self) -> bool {
        self.inside
    }
}

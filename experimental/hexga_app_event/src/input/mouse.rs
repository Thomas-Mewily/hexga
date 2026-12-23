use super::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{Mouse, MouseButton, MouseClick, MouseEvent, MouseWheel, TouchPhase};
}
pub mod traits {
    pub use super::TouchPhaseExtension;
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, PartialEq, PartialOrd, Debug)]
pub struct MouseWheel {
    /// Scroll distance in lines. Platform pixel deltas are normalized at 100 pixels per line.
    pub delta: Vec2,
    pub phase: TouchPhase,
}

/// A change of the mouse, received as [`AppEventAction::Mouse`].
#[derive(Debug, Clone, PartialEq)]
pub enum MouseEvent {
    /// The cursor moved to this position, in pixels.
    Move(Vec2),
    /// The cursor entered (`true`) or left the window.
    Focus(bool),
    Wheel(MouseWheel),
    Click(MouseClick),
}

/// A mouse button went down or up, in [`MouseEvent::Click`].
pub type MouseClick = ButtonEvent<MouseButton>;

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


}

impl<'a> EventHandler<&'a MouseEvent> for Mouse {
    type Error = ();
    fn handle_event(&mut self, event: &'a MouseEvent) -> EventResult<&'a MouseEvent, Self::Error> {
        match event {
            MouseEvent::Move(pos) => self.pos = *pos,
            MouseEvent::Focus(inside) => self.inside = *inside,
            MouseEvent::Wheel(wheel) => self.wheel += wheel.delta,
            MouseEvent::Click(click) => {
                let _ = self.buttons.handle_event(click);
            }
        }
        Ok(None)
    }
}

impl ButtonReleaseAll for Mouse {
    fn release_all(&mut self) {
        self.buttons.release_all();
    }
}

/// Starts the next frame: the position becomes the previous one, and the scroll starts again from zero.
impl EndFrame for Mouse {
    fn end_frame(&mut self) {
        self.old_pos = self.pos;
        self.wheel = zero();
        self.buttons.end_frame();
    }
}

/// Forgets the button states and the scroll. Keeps the position, and whether the cursor is inside the window.
impl Clear for Mouse {
    fn clear(&mut self) {
        self.wheel = zero();
        self.buttons.clear();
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
    fn mouse_old_pos(&self) -> Vec2 {
        self.old_pos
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

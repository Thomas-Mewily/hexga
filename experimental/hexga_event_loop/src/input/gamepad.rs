//! Gamepads, read with gilrs (feature `engine_controller`).
//!
//! The gamepad events are [`AppEventAction::Gamepad`]. The state is in [`InputState`]:
//! [`ButtonInput<GamepadButton>`] reads the buttons of every gamepad (a button is down when it is down on any gamepad),
//! and [`InputState::gamepad_axis`] reads an axis of one gamepad.
use super::*;
use std::collections::HashMap;

/// A gamepad. Stays the same while the gamepad is connected.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GamepadId(usize);

/// A button of a gamepad. The names follow the Xbox layout: `South` is A, `East` is B, `North` is Y, `West` is X.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GamepadButton {
    // Action pad

    /// The bottom button of the action pad: A on Xbox, Cross on PlayStation.
    South,
    /// The right button of the action pad: B on Xbox, Circle on PlayStation.
    East,
    /// The top button of the action pad: Y on Xbox, Triangle on PlayStation.
    North,
    /// The left button of the action pad: X on Xbox, Square on PlayStation.
    West,
    /// An extra button of the action pad, on some controllers that have one (not on Xbox or PlayStation pads).
    C,
    /// An extra button of the action pad, on some controllers that have one (not on Xbox or PlayStation pads).
    Z,

    // Triggers

    /// The first shoulder button on the left: LB on Xbox, L1 on PlayStation. Pressed or released, not analog.
    LeftTrigger,
    /// The trigger on the left: LT on Xbox, L2 on PlayStation. Reported as pressed or released; its analog value is not read.
    LeftTrigger2,
    /// The first shoulder button on the right: RB on Xbox, R1 on PlayStation. Pressed or released, not analog.
    RightTrigger,
    /// The trigger on the right: RT on Xbox, R2 on PlayStation. Reported as pressed or released; its analog value is not read.
    RightTrigger2,

    // Menu

    /// The button on the left of the menu, which goes back or opens the view: Back on Xbox, Share or Create on PlayStation.
    Select,
    /// The button on the right of the menu, which opens the main menu: Menu on Xbox, Options on PlayStation.
    Start,
    /// The central button that opens the system overlay: Guide on Xbox, the PlayStation logo on PlayStation.
    Mode,

    // Sticks

    /// Pressing the left stick: L3 on Xbox and PlayStation. The stick position is read with [`GamepadAxis::LeftStickX`] and [`GamepadAxis::LeftStickY`].
    LeftThumb,
    /// Pressing the right stick: R3 on Xbox and PlayStation. The stick position is read with [`GamepadAxis::RightStickX`] and [`GamepadAxis::RightStickY`].
    RightThumb,

    // D-pad

    /// The up direction of the D-pad.
    DPadUp,
    /// The down direction of the D-pad.
    DPadDown,
    /// The left direction of the D-pad.
    DPadLeft,
    /// The right direction of the D-pad.
    DPadRight,

    /// A button the platform reports but that doesn't match any other variant.
    #[default]
    Unknown,
}

/// An axis of a gamepad, with a value in `[-1, 1]`.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GamepadAxis {
    LeftStickX,
    LeftStickY,
    LeftZ,
    RightStickX,
    RightStickY,
    RightZ,
    DPadX,
    DPadY,
    #[default]
    Unknown,
}

/// A button of a gamepad went down or up, in a [`GamepadEventKind::Button`].
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GamepadButtonEvent {
    pub button: GamepadButton,
    pub state: ButtonState,
    pub repeat: ButtonRepeat,
}

impl Has<ButtonRepeat> for GamepadButtonEvent {
    fn retrieve(&self) -> ButtonRepeat {
        self.repeat
    }
}

/// An axis of a gamepad moved, in a [`GamepadEventKind::Axis`].
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GamepadAxisEvent {
    pub axis: GamepadAxis,
    /// The value of the axis, in `[-1, 1]`.
    pub value: float,
}

/// A change of a gamepad, received as [`AppEventAction::Gamepad`].
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Debug, PartialEq)]
pub struct GamepadEvent {
    pub id: GamepadId,
    pub kind: GamepadEventKind,
}

/// What changed on a gamepad, in a [`GamepadEvent`].
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
#[derive(Clone, Debug, PartialEq)]
pub enum GamepadEventKind {
    Connected,
    Disconnected,
    /// A button went down or up.
    Button(GamepadButtonEvent),
    /// An axis moved.
    Axis(GamepadAxisEvent),
}



/// The state of one gamepad.
#[derive(Clone, Debug, Default, PartialEq)]
struct Gamepad {
    connected: bool,
    buttons: ButtonManager<GamepadButton>,
    axes: HashMap<GamepadAxis, float>,
}

/// The gamepads known during a frame. Disconnected gamepads are dropped at the end of the frame that released their buttons.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Gamepads {
    slots: HashMap<GamepadId, Gamepad>,
}

impl Gamepads {
    pub(crate) fn handle_event(&mut self, event: &GamepadEvent) {
        let id = event.id;
        match event.kind {
            GamepadEventKind::Connected => self.slots.entry(id).or_default().connected = true,
            GamepadEventKind::Disconnected => {
                if let Some(slot) = self.slots.get_mut(&id) {
                    slot.connected = false;
                    slot.buttons.release_all();
                    slot.axes.clear();
                }
            }
            GamepadEventKind::Button(GamepadButtonEvent { button, state, .. }) => {
                self.slots.entry(id).or_default().buttons.handle_event(button, state)
            }
            GamepadEventKind::Axis(GamepadAxisEvent { axis, value }) => {
                self.slots.entry(id).or_default().axes.insert(axis, value);
            }
        }
    }

    /// Starts the next frame.
    pub(crate) fn end_frame(&mut self) {
        for slot in self.slots.values_mut() {
            slot.buttons.end_frame();
        }
        self.slots.retain(|_, slot| slot.connected);
    }

    pub(crate) fn gamepads(&self) -> impl Iterator<Item = GamepadId> + '_ {
        self.slots.iter().filter(|(_, slot)| slot.connected).map(|(id, _)| *id)
    }

    pub(crate) fn axis(&self, id: GamepadId, axis: GamepadAxis) -> float {
        self.slots.get(&id).and_then(|slot| slot.axes.get(&axis)).copied().unwrap_or(0.)
    }
}

impl ButtonInput<GamepadButton> for Gamepads {
    fn button_state(&self, button: GamepadButton) -> ButtonState {
        self.slots.values().any(|slot| slot.buttons.is_down(button)).into()
    }
    fn old_button_state(&self, button: GamepadButton) -> ButtonState {
        self.slots.values().any(|slot| slot.buttons.was_down(button)).into()
    }
    /// Went down on a gamepad during the frame, while no gamepad was holding it.
    fn is_pressed(&self, button: GamepadButton) -> bool {
        !self.old_button_state(button).is_down() && self.slots.values().any(|slot| slot.buttons.is_pressed(button))
    }
    /// Went up on a gamepad during the frame, and no gamepad holds it now.
    fn is_released(&self, button: GamepadButton) -> bool {
        self.button_state(button).is_up() && self.slots.values().any(|slot| slot.buttons.is_released(button))
    }
}

impl ButtonInput<GamepadButton> for InputState {
    fn button_state(&self, button: GamepadButton) -> ButtonState {
        self.gamepad.button_state(button)
    }
    fn old_button_state(&self, button: GamepadButton) -> ButtonState {
        self.gamepad.old_button_state(button)
    }
    fn is_pressed(&self, button: GamepadButton) -> bool {
        self.gamepad.is_pressed(button)
    }
    fn is_released(&self, button: GamepadButton) -> bool {
        self.gamepad.is_released(button)
    }
}

impl InputState {
    /// The gamepads connected now.
    pub fn gamepads(&self) -> impl Iterator<Item = GamepadId> + '_ {
        self.gamepad.gamepads()
    }

    /// The value of an axis of a gamepad, in `[-1, 1]`. `0` until the axis moves.
    pub fn gamepad_axis(&self, id: GamepadId, axis: GamepadAxis) -> float {
        self.gamepad.axis(id, axis)
    }
}

// gilrs: native platforms only (no wasm backend).

#[cfg(all(feature = "engine_controller", not(target_arch = "wasm32")))]
pub(crate) struct InternalGamepads(gilrs::Gilrs);

#[cfg(all(feature = "engine_controller", not(target_arch = "wasm32")))]
impl InternalGamepads {
    /// `None` if gilrs can't start: the app runs without gamepads.
    pub(crate) fn new() -> Option<Self> {
        match gilrs::Gilrs::new() {
            Ok(gilrs) => Some(Self(gilrs)),
            Err(err) => {
                warn!("gamepads disabled, gilrs can't start: {err:?}");
                None
            }
        }
    }

    /// The events received since the last poll.
    pub(crate) fn poll(&mut self) -> Vec<GamepadEvent> {
        let mut events = Vec::new();
        while let Some(event) = self.0.next_event() {
            events.extend(GamepadEvent::from_gilrs(event));
        }
        events
    }
}

#[cfg(all(feature = "engine_controller", not(target_arch = "wasm32")))]
impl GamepadEvent {
    fn from_gilrs(event: gilrs::Event) -> Option<Self> {
        let id = GamepadId::from(event.id);
        let kind = match event.event {
            gilrs::EventType::Connected => GamepadEventKind::Connected,
            gilrs::EventType::Disconnected => GamepadEventKind::Disconnected,
            gilrs::EventType::ButtonPressed(button, _) => GamepadEventKind::Button(GamepadButtonEvent {
                button: button.into(),
                state: ButtonState::Down,
                repeat: ButtonRepeat::NotRepeated,
            }),
            gilrs::EventType::ButtonReleased(button, _) => GamepadEventKind::Button(GamepadButtonEvent {
                button: button.into(),
                state: ButtonState::Up,
                repeat: ButtonRepeat::NotRepeated,
            }),
            gilrs::EventType::AxisChanged(axis, value, _) => {
                GamepadEventKind::Axis(GamepadAxisEvent { axis: axis.into(), value: value as float })
            }
            // Analog button values and force feedback are not used: the axes and the press/release are enough.
            _ => return None,
        };
        Some(Self { id, kind })
    }
}

#[cfg(all(feature = "engine_controller", not(target_arch = "wasm32")))]
impl From<gilrs::GamepadId> for GamepadId {
    fn from(id: gilrs::GamepadId) -> Self {
        Self(usize::from(id))
    }
}

#[cfg(all(feature = "engine_controller", not(target_arch = "wasm32")))]
impl From<gilrs::Button> for GamepadButton {
    fn from(button: gilrs::Button) -> Self {
        use gilrs::Button as B;
        match button {
            B::South => Self::South,
            B::East => Self::East,
            B::North => Self::North,
            B::West => Self::West,
            B::C => Self::C,
            B::Z => Self::Z,
            B::LeftTrigger => Self::LeftTrigger,
            B::LeftTrigger2 => Self::LeftTrigger2,
            B::RightTrigger => Self::RightTrigger,
            B::RightTrigger2 => Self::RightTrigger2,
            B::Select => Self::Select,
            B::Start => Self::Start,
            B::Mode => Self::Mode,
            B::LeftThumb => Self::LeftThumb,
            B::RightThumb => Self::RightThumb,
            B::DPadUp => Self::DPadUp,
            B::DPadDown => Self::DPadDown,
            B::DPadLeft => Self::DPadLeft,
            B::DPadRight => Self::DPadRight,
            B::Unknown => Self::Unknown,
        }
    }
}

#[cfg(all(feature = "engine_controller", not(target_arch = "wasm32")))]
impl From<gilrs::Axis> for GamepadAxis {
    fn from(axis: gilrs::Axis) -> Self {
        use gilrs::Axis as A;
        match axis {
            A::LeftStickX => Self::LeftStickX,
            A::LeftStickY => Self::LeftStickY,
            A::LeftZ => Self::LeftZ,
            A::RightStickX => Self::RightStickX,
            A::RightStickY => Self::RightStickY,
            A::RightZ => Self::RightZ,
            A::DPadX => Self::DPadX,
            A::DPadY => Self::DPadY,
            A::Unknown => Self::Unknown,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: usize) -> GamepadId {
        GamepadId(n)
    }
    fn connect(id: GamepadId) -> AppEventAction {
        AppEventAction::Gamepad(GamepadEvent { id, kind: GamepadEventKind::Connected })
    }
    fn button(id: GamepadId, button: GamepadButton, state: ButtonState) -> AppEventAction {
        AppEventAction::Gamepad(GamepadEvent {
            id,
            kind: GamepadEventKind::Button(GamepadButtonEvent { button, state, repeat: ButtonRepeat::NotRepeated }),
        })
    }
    fn axis(id: GamepadId, axis: GamepadAxis, value: float) -> AppEventAction {
        AppEventAction::Gamepad(GamepadEvent { id, kind: GamepadEventKind::Axis(GamepadAxisEvent { axis, value }) })
    }

    #[test]
    fn a_button_is_down_while_it_is_held_on_any_gamepad() {
        let mut input = InputState::default();
        input.handle_event(&connect(id(0)));
        input.handle_event(&connect(id(1)));
        input.handle_event(&button(id(0), GamepadButton::South, ButtonState::Down));
        input.handle_event(&button(id(1), GamepadButton::South, ButtonState::Down));
        assert!(input.is_pressed(GamepadButton::South) && input.is_down(GamepadButton::South));

        input.end_frame();
        // Released on the first gamepad only: the second one still holds it.
        input.handle_event(&button(id(0), GamepadButton::South, ButtonState::Up));
        assert!(input.is_down(GamepadButton::South) && !input.is_released(GamepadButton::South));

        input.handle_event(&button(id(1), GamepadButton::South, ButtonState::Up));
        assert!(input.is_released(GamepadButton::South) && input.is_up(GamepadButton::South));
    }

    #[test]
    fn disconnecting_releases_the_buttons_and_forgets_the_gamepad() {
        let mut input = InputState::default();
        input.handle_event(&connect(id(0)));
        input.handle_event(&button(id(0), GamepadButton::Start, ButtonState::Down));
        input.handle_event(&axis(id(0), GamepadAxis::LeftStickX, 0.5));
        input.end_frame();

        input.handle_event(&AppEventAction::Gamepad(GamepadEvent { id: id(0), kind: GamepadEventKind::Disconnected }));
        assert!(input.is_released(GamepadButton::Start) && input.is_up(GamepadButton::Start));
        assert_eq!(input.gamepads().count(), 0);

        input.end_frame();
        assert!(!input.is_released(GamepadButton::Start));
        assert_eq!(input.gamepad_axis(id(0), GamepadAxis::LeftStickX), 0.);
    }

    #[test]
    fn axes_are_read_per_gamepad() {
        let mut input = InputState::default();
        input.handle_event(&connect(id(0)));
        input.handle_event(&connect(id(1)));
        input.handle_event(&axis(id(1), GamepadAxis::RightStickY, -0.25));
        assert_eq!(input.gamepad_axis(id(1), GamepadAxis::RightStickY), -0.25);
        assert_eq!(input.gamepad_axis(id(0), GamepadAxis::RightStickY), 0.);
        assert_eq!(input.gamepads().count(), 2);
    }
}

//! Reads the gamepads with gilrs: on the web, it reads the Gamepad API of the browser.
use super::*;

pub(crate) struct InternalGamepads(gilrs::Gilrs);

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

    /// Appends the events received since the last poll to `events`. It isn't cleared first.
    pub(crate) fn poll_in(&mut self, events: &mut Vec<GamepadEvent>) {
        while let Some(event) = self.0.next_event() {
            events.extend(gamepad_event(event));
        }
    }
}

/// The event of `hexga_app_event` for an event of gilrs. `None` for what isn't used.
fn gamepad_event(event: gilrs::Event) -> Option<GamepadEvent> {
    let id = GamepadID::from(event.id);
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
        gilrs::EventType::AxisChanged(axis, value, _) => GamepadEventKind::Axis(GamepadAxisEvent { axis: axis.into(), value: value as float }),
        // Analog button values and force feedback are not used: the axes and the press/release are enough.
        _ => return None,
    };
    Some(GamepadEvent { id, kind })
}

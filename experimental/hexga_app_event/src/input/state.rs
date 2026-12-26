use super::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::InputState;
}
pub mod traits {}

/// The keyboard, the mouse, the touches and the gamepads during a frame, built from the app events.
///
/// Give it every event with [`Self::handle_event`], and call [`Self::end_frame`] once the frame is done.
/// Read it with [`ButtonInput`] (for [`KeyCode`] and [`MouseButton`]) and [`MouseInput`].
#[derive(Clone, PartialEq, Debug, Default)]
#[non_exhaustive]
pub struct InputState {
    pub keyboard: Keyboard,
    pub mouse: Mouse,
    pub touchs: Touchs,
    /// What the fingers did during the frame: how much they scrolled, zoomed and rotated.
    pub gestures: Gestures,
    #[cfg(feature = "gamepad")]
    pub gamepads: Gamepads,
}

impl InputState {
    pub fn keyboard(&self) -> &Keyboard {
        &self.keyboard
    }
    pub fn keyboard_mut(&mut self) -> &mut Keyboard {
        &mut self.keyboard
    }
    pub fn mouse(&self) -> &Mouse {
        &self.mouse
    }
    pub fn mouse_mut(&mut self) -> &mut Mouse {
        &mut self.mouse
    }

}

/// Starts the next frame of every device.
impl EndFrame for InputState {
    fn end_frame(&mut self) {
        self.keyboard.end_frame();
        self.mouse.end_frame();
        self.touchs.end_frame();
        self.gestures.end_frame();
        #[cfg(feature = "gamepad")]
        self.gamepads.end_frame();
    }
}

/// Routes each event to the keyboard, the mouse or the gamepads. Other events are given back.
impl<'a> EventHandler<&'a AppEventAction> for InputState {
    type Error = ();
    fn handle_event(&mut self, event: &'a AppEventAction) -> EventResult<&'a AppEventAction, Self::Error> {
        match event {
            AppEventAction::Mouse(mouse) => {
                // The mouse is also a touch.
                let _ = self.touchs.handle_event(mouse);
                self.mouse.handle_event(mouse).map(|_| None)
            }
            AppEventAction::Key(key) => self.keyboard.handle_event(key).map(|_| None),
            AppEventAction::Touch(touch) => self.touchs.handle_event(touch).map(|_| None),
            AppEventAction::Gesture(gesture) => self.gestures.handle_event(gesture).map(|_| None),
            #[cfg(feature = "gamepad")]
            AppEventAction::Gamepad(event) => self.gamepads.handle_event(event).map(|_| None),
            // The release events won't be received.
            AppEventAction::Window(WindowEvent::Focus(false)) => {
                self.keyboard.release_all();
                self.mouse.release_all();
                self.touchs.release_all();
                self.gestures.release_all();
                #[cfg(feature = "gamepad")]
                self.gamepads.release_all();
                Ok(Some(event))
            }
            _ => Ok(Some(event)),
        }
    }
}

/// Forgets the presses, releases and axis values. Keeps which gamepads are connected, and where the mouse is.
impl Clear for InputState {
    fn clear(&mut self) {
        self.keyboard.clear();
        self.mouse.clear();
        self.touchs.clear();
        self.gestures.clear();
        #[cfg(feature = "gamepad")]
        self.gamepads.clear();
    }
}

impl ButtonInput<KeyCode> for InputState {
    fn button_state(&self, code: KeyCode) -> ButtonState {
        self.keyboard.button_state(code)
    }
    fn old_button_state(&self, code: KeyCode) -> ButtonState {
        self.keyboard.old_button_state(code)
    }
    fn is_pressed(&self, code: KeyCode) -> bool {
        self.keyboard.is_pressed(code)
    }
    fn is_released(&self, code: KeyCode) -> bool {
        self.keyboard.is_released(code)
    }
}

impl ButtonInput<MouseButton> for InputState {
    fn button_state(&self, button: MouseButton) -> ButtonState {
        self.mouse.button_state(button)
    }
    fn old_button_state(&self, button: MouseButton) -> ButtonState {
        self.mouse.old_button_state(button)
    }
    fn is_pressed(&self, button: MouseButton) -> bool {
        self.mouse.is_pressed(button)
    }
    fn is_released(&self, button: MouseButton) -> bool {
        self.mouse.is_released(button)
    }
}

impl MouseInput for InputState {
    fn mouse_pos(&self) -> Vec2 {
        self.mouse.mouse_pos()
    }
    fn mouse_old_pos(&self) -> Vec2 {
        self.mouse.mouse_old_pos()
    }
    fn mouse_delta(&self) -> Vec2 {
        self.mouse.mouse_delta()
    }
    fn mouse_wheel(&self) -> Vec2 {
        self.mouse.mouse_wheel()
    }
    fn is_mouse_inside(&self) -> bool {
        self.mouse.is_mouse_inside()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(code: KeyCode, state: KeyState, repeat: KeyRepeat) -> AppEventAction {
        AppEventAction::Key(KeyEvent {
            code,
            state,
            modifiers: KeyModifiersFlags::EMPTY,
            repeat,
            key: Key::Unknow(KeyNative::Unknow),
            location: KeyLocation::Unknow,
            text: None,
        })
    }
    fn down(code: KeyCode) -> AppEventAction {
        key(code, KeyState::Down, KeyRepeat::NotRepeated)
    }
    fn up(code: KeyCode) -> AppEventAction {
        key(code, KeyState::Up, KeyRepeat::NotRepeated)
    }

    #[test]
    fn a_key_is_pressed_during_one_frame_and_down_until_released() {
        let mut input = InputState::default();
        input.handle_event(&down(KeyCode::Space));
        assert!(input.is_pressed(KeyCode::Space) && input.is_down(KeyCode::Space) && input.was_up(KeyCode::Space));

        input.end_frame();
        assert!(!input.is_pressed(KeyCode::Space) && input.is_down(KeyCode::Space) && input.was_down(KeyCode::Space));

        input.handle_event(&up(KeyCode::Space));
        assert!(input.is_released(KeyCode::Space) && input.is_up(KeyCode::Space));
        input.end_frame();
        assert!(!input.is_released(KeyCode::Space) && input.was_up(KeyCode::Space));
    }

    #[test]
    fn a_set_of_buttons_is_down_when_one_of_them_is() {
        let mut input = InputState::default();
        let shoot = MouseButton::Left | KeyCode::Space | KeyCode::Enter | KeyCode::Space;
        assert_eq!(shoot.len(), 3);
        assert!(input.is_up(&shoot) && !input.is_pressed(&shoot));

        input.handle_event(&down(KeyCode::Enter));
        assert!(input.is_down(&shoot) && input.is_pressed(&shoot) && input.was_up(&shoot));

        input.end_frame();
        input.handle_event(&up(KeyCode::Enter));
        assert!(input.is_released(&shoot) && input.is_up(&shoot) && input.was_down(shoot));
    }

    #[cfg(feature = "gamepad")]
    #[test]
    fn gamepad_buttons_mix_with_the_other_buttons() {
        let input = InputState::default();
        assert!(input.is_up(GamepadButton::South | GamepadButton::East));
        assert_eq!((GamepadButton::South | GamepadButton::East | KeyCode::Space).len(), 3);
        assert_eq!((KeyCode::Space | GamepadButton::South | MouseButton::Left).len(), 3);
        assert_eq!((GamepadButton::South | MouseButton::Left | GamepadButton::East).len(), 3);
    }

    #[test]
    fn a_tap_inside_a_frame_is_still_pressed_and_released() {
        let mut input = InputState::default();
        input.handle_event(&down(KeyCode::Escape));
        input.handle_event(&up(KeyCode::Escape));
        assert!(input.is_pressed(KeyCode::Escape) && input.is_released(KeyCode::Escape) && input.is_up(KeyCode::Escape));
    }

    #[test]
    fn auto_repeat_is_only_a_press_for_the_repeated_keys() {
        let mut input = InputState::default();
        input.handle_event(&down(KeyCode::Space));
        input.end_frame();
        input.handle_event(&key(KeyCode::Space, KeyState::Down, KeyRepeat::Repeated));
        assert!(!input.is_pressed(KeyCode::Space));
        assert!(input.keyboard().keys_repeated().is_pressed(KeyCode::Space));
    }

    #[test]
    fn losing_the_focus_releases_everything() {
        let mut input = InputState::default();
        input.handle_event(&down(KeyCode::Space));
        input.handle_event(&AppEventAction::Mouse(MouseEvent::Click(MouseClick { button: MouseButton::Left, state: ButtonState::Down, repeat: ButtonRepeat::NotRepeated })));
        input.end_frame();
        input.handle_event(&AppEventAction::Window(WindowEvent::Focus(false)));
        assert!(input.is_released(KeyCode::Space) && input.is_up(KeyCode::Space));
        assert!(input.is_released(MouseButton::Left) && input.is_up(MouseButton::Left));
        assert!(input.touchs.get(0).is_none());
    }

    #[test]
    fn touches_are_read_during_a_frame() {
        let mut input = InputState::default();
        let touch = |phase, id: u64, x| AppEventAction::Touch(TouchEvent { phase, pos: vec2(x, 0.), id: TouchID::from(id) });
        input.handle_event(&touch(TouchPhase::Begin, 1, 1.));
        input.handle_event(&touch(TouchPhase::Begin, 2, 2.));
        assert_eq!(input.touchs.len(), 2);
        assert_eq!(input.touchs.pressed().count(), 2);

        input.end_frame();
        input.handle_event(&touch(TouchPhase::End, 1, 3.));
        assert_eq!(input.touchs.len(), 1);
        assert_eq!(input.touchs.released().count(), 1);

        input.end_frame();
        assert_eq!(input.touchs.released().count(), 0);
    }

    #[test]
    fn mouse_moves_and_scrolls_during_a_frame() {
        let mut input = InputState::default();
        input.handle_event(&AppEventAction::Mouse(MouseEvent::Move(vec2(10., 20.))));
        input.end_frame();
        input.handle_event(&AppEventAction::Mouse(MouseEvent::Move(vec2(15., 18.))));
        let wheel = |y| AppEventAction::Mouse(MouseEvent::Wheel(MouseWheel { delta: vec2(0., y), phase: TouchPhase::Move }));
        input.handle_event(&wheel(1.));
        input.handle_event(&wheel(2.));
        assert_eq!(input.mouse_pos(), vec2(15., 18.));
        assert_eq!(input.mouse_old_pos(), vec2(10., 20.));
        assert_eq!(input.mouse_delta(), vec2(5., -2.));
        assert_eq!(input.mouse_wheel(), vec2(0., 3.));

        input.end_frame();
        assert_eq!(input.mouse_delta(), vec2(0., 0.));
        assert_eq!(input.mouse_wheel(), vec2(0., 0.));
    }
}

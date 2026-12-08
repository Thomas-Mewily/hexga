use super::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::InputState;
}
pub mod traits {}

/// The keyboard and the mouse during a frame, built from the app events.
///
/// Give it every event with [`Self::handle_event`], and call [`Self::end_frame`] once the frame is done.
/// Read it with [`ButtonInput`] (for [`KeyCode`] and [`MouseButton`]) and [`MouseInput`].
#[derive(Clone, PartialEq, Debug, Default)]
pub struct InputState {
    pub(crate) keyboard: Keyboard,
    pub(crate) mouse: Mouse,
    #[cfg(feature = "engine_controller")]
    pub(crate) gamepad: Gamepads,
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

    pub fn handle_event(&mut self, event: &AppEventAction) {
        match event {
            AppEventAction::Key(key) => self.keyboard.handle_event(key),
            AppEventAction::MouseMove(pos) => self.mouse.handle_move(*pos),
            AppEventAction::MouseFocus(inside) => self.mouse.handle_focus(*inside),
            AppEventAction::MouseWheel(wheel) => self.mouse.handle_wheel(wheel),
            AppEventAction::MouseClick(click) => self.mouse.handle_click(*click),
            #[cfg(feature = "engine_controller")]
            AppEventAction::Gamepad(event) => self.gamepad.handle_event(event),
            // The release events won't be received.
            AppEventAction::WindowFocus(false) => {
                self.keyboard.release_all();
                self.mouse.buttons.release_all();
            }
            _ => {}
        }
    }

    /// Starts the next frame: the current state becomes the previous one, nothing is pressed or released yet.
    pub fn end_frame(&mut self) {
        self.keyboard.end_frame();
        self.mouse.end_frame();
        #[cfg(feature = "engine_controller")]
        self.gamepad.end_frame();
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
        input.handle_event(&AppEventAction::MouseClick(MouseClick { button: MouseButton::Left, state: ButtonState::Down, repeat: ButtonRepeat::NotRepeated }));
        input.end_frame();
        input.handle_event(&AppEventAction::WindowFocus(false));
        assert!(input.is_released(KeyCode::Space) && input.is_up(KeyCode::Space));
        assert!(input.is_released(MouseButton::Left) && input.is_up(MouseButton::Left));
    }

    #[test]
    fn mouse_moves_and_scrolls_during_a_frame() {
        let mut input = InputState::default();
        input.handle_event(&AppEventAction::MouseMove(vec2(10., 20.)));
        input.end_frame();
        input.handle_event(&AppEventAction::MouseMove(vec2(15., 18.)));
        let wheel = |y| AppEventAction::MouseWheel(MouseWheel { delta: vec2(0., y), phase: TouchPhase::Move });
        input.handle_event(&wheel(1.));
        input.handle_event(&wheel(2.));
        assert_eq!(input.mouse_pos(), vec2(15., 18.));
        assert_eq!(input.mouse_delta(), vec2(5., -2.));
        assert_eq!(input.mouse_wheel(), vec2(0., 3.));

        input.end_frame();
        assert_eq!(input.mouse_delta(), vec2(0., 0.));
        assert_eq!(input.mouse_wheel(), vec2(0., 0.));
    }
}

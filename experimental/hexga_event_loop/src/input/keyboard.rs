use super::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::Keyboard;
}
pub mod traits {}

/// The state of the keyboard during a frame. Read it with [`ButtonInput<KeyCode>`].
#[derive(Clone, PartialEq, Debug)]
pub struct Keyboard {
    pub(crate) key: KeyCodeManager,
    /// Also counts each auto repeated event of a held key as a press (ex: to move in a text field).
    pub(crate) key_repeated: KeyCodeManager,
}

impl Default for Keyboard {
    fn default() -> Self {
        Self {
            key: KeyCodeManager::new(ButtonRepeat::NotRepeated),
            key_repeated: KeyCodeManager::new(ButtonRepeat::Repeated),
        }
    }
}

impl Keyboard {

    pub fn keys(&self) -> &KeyCodeManager {
        &self.key
    }
    pub fn keys_mut(&mut self) -> &mut KeyCodeManager {
        &mut self.key
    }

    /// Like [`Self::keys`], but each auto repeated event of a held key is also a press.
    pub fn keys_repeated(&self) -> &KeyCodeManager {
        &self.key_repeated
    }
    pub fn keys_repeated_mut(&mut self) -> &mut KeyCodeManager {
        &mut self.key_repeated
    }

    pub fn key_manager(&self, repeat: ButtonRepeat) -> &KeyCodeManager {
        if repeat.is_repeated() {
            &self.key_repeated
        } else {
            &self.key
        }
    }
    pub fn key_manager_mut(&mut self, repeat: ButtonRepeat) -> &mut KeyCodeManager {
        if repeat.is_repeated() {
            &mut self.key_repeated
        } else {
            &mut self.key
        }
    }
}

impl<'a> EventHandler<&'a KeyEvent> for Keyboard {
    type Error = ();
    fn handle_event(&mut self, ev: &'a KeyEvent) -> EventResult<&'a KeyEvent, Self::Error> {
        let button = ButtonEvent { button: ev.code, state: ev.state, repeat: ev.repeat };
        if ev.repeat.is_not_repeated() {
            let _ = self.key.handle_event(&button);
        }
        let _ = self.key_repeated.handle_event(&button);
        Ok(None)
    }
}

impl ButtonReleaseAll for Keyboard {
    fn release_all(&mut self) {
        self.key.release_all();
        self.key_repeated.release_all();
    }
}

/// Starts the next frame of every key.
impl EndFrame for Keyboard {
    fn end_frame(&mut self) {
        self.key.end_frame();
        self.key_repeated.end_frame();
    }
}

/// Forgets the presses, releases and down states of every key.
impl Clear for Keyboard {
    fn clear(&mut self) {
        self.key.clear();
        self.key_repeated.clear();
    }
}

impl ButtonInput<KeyCode> for Keyboard {
    fn button_state(&self, code: KeyCode) -> ButtonState {
        self.key.button_state(code)
    }
    fn old_button_state(&self, code: KeyCode) -> ButtonState {
        self.key.old_button_state(code)
    }
    fn is_pressed(&self, code: KeyCode) -> bool {
        self.key.is_pressed(code)
    }
    fn is_released(&self, code: KeyCode) -> bool {
        self.key.is_released(code)
    }
}

impl<Ctx> EvolutionWithContext<ButtonState, Ctx> for KeyCode
where
    Ctx: HasMut<Keyboard>,
{
    fn value(&self, ctx: &mut Ctx) -> ButtonState {
        ctx.retrive_mut().keys().button_state(*self)
    }

    fn old_value(&self, ctx: &mut Ctx) -> ButtonState {
        ctx.retrive_mut().keys().old_button_state(*self)
    }
}
/*
impl KeyCode
{
    pub fn evolution(&self) -> KeyEvolution
    {
        KeyBinding::from(*self).evolution()
    }
}
impl IEvolution<ButtonState> for KeyCode
{
    fn value(&self) -> ButtonState { self.evolution().value() }
    fn old_value(&self) -> ButtonState { self.evolution().old_value()  }
    fn evolution(&self) -> Evolution<ButtonState> { self.evolution() }
}
    */

/*
impl IUsedFlag for KeyCode
{
    fn is_used(&self) -> bool { KeyBinding::from(*self).is_used() }
    fn set_used(&mut self, used: bool) -> &mut Self { KeyBinding::from(*self).set_used(used); self }
}
    */

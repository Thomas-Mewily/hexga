use super::*;
use std::hash::Hash;

/// A button (mouse button, gamepad button...) went down or up.
///
/// `repeat` is only set by devices that report key-style auto repeat. Otherwise it is [`ButtonRepeat::NotRepeated`].
/// See [`MouseClick`] and [`GamepadButtonEvent`].
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct ButtonEvent<B> {
    pub button: B,
    pub state: ButtonState,
    pub repeat: ButtonRepeat,
}
impl<B> Has<ButtonState> for ButtonEvent<B> {
    fn retrieve(&self) -> ButtonState {
        self.state
    }
}
impl<B> Has<ButtonRepeat> for ButtonEvent<B> {
    fn retrieve(&self) -> ButtonRepeat {
        self.repeat
    }
}

/// The state of a set of buttons (keys, mouse buttons...) during a frame:
/// the ones down now and at the end of the previous frame, the ones pressed or released during the frame.
///
/// Read it with [`ButtonInput`]. [`Self::end_frame`] starts the next frame.
#[derive(Clone, Debug)]
pub struct ButtonManager<B> {
    /// When repeated, each auto repeated event of a held button also counts as a press.
    pub(crate) repeat: ButtonRepeat,
    pub(crate) down: HashSet<B>,
    pub(crate) old_down: HashSet<B>,
    pub(crate) pressed: HashSet<B>,
    pub(crate) released: HashSet<B>,
}

pub type KeyCodeManager = ButtonManager<KeyCode>;
pub type MouseButtonManager = ButtonManager<MouseButton>;

impl<B> PartialEq for ButtonManager<B>
where
    B: Eq + Hash,
{
    fn eq(&self, other: &Self) -> bool {
        self.repeat == other.repeat && self.down == other.down && self.old_down == other.old_down && self.pressed == other.pressed && self.released == other.released
    }
}

impl<B> Default for ButtonManager<B> {
    fn default() -> Self {
        Self::new(ButtonRepeat::NotRepeated)
    }
}

impl<B> ButtonManager<B> {
    pub fn new(repeat: ButtonRepeat) -> Self {
        Self {
            repeat,
            down: ___(),
            old_down: ___(),
            pressed: ___(),
            released: ___(),
        }
    }
}

impl<B> ButtonManager<B>
where
    B: Copy + Eq + Hash,
{
    pub fn handle_event(&mut self, button: B, state: ButtonState) {
        match state {
            ButtonState::Up => {
                if self.down.remove(&button) {
                    self.released.insert(button);
                }
            }
            ButtonState::Down => {
                if self.repeat.is_repeated() || !self.down.contains(&button) {
                    self.pressed.insert(button);
                }
                self.down.insert(button);
            }
        }
    }

    /// Starts the next frame: the current state becomes the previous one, and nothing is pressed or released yet.
    pub fn end_frame(&mut self) {
        self.old_down.clone_from(&self.down);
        self.pressed.clear();
        self.released.clear();
    }

    /// Releases every button, ex: when the window loses the focus (it won't receive the release events).
    pub fn release_all(&mut self) {
        self.released.extend(self.down.drain());
    }

    /// Pressed during the frame.
    pub fn pressed(&self) -> impl Iterator<Item = B> + '_ {
        self.pressed.iter().copied()
    }
    /// Released during the frame.
    pub fn released(&self) -> impl Iterator<Item = B> + '_ {
        self.released.iter().copied()
    }
    pub fn down(&self) -> impl Iterator<Item = B> + '_ {
        self.down.iter().copied()
    }

    pub fn evolution(&self, button: B) -> ButtonEvolution {
        PreviousValue::new(self.button_state(button), self.old_button_state(button))
    }
}

impl<B> ButtonInput<B> for ButtonManager<B>
where
    B: Copy + Eq + Hash,
{
    fn button_state(&self, button: B) -> ButtonState {
        self.down.contains(&button).into()
    }
    fn old_button_state(&self, button: B) -> ButtonState {
        self.old_down.contains(&button).into()
    }
    fn is_pressed(&self, button: B) -> bool {
        self.pressed.contains(&button)
    }
    fn is_released(&self, button: B) -> bool {
        self.released.contains(&button)
    }
}

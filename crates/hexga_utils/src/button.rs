use super::*;
use std::{collections::HashSet, mem};
use std::hash::Hash;
use std::marker::PhantomData;
use hexga_event::{EventHandler, EventResult};

pub mod prelude {
    pub use super::traits::*;
    pub use super::{ButtonAction, ButtonEvent, ButtonEvolution, ButtonManager, ButtonRepeat, ButtonState, ButtonStateEvolution, ButtonToggle};
}
pub mod traits {
    pub use super::{ButtonActionInput, ButtonEvolutionExt, ButtonInput, ButtonReleaseAll, ButtonRepeatExt, ButtonSet, ButtonStateExt, ButtonToggleExt, EndFrame, FrameChanges};
}

pub type ButtonEvolution = PreviousValue<ButtonState>;

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub enum ButtonToggle {
    /// False
    #[default]
    Hold,
    /// True
    Toggle,
}
pub trait ButtonToggleExt: Has<ButtonToggle> {
    fn is_hold(&self) -> bool {
        self.retrieve().is_hold()
    }
    fn is_toggle(&self) -> bool {
        self.retrieve().is_toggle()
    }
}
impl<T> ButtonToggleExt for T where T: Has<ButtonToggle> {}

impl ButtonToggle {
    pub const fn is_hold(self) -> bool {
        matches!(self, Self::Hold)
    }
    pub const fn is_toggle(self) -> bool {
        matches!(self, Self::Toggle)
    }
}
impl From<bool> for ButtonToggle {
    fn from(value: bool) -> Self {
        if value { Self::Toggle } else { Self::Hold }
    }
}
impl From<ButtonToggle> for bool {
    fn from(value: ButtonToggle) -> Self {
        value.is_toggle()
    }
}

/// Describes the state of a button.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub enum ButtonState {
    /// True
    #[default]
    Down,
    /// False
    Up,
}
pub trait ButtonStateExt: Has<ButtonState> {
    fn is_up(&self) -> bool {
        self.retrieve().is_up()
    }
    fn is_down(&self) -> bool {
        self.retrieve().is_down()
    }
}
impl<T> ButtonStateExt for T where T: Has<ButtonState> {}

impl ButtonState {
    pub const fn is_up(self) -> bool {
        matches!(self, ButtonState::Up)
    }
    pub const fn is_down(self) -> bool {
        matches!(self, ButtonState::Down)
    }
}
impl From<bool> for ButtonState {
    fn from(value: bool) -> Self {
        if value { Self::Down } else { Self::Up }
    }
}
impl From<ButtonState> for bool {
    fn from(value: ButtonState) -> Self {
        value.is_down()
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum ButtonRepeat {
    #[default]
    NotRepeated,
    Repeated,
}
pub trait ButtonRepeatExt: Has<ButtonRepeat> {
    fn is_repeated(&self) -> bool {
        self.retrieve().is_repeated()
    }
    fn is_not_repeated(&self) -> bool {
        self.retrieve().is_not_repeated()
    }
}
impl<T> ButtonRepeatExt for T where T: Has<ButtonRepeat> {}

impl ButtonRepeat {
    pub const fn is_repeated(self) -> bool {
        matches!(self, ButtonRepeat::Repeated)
    }
    pub const fn is_not_repeated(self) -> bool {
        matches!(self, ButtonRepeat::NotRepeated)
    }
}
impl From<bool> for ButtonRepeat {
    fn from(value: bool) -> Self {
        if value { Self::Repeated } else { Self::NotRepeated }
    }
}
impl From<ButtonRepeat> for bool {
    fn from(value: ButtonRepeat) -> Self {
        value.is_repeated()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum ButtonStateEvolution {
    Down,
    Up,
    /// Can be use for toggle
    Pressed,
    /// Can be use for toggle
    Released,
}
impl From<ButtonState> for ButtonStateEvolution {
    fn from(value: ButtonState) -> Self {
        match value {
            ButtonState::Down => Self::Down,
            ButtonState::Up => Self::Up,
        }
    }
}
impl Evolution<ButtonState> for ButtonStateEvolution {
    fn value(&self) -> ButtonState {
        matches!(self, Self::Down | Self::Pressed).into()
    }
    fn old_value(&self) -> ButtonState {
        matches!(self, Self::Down | Self::Released).into()
    }
}

pub trait ButtonEvolutionExt: Evolution<ButtonState> {
    fn is_down(&self) -> bool;
    fn was_down(&self) -> bool;

    fn is_up(&self) -> bool {
        !self.is_down()
    }
    fn was_up(&self) -> bool {
        !self.was_down()
    }

    /// Pull up, `false` to `true`, `0` to `1`,
    fn is_pressed(&self) -> bool {
        self.is_down() && (!self.was_down())
    }
    /// Pull down, `true` to `false`, `1` to `0`
    fn is_released(&self) -> bool {
        self.was_down() && (!self.is_down())
    }

    fn is_toggled(&self) -> bool {
        self.is_down() != self.was_down()
    }
    fn is_constant(&self) -> bool {
        self.is_down() == self.was_down()
    }

    fn is_hold(&self) -> bool {
        self.is_constant() && self.is_down()
    }

    fn evolution(&self) -> ButtonStateEvolution {
        match (self.is_down(), self.was_down()) {
            (true, true) => ButtonStateEvolution::Down,
            (true, false) => ButtonStateEvolution::Pressed,
            (false, true) => ButtonStateEvolution::Released,
            (false, false) => ButtonStateEvolution::Up,
        }
    }
}

impl<T> ButtonEvolutionExt for T
where
    T: Evolution<ButtonState>,
{
    fn is_down(&self) -> bool {
        self.value().is_down()
    }
    fn was_down(&self) -> bool {
        self.old_value().is_down()
    }
}

/// Gives the evolution of a button (key, mouse button...) to evaluate a [`ButtonAction`].
pub trait ButtonActionInput<B> {
    /// `repeat`: when repeated, each auto repeated event of a held button also counts as a press.
    fn button_evolution(&self, button: B, repeat: ButtonRepeat) -> ButtonEvolution;
}

/// A button (key, mouse button...) in a given state.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub struct ButtonAction<B> {
    pub button: B,
    pub repeat: ButtonRepeat,
    pub state: ButtonState,
    pub toggle: ButtonToggle,
}
impl<B> ButtonAction<B> {
    /// Requested while the button is down.
    pub const fn new(button: B) -> Self {
        Self {
            button,
            repeat: ButtonRepeat::NotRepeated,
            state: ButtonState::Down,
            toggle: ButtonToggle::Hold,
        }
    }
    pub fn with_button(mut self, button: B) -> Self {
        self.button = button;
        self
    }
    pub const fn with_repeat(mut self, repeat: ButtonRepeat) -> Self {
        self.repeat = repeat;
        self
    }
    pub const fn with_state(mut self, state: ButtonState) -> Self {
        self.state = state;
        self
    }
    pub const fn with_toggle(mut self, toggle: ButtonToggle) -> Self {
        self.toggle = toggle;
        self
    }
}
impl<B> From<B> for ButtonAction<B> {
    fn from(button: B) -> Self {
        Self::new(button)
    }
}
impl<B> Has<ButtonState> for ButtonAction<B> {
    fn retrieve(&self) -> ButtonState {
        self.state
    }
}
impl<B> Has<ButtonRepeat> for ButtonAction<B> {
    fn retrieve(&self) -> ButtonRepeat {
        self.repeat
    }
}
impl<B> Has<ButtonToggle> for ButtonAction<B> {
    fn retrieve(&self) -> ButtonToggle {
        self.toggle
    }
}
impl<B: Copy, Ctx: ButtonActionInput<B> + ?Sized> Requestable<Ctx> for ButtonAction<B> {
    type Item = Self;

    fn requested_by_in(&self, ctx: &Ctx) -> Option<&Self::Item> {
        self.is_requested_in(ctx).then_some(self)
    }

    fn is_requested_in(&self, ctx: &Ctx) -> bool {
        let evo = ctx.button_evolution(self.button, self.repeat);
        let hold = evo.value() == self.state;
        match self.toggle {
            ButtonToggle::Hold => hold,
            ButtonToggle::Toggle => hold && evo.value() != evo.old_value(),
        }
    }
}

/// A button (mouse button, gamepad button...) went down or up.
///
/// `repeat` is only set by devices that report key-style auto repeat. Otherwise it is [`ButtonRepeat::NotRepeated`].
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

/// What changed during the frame, for a set of items (buttons, fingers...): the ones down now, and the ones that went down or up during the frame.
pub trait FrameChanges {
    /// What the set holds: a button, a finger...
    type Item;
    /// Down now.
    fn down(&self) -> impl Iterator<Item = Self::Item> + '_;
    /// Went down during the frame.
    fn pressed(&self) -> impl Iterator<Item = Self::Item> + '_;
    /// Went up during the frame.
    fn released(&self) -> impl Iterator<Item = Self::Item> + '_;
}

/// Releases every button, ex: when the window loses the focus (it won't receive the release events).
pub trait ButtonReleaseAll {
    fn release_all(&mut self);
}

/// Starts the next frame of an input state: the current state becomes the previous one, and nothing is pressed or released yet.
pub trait EndFrame {
    fn end_frame(&mut self);
}

/// Reads the state of buttons during the current frame: keys, mouse buttons, gamepad buttons...
///
/// Implemented by the state (`InputState`, `Keyboard`, `Mouse`...) and by a singleton like `Input` in the engine:
///
/// ```ignore
/// if Input.is_pressed(KeyCode::Space) { jump(); }
/// if Input.is_down(MouseButton::Left) { shoot(); }
/// ```
pub trait ButtonInput<B> {
    /// Down or up now.
    fn button_state(&self, button: B) -> ButtonState;
    /// Down or up at the end of the previous frame.
    fn old_button_state(&self, button: B) -> ButtonState;

    /// Went down during the frame, even if it was released since.
    fn is_pressed(&self, button: B) -> bool;
    /// Went up during the frame.
    fn is_released(&self, button: B) -> bool;

    fn is_down(&self, button: B) -> bool {
        self.button_state(button).is_down()
    }
    fn is_up(&self, button: B) -> bool {
        self.button_state(button).is_up()
    }
    /// Down at the end of the previous frame.
    fn was_down(&self, button: B) -> bool {
        self.old_button_state(button).is_down()
    }
    /// Up at the end of the previous frame.
    fn was_up(&self, button: B) -> bool {
        self.old_button_state(button).is_up()
    }
}

/// The set of buttons a [`ButtonManager`] stores: a `HashSet` by default,
/// or a bit set when the buttons are few and known in advance.
///
/// `get(&button)` gives the button when it is in the set.
pub trait ButtonSet<B>: Default + Clone + Clear + Insert<B> + for<'a> Remove<&'a B> + for<'a> Get<&'a B, Output = B> {
    /// The buttons in the set.
    fn buttons(&self) -> impl Iterator<Item = B> + '_;
}

impl<B> ButtonSet<B> for HashSet<B>
where
    B: Copy + Eq + Hash,
{
    fn buttons(&self) -> impl Iterator<Item = B> + '_ {
        self.iter().copied()
    }
}

/// The state of a set of buttons (keys, mouse buttons...) during a frame:
/// the ones down now and at the end of the previous frame, the ones pressed or released during the frame.
///
/// Read it with [`ButtonInput`]. [`Self::end_frame`] starts the next frame.
#[derive(Clone, Debug, PartialEq)]
pub struct ButtonManager<B, S = HashSet<B>> {
    /// When repeated, each auto repeated event of a held button also counts as a press.
    pub(crate) repeat: ButtonRepeat,
    pub(crate) down: S,
    pub(crate) old_down: S,
    pub(crate) pressed: S,
    pub(crate) released: S,
    pub(crate) button: PhantomData<B>,
}

impl<B, S: Default> Default for ButtonManager<B, S> {
    fn default() -> Self {
        Self::new(ButtonRepeat::NotRepeated)
    }
}

impl<B, S: Default> ButtonManager<B, S> {
    pub fn new(repeat: ButtonRepeat) -> Self {
        Self {
            repeat,
            down: ___(),
            old_down: ___(),
            pressed: ___(),
            released: ___(),
            button: PhantomData,
        }
    }
}

impl<B, S> ButtonManager<B, S>
where
    B: Copy,
    S: ButtonSet<B>,
{

    pub fn evolution(&self, button: B) -> ButtonEvolution {
        PreviousValue::new(self.button_state(button), self.old_button_state(button))
    }
}

impl<B, S> ButtonInput<B> for ButtonManager<B, S>
where
    B: Copy,
    S: ButtonSet<B>,
{
    fn button_state(&self, button: B) -> ButtonState {
        self.down.get(&button).is_some().into()
    }
    fn old_button_state(&self, button: B) -> ButtonState {
        self.old_down.get(&button).is_some().into()
    }
    fn is_pressed(&self, button: B) -> bool {
        self.pressed.get(&button).is_some()
    }
    fn is_released(&self, button: B) -> bool {
        self.released.get(&button).is_some()
    }
}

/// Handles a button going down or up. The event's `repeat` is ignored: the manager keeps its own repeat setting.
impl<'a, B, S> EventHandler<&'a ButtonEvent<B>> for ButtonManager<B, S>
where
    B: Copy,
    S: ButtonSet<B>,
{
    type Error = ();
    fn handle_event(&mut self, event: &'a ButtonEvent<B>) -> EventResult<&'a ButtonEvent<B>, Self::Error> {
        match event.state {
            ButtonState::Up => {
                if self.down.remove(&event.button).is_some() {
                    self.released.insert(event.button, ());
                }
            }
            ButtonState::Down => {
                if self.repeat.is_repeated() || self.down.get(&event.button).is_none() {
                    self.pressed.insert(event.button, ());
                }
                self.down.insert(event.button, ());
            }
        }
        Ok(None)
    }
}

impl<B, S> ButtonReleaseAll for ButtonManager<B, S>
where
    B: Copy,
    S: ButtonSet<B>,
{
    fn release_all(&mut self) {
        for button in self.down.buttons() {
            self.released.insert(button, ());
        }
        self.down.clear();
    }
}

/// The buttons, read through [`FrameChanges`].
impl<B, S> FrameChanges for ButtonManager<B, S>
where
    B: Copy,
    S: ButtonSet<B>,
{
    type Item = B;
    fn down(&self) -> impl Iterator<Item = B> + '_ {
        self.down.buttons()
    }
    fn pressed(&self) -> impl Iterator<Item = B> + '_ {
        self.pressed.buttons()
    }
    fn released(&self) -> impl Iterator<Item = B> + '_ {
        self.released.buttons()
    }
}

impl<B, S> EndFrame for ButtonManager<B, S>
where
    B: Copy,
    S: ButtonSet<B>,
{
    fn end_frame(&mut self) {
        self.old_down.clone_from(&self.down);
        self.pressed.clear();
        self.released.clear();
    }
}

/// Forgets every press, release and down state. The repeat setting is kept.
impl<B, S: Clear> Clear for ButtonManager<B, S> {
    fn clear(&mut self) {
        self.down.clear();
        self.old_down.clear();
        self.pressed.clear();
        self.released.clear();
    }
}


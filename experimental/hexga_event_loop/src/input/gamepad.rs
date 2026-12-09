//! Gamepads, read with gilrs (feature `gamepad`).
//!
//! The gamepad events are [`AppEventAction::Gamepad`]. The state is in [`InputState`]:
//! [`ButtonInput<GamepadButton>`] reads the buttons of every gamepad (a button is down when it is down on any gamepad),
//! and [`InputState::gamepad_axis`] reads an axis of one gamepad.
use super::*;
use hexga_bit_set::{BitIndex, BitSet};
use std::collections::HashMap;

hexga_core::wrap_id! {
    /// A gamepad. Stays the same while the gamepad is connected.
    #[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
    pub struct GamepadID(usize);
}

/// A button of a gamepad. The names follow the Xbox layout: `South` is A, `East` is B, `North` is Y, `West` is X.
#[bit_index]
#[repr(u32)]
#[derive(Default)]
#[serde(rename_all = "snake_case")]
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

/// A set of [`GamepadButton`]: the bit [`GamepadButton::index`] of each button.
pub type GamepadButtonSet = BitSet<u32>;

impl CollectionIndex<&GamepadButton> for GamepadButtonSet {
    type Output = GamepadButton;
    type Ref<'a>
        = Identity<GamepadButton>
    where
        Self: 'a;
}
impl Get<&GamepadButton> for GamepadButtonSet {
    fn get<'a>(&'a self, button: &GamepadButton) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        let bit = Get::<BitIndex>::get(self, button.index())?;
        (*bit).then_some(Identity(*button))
    }
}
impl Insert<GamepadButton> for GamepadButtonSet {
    fn insert(&mut self, button: GamepadButton, _: ()) -> Option<()> {
        let mut bit = GetMut::<BitIndex>::get_mut(self, button.index())?;
        let was_in = *bit;
        *bit = true;
        was_in.then_some(())
    }
}
impl Remove<&GamepadButton> for GamepadButtonSet {
    type Output = ();
    fn remove(&mut self, button: &GamepadButton) -> Option<()> {
        let mut bit = GetMut::<BitIndex>::get_mut(self, button.index())?;
        let was_in = *bit;
        *bit = false;
        was_in.then_some(())
    }
}
impl ButtonSet<GamepadButton> for GamepadButtonSet {
    fn buttons(&self) -> impl Iterator<Item = GamepadButton> + '_ {
        // A `GamepadButtonFlags` iterates the buttons of its bits.
        GamepadButtonFlags::from_bits(self.0)
    }
}

/// The buttons of one gamepad during a frame.
pub type GamepadButtonManager = ButtonManager<GamepadButton, GamepadButtonSet>;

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
pub type GamepadButtonEvent = ButtonEvent<GamepadButton>;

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
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GamepadEvent {
    pub id: GamepadID,
    pub kind: GamepadEventKind,
}

/// What changed on a gamepad, in a [`GamepadEvent`].
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
#[derive(Clone, Copy, Debug, PartialEq)]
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
pub struct Gamepad {
    pub connected: bool,
    pub buttons: GamepadButtonManager,
    pub left_stick: Vec2,
    pub right_stick: Vec2,
    pub dpad: Vec2,
    pub left_z: float,
    pub right_z: float,
}

impl Gamepad {
    /// The value of an axis, in `[-1, 1]`. `0` for [`GamepadAxis::Unknown`].
    pub fn axis(&self, axis: GamepadAxis) -> float {
        match axis {
            GamepadAxis::LeftStickX => self.left_stick.x,
            GamepadAxis::LeftStickY => self.left_stick.y,
            GamepadAxis::LeftZ => self.left_z,
            GamepadAxis::RightStickX => self.right_stick.x,
            GamepadAxis::RightStickY => self.right_stick.y,
            GamepadAxis::RightZ => self.right_z,
            GamepadAxis::DPadX => self.dpad.x,
            GamepadAxis::DPadY => self.dpad.y,
            GamepadAxis::Unknown => 0.,
        }
    }

    /// [`GamepadAxis::Unknown`] is ignored.
    pub fn set_axis(&mut self, axis: GamepadAxis, value: float) {
        match axis {
            GamepadAxis::LeftStickX => self.left_stick.x = value,
            GamepadAxis::LeftStickY => self.left_stick.y = value,
            GamepadAxis::LeftZ => self.left_z = value,
            GamepadAxis::RightStickX => self.right_stick.x = value,
            GamepadAxis::RightStickY => self.right_stick.y = value,
            GamepadAxis::RightZ => self.right_z = value,
            GamepadAxis::DPadX => self.dpad.x = value,
            GamepadAxis::DPadY => self.dpad.y = value,
            GamepadAxis::Unknown => {}
        }
    }

    fn reset_axes(&mut self) {
        *self = Self { connected: self.connected, buttons: std::mem::take(&mut self.buttons), ..Self::default() };
    }
}

/// Forgets the presses, releases and axis values. Keeps whether it is connected.
impl Clear for Gamepad {
    fn clear(&mut self) {
        self.buttons.clear();
        self.reset_axes();
    }
}

/// The gamepads known during a frame. Disconnected gamepads are dropped at the end of the frame that released their buttons.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Gamepads {
    gamepads: HashMap<GamepadID, Gamepad>,
}

impl<'a> EventHandler<&'a GamepadEvent> for Gamepads {
    type Error = ();
    fn handle_event(&mut self, event: &'a GamepadEvent) -> EventResult<&'a GamepadEvent, Self::Error> {
        let id = event.id;
        match event.kind {
            GamepadEventKind::Connected => self.gamepads.entry(id).or_default().connected = true,
            GamepadEventKind::Disconnected => {
                if let Some(slot) = self.gamepads.get_mut(&id) {
                    slot.connected = false;
                    slot.buttons.release_all();
                    slot.reset_axes();
                }
            }
            GamepadEventKind::Button(button) => {
                let _ = self.gamepads.entry(id).or_default().buttons.handle_event(&button);
            }
            GamepadEventKind::Axis(GamepadAxisEvent { axis, value }) => {
                self.gamepads.entry(id).or_default().set_axis(axis, value);
            }
        }
        Ok(None)
    }
}
/// Forgets the presses, releases and axis values of every gamepad. Keeps which gamepads are connected.
impl Clear for Gamepads {
    fn clear(&mut self) {
        for slot in self.gamepads.values_mut() {
            slot.clear();
        }
    }
}

/// Releases the buttons of every gamepad.
impl ButtonReleaseAll for Gamepads {
    fn release_all(&mut self) {
        for slot in self.gamepads.values_mut() {
            slot.buttons.release_all();
        }
    }
}

/// Starts the next frame of every gamepad, and drops the ones disconnected during the frame.
impl EndFrame for Gamepads {
    fn end_frame(&mut self) {
        for slot in self.gamepads.values_mut() {
            slot.buttons.end_frame();
        }
        self.gamepads.retain(|_, slot| slot.connected);
    }
}

impl Gamepads {
    pub(crate) fn gamepads(&self) -> impl Iterator<Item = GamepadID> + '_ {
        self.gamepads.iter().filter(|(_, slot)| slot.connected).map(|(id, _)| *id)
    }

    pub(crate) fn axis(&self, id: GamepadID, axis: GamepadAxis) -> float {
        self.gamepads.get(&id).map_or(0., |slot| slot.axis(axis))
    }
}

/// The gamepads by id: `get(id)` gives one, and `for (id, gamepad) in &gamepads` iterates them.
impl Collection<Gamepad> for Gamepads {
    type Ref<'a>
        = &'a Gamepad
    where
        Self: 'a,
        Gamepad: 'a;
}
impl CollectionMut<Gamepad> for Gamepads {
    type RefMut<'a>
        = &'a mut Gamepad
    where
        Self: 'a,
        Gamepad: 'a;
}
impl CollectionIndex<GamepadID> for Gamepads {
    type Output = Gamepad;
    type Ref<'a>
        = &'a Gamepad
    where
        Self: 'a,
        Self::Output: 'a;
}
impl CollectionIndexMut<GamepadID> for Gamepads {
    type OutputMut = Gamepad;
    type RefMut<'a>
        = &'a mut Gamepad
    where
        Self: 'a,
        Self::OutputMut: 'a;
}
impl Get<GamepadID> for Gamepads {
    fn get<'a>(&'a self, id: GamepadID) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        self.gamepads.get(&id)
    }
}
impl GetMut<GamepadID> for Gamepads {
    fn get_mut<'a>(&'a mut self, id: GamepadID) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        self.gamepads.get_mut(&id)
    }
}

impl GetManyMut<GamepadID> for Gamepads {
    fn try_get_many_mut<'a, const N: usize>(&'a mut self, ids: [GamepadID; N]) -> Result<[Self::RefMut<'a>; N], ManyMutError>
    where
        Self::OutputMut: 'a,
    {
        if ids.iter().any(|id| !self.gamepads.contains_key(id)) {
            return Err(ManyMutError::IndexOutOfBounds);
        }
        // Checked first: `HashMap::get_disjoint_mut` panics on the same key twice.
        if (1..N).any(|i| ids[..i].iter().any(|id| *id == ids[i])) {
            return Err(ManyMutError::OverlappingIndices);
        }
        Ok(self.gamepads.get_disjoint_mut(ids.each_ref()).map(|gamepad| gamepad.expect("the id was just checked")))
    }
}

/// Collects the gamepads. An id given twice keeps its last gamepad.
impl FromIterator<(GamepadID, Gamepad)> for Gamepads {
    fn from_iter<I: IntoIterator<Item = (GamepadID, Gamepad)>>(iter: I) -> Self {
        Self { gamepads: iter.into_iter().collect() }
    }
}

/// Iterates the gamepads by reference, see [`Gamepads`].
pub struct GamepadsIter<'a>(std::collections::hash_map::Iter<'a, GamepadID, Gamepad>);
impl<'a> Iterator for GamepadsIter<'a> {
    type Item = (GamepadID, &'a Gamepad);
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(|(id, gamepad)| (*id, gamepad))
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

/// Iterates the gamepads by mutable reference, see [`Gamepads`].
pub struct GamepadsIterMut<'a>(std::collections::hash_map::IterMut<'a, GamepadID, Gamepad>);
impl<'a> Iterator for GamepadsIterMut<'a> {
    type Item = (GamepadID, &'a mut Gamepad);
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(|(id, gamepad)| (*id, gamepad))
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

/// Iterates the gamepads by value, see [`Gamepads`].
pub struct GamepadsIntoIter(std::collections::hash_map::IntoIter<GamepadID, Gamepad>);
impl Iterator for GamepadsIntoIter {
    type Item = (GamepadID, Gamepad);
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

impl<'a> IntoIterator for &'a Gamepads {
    type Item = (GamepadID, &'a Gamepad);
    type IntoIter = GamepadsIter<'a>;
    fn into_iter(self) -> Self::IntoIter {
        GamepadsIter(self.gamepads.iter())
    }
}
impl<'a> IntoIterator for &'a mut Gamepads {
    type Item = (GamepadID, &'a mut Gamepad);
    type IntoIter = GamepadsIterMut<'a>;
    fn into_iter(self) -> Self::IntoIter {
        GamepadsIterMut(self.gamepads.iter_mut())
    }
}
impl IntoIterator for Gamepads {
    type Item = (GamepadID, Gamepad);
    type IntoIter = GamepadsIntoIter;
    fn into_iter(self) -> Self::IntoIter {
        GamepadsIntoIter(self.gamepads.into_iter())
    }
}

impl ButtonInput<GamepadButton> for Gamepads {
    fn button_state(&self, button: GamepadButton) -> ButtonState {
        self.gamepads.values().any(|slot| slot.buttons.is_down(button)).into()
    }
    fn old_button_state(&self, button: GamepadButton) -> ButtonState {
        self.gamepads.values().any(|slot| slot.buttons.was_down(button)).into()
    }
    /// Went down on a gamepad during the frame, while no gamepad was holding it.
    fn is_pressed(&self, button: GamepadButton) -> bool {
        !self.old_button_state(button).is_down() && self.gamepads.values().any(|slot| slot.buttons.is_pressed(button))
    }
    /// Went up on a gamepad during the frame, and no gamepad holds it now.
    fn is_released(&self, button: GamepadButton) -> bool {
        self.button_state(button).is_up() && self.gamepads.values().any(|slot| slot.buttons.is_released(button))
    }
}

impl ButtonInput<GamepadButton> for InputState {
    fn button_state(&self, button: GamepadButton) -> ButtonState {
        self.gamepads.button_state(button)
    }
    fn old_button_state(&self, button: GamepadButton) -> ButtonState {
        self.gamepads.old_button_state(button)
    }
    fn is_pressed(&self, button: GamepadButton) -> bool {
        self.gamepads.is_pressed(button)
    }
    fn is_released(&self, button: GamepadButton) -> bool {
        self.gamepads.is_released(button)
    }
}

impl InputState {
    /// The gamepads connected now.
    pub fn gamepads(&self) -> impl Iterator<Item = GamepadID> + '_ {
        self.gamepads.gamepads()
    }

    /// The value of an axis of a gamepad, in `[-1, 1]`. `0` until the axis moves.
    pub fn gamepad_axis(&self, id: GamepadID, axis: GamepadAxis) -> float {
        self.gamepads.axis(id, axis)
    }
}

// gilrs: native platforms only (no wasm backend).

#[cfg(all(feature = "gamepad", not(target_arch = "wasm32")))]
pub(crate) struct InternalGamepads(gilrs::Gilrs);

#[cfg(all(feature = "gamepad", not(target_arch = "wasm32")))]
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
            events.extend(GamepadEvent::from_gilrs(event));
        }
    }
}

#[cfg(all(feature = "gamepad", not(target_arch = "wasm32")))]
impl GamepadEvent {
    fn from_gilrs(event: gilrs::Event) -> Option<Self> {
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
            gilrs::EventType::AxisChanged(axis, value, _) => {
                GamepadEventKind::Axis(GamepadAxisEvent { axis: axis.into(), value: value as float })
            }
            // Analog button values and force feedback are not used: the axes and the press/release are enough.
            _ => return None,
        };
        Some(Self { id, kind })
    }
}

#[cfg(all(feature = "gamepad", not(target_arch = "wasm32")))]
impl From<gilrs::GamepadId> for GamepadID {
    fn from(id: gilrs::GamepadId) -> Self {
        Self(usize::from(id))
    }
}

#[cfg(all(feature = "gamepad", not(target_arch = "wasm32")))]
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

#[cfg(all(feature = "gamepad", not(target_arch = "wasm32")))]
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

    fn id(n: usize) -> GamepadID {
        GamepadID(n)
    }
    fn connect(id: GamepadID) -> AppEventAction {
        AppEventAction::Gamepad(GamepadEvent { id, kind: GamepadEventKind::Connected })
    }
    fn button(id: GamepadID, button: GamepadButton, state: ButtonState) -> AppEventAction {
        AppEventAction::Gamepad(GamepadEvent {
            id,
            kind: GamepadEventKind::Button(GamepadButtonEvent { button, state, repeat: ButtonRepeat::NotRepeated }),
        })
    }
    fn axis(id: GamepadID, axis: GamepadAxis, value: float) -> AppEventAction {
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

    #[test]
    fn several_gamepads_can_be_borrowed_mutably() {
        let mut gamepads: Gamepads = [id(1), id(2)].into_iter().map(|id| (id, Gamepad::default())).collect();
        let [one, two] = gamepads.get_many_mut([id(1), id(2)]).unwrap();
        one.connected = true;
        assert!(!two.connected);

        assert!(matches!(gamepads.try_get_many_mut([id(1), id(1)]), Err(ManyMutError::OverlappingIndices)));
        assert!(matches!(gamepads.try_get_many_mut([id(1), id(3)]), Err(ManyMutError::IndexOutOfBounds)));
    }

    #[test]
    fn gamepads_can_be_got_iterated_and_collected() {
        let mut gamepads: Gamepads = vec![(id(3), Gamepad { connected: true, ..Gamepad::default() })].into_iter().collect();
        assert!(gamepads.get(id(3)).unwrap().connected);
        assert!(gamepads.get(id(4)).is_none());

        gamepads.get_mut(id(3)).unwrap().set_axis(GamepadAxis::LeftStickX, 0.5);
        assert_eq!(gamepads.get(id(3)).unwrap().left_stick.x, 0.5);

        let ids: Vec<GamepadID> = (&gamepads).into_iter().map(|(gid, _)| gid).collect();
        assert_eq!(ids, vec![id(3)]);
        for (_, gamepad) in &mut gamepads {
            gamepad.connected = false;
        }
        assert!(!gamepads.get(id(3)).unwrap().connected);
        assert_eq!(gamepads.into_iter().count(), 1);
    }
}

//! What the ui remembers from one frame to the next: the input, the hot and the active elements, since when each element is
//! visible, the scrolls, the sizes of the areas and the places of the windows.
use super::*;
use std::collections::BTreeMap;

/// The input of a frame, made from the events: the main button (the left button of the mouse, or a finger), the keyboard and
/// the gamepads. See [`UiMemory::input`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiInput {
    /// The cursor, in pixels (`y` going down). `None` when it is outside of the window.
    pub cursor: Option<Vec2>,
    /// How much the cursor moved since the previous frame, in pixels.
    pub delta: Vec2,
    /// The main button is held down.
    pub down: bool,
    /// The main button was pressed since the previous frame.
    pub pressed: bool,
    /// The main button was released since the previous frame.
    pub released: bool,
    /// The main button was pressed twice quickly at the same place: [`Self::pressed`] is `true` too.
    pub double_pressed: bool,
    /// The other button was pressed since the previous frame: the right button of the mouse, or a long touch. Opens a context
    /// menu.
    pub secondary_pressed: bool,
    /// How much the wheel of the mouse turned since the previous frame, in lines (`y` is positive up).
    pub wheel: Vec2,
    /// The modifiers of the keyboard held down (shift, control...).
    pub modifiers: KeyModifiersFlags,
    /// The focused element is clicked: `Enter` or `Space` on the keyboard, `South` (A) on a gamepad.
    pub activate: bool,
    /// Goes back: `Escape` on the keyboard, `East` (B) on a gamepad. Closes a popup, and removes the focus.
    pub cancel: bool,
    /// The focused text asks to copy its selection: `Ctrl + C` (`Cmd + C`, `Ctrl + Insert`), or a [`ClipboardEvent::Copy`].
    pub copy: bool,
    /// The focused text asks to cut its selection: `Ctrl + X` (`Shift + Delete`), or a [`ClipboardEvent::Cut`].
    pub cut: bool,
    /// The focused text asks to undo its last change: `Ctrl + Z`, or an [`ActionEvent::Undo`].
    pub undo: bool,
    /// The focused text asks to redo its last undone change: `Ctrl + Y` (`Ctrl + Shift + Z`), or an [`ActionEvent::Redo`].
    pub redo: bool,
    /// Goes back in a history (a file explorer, a browser...): the button `Back` of the mouse, `Alt + Left`, or the key
    /// `BrowserBack`. Not consumed: the app sees it too.
    pub back: bool,
    /// Goes forward in a history: the button `Forward` of the mouse, `Alt + Right`, or the key `BrowserForward`.
    pub forward: bool,
    /// A direction for the focused element, that takes it instead of moving the focus (see [`UiSense::horizontal`]).
    pub direction: Option<UiDirection>,
    /// The left stick of the gamepads, from `-1` to `1` (`y` going down, as the pixels): ex: to choose in a [`UiRadialMenu`].
    pub stick: Vec2,
}

/// A shortcut of a focused text, read by [`UiMemory`] (see [`UiMemory::text_shortcut`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum UiTextShortcut {
    Copy,
    Cut,
    Paste,
    Undo,
    Redo,
    SelectAll,
}

/// Where to go without the mouse, whatever asks it: the keys of [`UiNavigation::directions`], the d-pad or the stick of a gamepad.
/// It moves the focus, or changes the focused element (a slider, a carousel...: [`UiInteraction::direction`]).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
pub enum UiDirection {
    Up,
    Down,
    Left,
    Right,
}
impl UiDirection {
    /// Left or right.
    pub const fn is_horizontal(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }
    /// One pixel in this direction (`y` going down).
    pub const fn to_vec2(self) -> Vec2 {
        match self {
            Self::Up => vec2(0., -1.),
            Self::Down => vec2(0., 1.),
            Self::Left => vec2(-1., 0.),
            Self::Right => vec2(1., 0.),
        }
    }
    /// How it changes a value: `1` to the right and up, `-1` to the left and down.
    pub const fn sign(self) -> float {
        match self {
            Self::Right | Self::Up => 1.,
            Self::Left | Self::Down => -1.,
        }
    }
}

/// A key pressed in a frame (or repeated while held), as a focused text reads it: [`UiMemory::keys`]. A text pasted, or typed
/// on a [`UiVirtualKeyboard`], is a key with a [`Self::text`] and the code [`KeyCode::Unknow`].
#[derive(Clone, Debug, PartialEq)]
pub struct UiKeyPress {
    pub code: KeyCode,
    pub modifiers: KeyModifiersFlags,
    /// What it types.
    pub text: Option<KeyText>,
    /// The direction of this key ([`UiNavigation::directions`]). A letter has one too (`W`): where a text is typed, only a key
    /// without a [`Self::text`] is a direction.
    pub direction: Option<UiDirection>,
}
impl UiKeyPress {
    /// A text to type, without a key: pasted, or from a [`UiVirtualKeyboard`].
    pub fn text(text: impl Into<KeyText>) -> Self {
        Self { code: KeyCode::Unknow(KeyCodeNative::Unknow), modifiers: KeyModifiersFlags::EMPTY, text: Some(text.into()), direction: None }
    }
    /// A key, without a text: ex: [`KeyCode::Backspace`].
    pub const fn key(code: KeyCode) -> Self {
        Self { code, modifiers: KeyModifiersFlags::EMPTY, text: None, direction: None }
    }
    /// A direction, without a key: from a gamepad.
    pub fn direction(direction: UiDirection) -> Self {
        Self { direction: Some(direction), ..Self::key(KeyCode::Unknow(KeyCodeNative::Unknow)) }
    }
}

/// The device the user used last: what a prompt shows ([`UiInputIcon::prompt`]).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
pub enum UiDevice {
    #[default]
    Mouse,
    Keyboard,
    Touch,
    Gamepad,
}

/// The cursor of the mouse an element asks for, while it is under it or held ([`UiDrawer::ui_set_cursor`]): a bar to resize
/// gives [`Self::ColResize`]... The drawer shows it on the window ([`UiState::cursor`]), and gives back the cursor of the app
/// when the ui no longer asks for one.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
pub enum UiCursor {
    /// The ui asks for nothing: the cursor of the app.
    #[default]
    Default,
    /// Something to click: a link.
    Pointer,
    /// A text to select or to edit.
    Text,
    /// Something to drag.
    Grab,
    /// Something dragged.
    Grabbing,
    /// Something to move in any direction.
    Move,
    /// Something that can't be used.
    NotAllowed,
    /// A bar between two columns, to resize them: left and right.
    ColResize,
    /// A bar between two rows, to resize them: up and down.
    RowResize,
    /// A corner to resize: the top left and the bottom right.
    NwseResize,
    /// A corner to resize: the top right and the bottom left.
    NeswResize,
}

/// How to use the ui without the mouse: with `Tab`, the keys of the directions and a gamepad. The field
/// [`UiMemory::navigation`].
///
/// The elements only read a [`UiDirection`], never a key:
///
/// ```ignore
/// // Only the arrows, and not `WASD`.
/// ui.with_ui(|ui| ui.memory.navigation.directions = DpadActions::arrows());
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(default))]
pub struct UiNavigation {
    /// `Tab` goes to the next element (`Shift + Tab` to the previous one), and [`Self::directions`] move the focus once an element
    /// is focused. `Enter` and `Space` click it.
    pub keyboard: bool,
    /// The keys of the directions: by default the arrows and `WASD` (by their place: `ZQSD` on an azerty keyboard). Only the keys
    /// count, not how they are pressed. A key that types a letter still types it in a text.
    pub directions: DpadActions,
    /// The d-pad and the left stick move the focus (the first one focuses the first element), `South` (A) clicks it, `East` (B)
    /// goes back.
    pub gamepad: bool,
    /// Held, a direction moves the focus again after this delay, in seconds...
    pub repeat_delay: float,
    /// ...then each time this time passes.
    pub repeat_rate: float,
    /// How far the stick goes before it moves the focus, from `0` to `1`.
    pub stick_threshold: float,
    /// `Ctrl + F` searches in the texts of the ui, as in a web browser: see [`UiFind`]. `false` for an app with its own search.
    pub find: bool,
}
impl UiNavigation {
    pub const DEFAULT: Self = {
        const fn keys(primary: KeyCode, secondary: KeyCode) -> KeyActions {
            KeyActions { primary: Some(KeyAction::new(primary)), secondary: Some(KeyAction::new(secondary)) }
        }
        let directions = DpadActions {
            up: keys(KeyCode::Up, KeyCode::W),
            down: keys(KeyCode::Down, KeyCode::S),
            left: keys(KeyCode::Left, KeyCode::A),
            right: keys(KeyCode::Right, KeyCode::D),
        };
        Self { keyboard: true, directions, gamepad: true, repeat_delay: 0.4, repeat_rate: 0.12, stick_threshold: 0.5, find: true }
    };
    /// The direction of the key `code`, in [`Self::directions`].
    pub fn direction(&self, code: KeyCode) -> Option<UiDirection> {
        let DpadActions { up, down, left, right } = &self.directions;
        let keys = [(up, UiDirection::Up), (down, UiDirection::Down), (left, UiDirection::Left), (right, UiDirection::Right)];
        keys.into_iter().find(|(keys, _)| keys.iter().any(|key| key.button == code)).map(|(_, direction)| direction)
    }
}
impl Default for UiNavigation {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The pointer, the keyboard and the gamepads between two frames: updated by the events.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct UiPointer {
    pub(crate) cursor: Option<Vec2>,
    /// Where the cursor was at the previous frame.
    pub(crate) old_cursor: Option<Vec2>,
    pub(crate) down: bool,
    pub(crate) was_down: bool,
    pub(crate) presses: u32,
    pub(crate) releases: u32,
    /// Where a finger pressed: the cursor is there for a frame, then it is released in another one.
    pub(crate) press_at: Option<Vec2>,
    /// The element it presses, if it isn't the one on top.
    pub(crate) grab: Option<UiID>,
    /// The finger left the screen: no more cursor once it is released.
    pub(crate) lifted: bool,
    pub(crate) touches: UiTouches,
    secondary_presses: u32,
    wheel: Vec2,
    /// The time and the place of the last press: for a double press.
    last_press: Option<(float, Vec2)>,
    double: bool,
    /// When the touch began: a long touch is a secondary press.
    pub(crate) touch_since: Option<float>,
    modifiers: KeyModifiersFlags,
    keys: Vec<UiKeyPress>,
    /// The ones for the list open over the rest.
    overlay_keys: Vec<UiKeyPress>,
    /// `Tab` (`1`) and `Shift + Tab` (`-1`).
    tab: i32,
    /// A direction asked by a key, the d-pad or the stick.
    direction: Option<UiDirection>,
    /// The direction held on a gamepad: it repeats.
    held: Option<UiDirection>,
    stick: Vec2,
    activate: bool,
    cancel: bool,
    copy: bool,
    cut: bool,
    undo: bool,
    redo: bool,
    back: bool,
    forward: bool,
    /// What the ui took when it went down: it takes its release too.
    taken: UiTaken,
}

/// The buttons and the keys pressed for the ui, until they go up.
#[derive(Clone, Debug, Default, PartialEq)]
struct UiTaken {
    keys: Vec<KeyCode>,
    mouse: Vec<MouseButton>,
    #[cfg(feature = "gamepad")]
    gamepads: Vec<(GamepadID, GamepadButton)>,
}
impl UiTaken {
    const NONE: Self = Self {
        keys: Vec::new(),
        mouse: Vec::new(),
        #[cfg(feature = "gamepad")]
        gamepads: Vec::new(),
    };
    /// `button` goes down or up, and the ui `reads` it or not: gives `true` if the event is for the ui. A release is for the one that
    /// got the press, wherever the cursor and the focus are now: the game never misses one, nor gets one alone.
    fn takes<B: PartialEq>(taken: &mut Vec<B>, button: B, down: bool, repeated: bool, reads: bool) -> bool {
        let index = taken.iter().position(|other| *other == button);
        match (down, index) {
            (false, index) => index.map(|index| taken.swap_remove(index)).is_some(),
            (true, None) if reads && !repeated => {
                taken.push(button);
                true
            }
            (true, Some(index)) if !reads && !repeated => {
                taken.swap_remove(index);
                false
            }
            _ => reads,
        }
    }
}

/// What a part of the ui reacts to: it then takes the events over it (see [`UiMemory::consumes`]).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiSense {
    /// Clicks and touches: a button, a panel (they don't go through it).
    pub click: bool,
    /// The wheel of the mouse: a scrolled list.
    pub scroll: bool,
    /// A finger that moves along these axes scrolls it: the ones where its content is bigger than it. It then reads
    /// [`UiDrawer::ui_gesture`]. What the finger pressed in it isn't clicked.
    #[cfg_attr(feature = "serde", serde(default))]
    pub pan: UiFingerAxes,
    /// A finger that moves along these axes drags it, also in something that scrolls: a slider, a handle. Without it, it must be
    /// held for a moment first.
    #[cfg_attr(feature = "serde", serde(default))]
    pub drag: UiFingerAxes,
    /// Two fingers zoom and rotate it: it reads [`UiDrawer::ui_gesture`].
    #[cfg_attr(feature = "serde", serde(default))]
    pub zoom: bool,
    /// It can be focused without the mouse: with `Tab`, the arrows or a gamepad (see [`UiNavigation`]). Then `Enter`, `Space` or
    /// `South` click it.
    pub focus: bool,
    /// It takes the keys while it is focused: a text input, a slider. A click focuses it.
    pub keyboard: bool,
    /// A click on it keeps the focus where it is (else a click removes it): the keys of a [`UiVirtualKeyboard`].
    pub keep_focus: bool,
    /// It takes the directions left and right while it is focused, instead of moving the focus: a slider, a carousel. They are in
    /// [`UiInteraction::direction`], from the keyboard and the gamepads. A click focuses it.
    pub horizontal: bool,
    /// As [`Self::horizontal`], for up and down: a vertical slider.
    pub vertical: bool,
}
impl UiSense {
    pub const NONE: Self = Self {
        click: false,
        scroll: false,
        pan: UiFingerAxes::None,
        drag: UiFingerAxes::None,
        zoom: false,
        focus: false,
        keyboard: false,
        keep_focus: false,
        horizontal: false,
        vertical: false,
    };
    /// Something to click: a button. It can be focused.
    pub const CLICK: Self = Self { click: true, focus: true, ..Self::NONE };
    /// The clicks don't go through it, but it can't be focused: a panel, a title bar.
    pub const BLOCK: Self = Self { click: true, focus: false, ..Self::NONE };
    pub const SCROLL: Self = Self { scroll: true, ..Self::NONE };
    /// Something over the rest: the clicks, the wheel and the fingers don't go through it. A window, a popup.
    pub const COVER: Self = Self { scroll: true, ..Self::BLOCK };
    /// Something to drag in any direction, that can't be focused: a handle, a scroll bar.
    pub const DRAG: Self = Self { drag: UiFingerAxes::Both, ..Self::BLOCK };
    /// Takes the keys while focused: a text input.
    pub const FIELD: Self = Self { click: true, focus: true, keyboard: true, ..Self::NONE };
    /// A key of a [`UiVirtualKeyboard`]: a click keeps the focus of the text input.
    pub const KEY: Self = Self { click: true, focus: true, keep_focus: true, ..Self::NONE };
    /// Pages side by side: left and right change the page while it is focused.
    pub const PAGES: Self = Self { horizontal: true, ..Self::CLICK };
    /// See [`Self::pan`].
    pub const fn with_pan(self, pan: UiFingerAxes) -> Self {
        Self { pan, ..self }
    }
    /// See [`Self::drag`].
    pub const fn with_drag(self, drag: UiFingerAxes) -> Self {
        Self { drag, ..self }
    }
    /// While it is focused, it takes `direction` instead of moving the focus.
    pub const fn takes(&self, direction: UiDirection) -> bool {
        if direction.is_horizontal() { self.horizontal } else { self.vertical }
    }
}

/// A part of the ui of a frame, in pixels: the events over it are consumed in the next frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiHit {
    pub id: UiID,
    /// In pixels, `y` going down.
    pub rect: Rect2,
    pub sense: UiSense,
}

/// The number of a frame.
pub type FrameIndex = u64;

/// How a scroll moves: it doesn't hold where it is (see [`UiScroll`]).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiScrollParam<F: Float = float> {
    /// [`Continuity::Discrete`]: only whole elements (a list never shows a part of its first element). [`Continuity::Continuous`]:
    /// any value.
    pub continuity: Continuity,
    /// How it follows its target: the part of the way done in `1/60` of a second, from `0` (never) to `1` (at once).
    pub lerp: F,
    /// How much a turn of the wheel scrolls, in elements.
    pub step: F,
}
impl<F: Float> UiScrollParam<F> {
    /// Smooth, `3` elements for each turn of the wheel.
    pub const DEFAULT: Self = Self { continuity: Continuity::Continuous, lerp: F::QUARTER, step: F::THREE };
    pub const fn with_continuity(self, continuity: Continuity) -> Self {
        Self { continuity, ..self }
    }
    pub const fn with_lerp(self, lerp: F) -> Self {
        Self { lerp, ..self }
    }
    pub const fn with_step(self, step: F) -> Self {
        Self { step, ..self }
    }
}
impl<F: Float> Default for UiScrollParam<F> {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// What a scrolled list showed in a frame: when its layout changes (the size of the list, its number of columns, the size of its
/// slots...), it scrolls to keep [`Self::item`] at the same place of its view.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiScrollAnchor {
    /// The number of elements in a line: the columns of a grid.
    pub columns: usize,
    /// The number of lines shown.
    pub visible: float,
    /// The element kept in view: the focused one when it was visible, else the one in the middle.
    pub item: usize,
    /// Where the middle of its line was in the view: from `0` (at the start) to `1` (at the end).
    pub place: float,
}

/// A position in a list that scrolls by lines (the rows of a grid): the line of the element [`Self::index`], and the part
/// [`Self::fract`] of that line past its start.
///
/// The element and the part are apart: a `float` alone loses its precision far in a long list (an `f32` only has steps of
/// `0.0625` after a million lines), and the element stays the same when the number of elements in a line changes (the columns
/// of a grid change with the size of the list).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiScrollPos<I = usize, F = float> {
    /// An element of the line.
    pub index: I,
    /// The part of the line past its start, from `0` (included) to `1` (excluded).
    pub fract: F,
}
impl<I, F> UiScrollPos<I, F> {
    pub const fn new(index: I, fract: F) -> Self {
        Self { index, fract }
    }
}
impl<I: Zero, F: Zero> UiScrollPos<I, F> {
    /// The start of the list.
    pub const ZERO: Self = Self { index: I::ZERO, fract: F::ZERO };
    /// The start of the line of the element `index`.
    pub const fn at(index: I) -> Self {
        Self { index, fract: F::ZERO }
    }
}
impl<I, F> UiScrollPos<I, F>
where
    I: IntegerUnsigned + CastFrom<F>,
    F: Float + CastFrom<I>,
{
    /// The line of [`Self::index`], with `columns` elements in a line.
    pub fn line(&self, columns: I) -> I {
        self.index / Ord::max(columns, I::ONE)
    }
    /// The same element at the start of `line`, plus `fract` of it.
    fn with_line(self, line: I, fract: F, columns: I) -> Self {
        let columns = Ord::max(columns, I::ONE);
        Self { index: line * columns + self.index % columns, fract }
    }
    /// The number of lines from `self` to `other`: negative when `other` is before. Precise, however far in the list.
    pub fn lines_to(&self, other: &Self, columns: I) -> F {
        let (from, to) = (self.line(columns), other.line(columns));
        let lines = if to >= from { F::cast_from(to - from) } else { -F::cast_from(from - to) };
        lines + other.fract - self.fract
    }
    /// Moved by `lines` (negative: toward the start), not before the start of the list.
    pub fn add_lines(self, lines: F, columns: I) -> Self {
        let total = self.fract + lines;
        let whole = total.floor();
        let fract = total - whole;
        let line = self.line(columns);
        if whole >= F::ZERO {
            return self.with_line(line + I::cast_from(whole), fract, columns);
        }
        let back = I::cast_from(-whole);
        if back > line { self.with_line(I::ZERO, F::ZERO, columns) } else { self.with_line(line - back, fract, columns) }
    }
    /// `lines` lines from the start of the list: less precise far in the list.
    pub fn from_lines(lines: F, columns: I) -> Self {
        Self { index: I::ZERO, fract: F::ZERO }.add_lines(lines, columns)
    }
    /// The number of lines from the start of the list: less precise far in the list (ex: to place a scroll bar).
    pub fn to_lines(&self, columns: I) -> F {
        F::cast_from(self.line(columns)) + self.fract
    }
    /// At the start of the nearest line.
    pub fn round(self, columns: I) -> Self {
        let line = self.line(columns);
        if self.fract >= F::HALF { self.with_line(line + I::ONE, F::ZERO, columns) } else { self.with_line(line, F::ZERO, columns) }
    }
    /// Not after `max`.
    pub fn min(self, max: Self, columns: I) -> Self {
        if self.lines_to(&max, columns) < F::ZERO { max } else { self }
    }
}

/// The scroll of a list: where it is, as the first element shown and the part of its line scrolled out (see [`UiScrollPos`]).
/// Get and set it with [`UiDrawer::ui_scroll`] and [`UiDrawer::ui_set_scroll`].
///
/// It is kept in elements, not in lines: when the layout of the list changes (the columns of a grid), it shows the same
/// elements, and its animation goes on.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiScroll<F: Float = float> {
    /// Where it is.
    pub value: UiScrollPos<usize, F>,
    /// Where it goes: [`Self::value`] follows it, as [`UiScrollParam::lerp`] says.
    pub target: UiScrollPos<usize, F>,
    pub param: UiScrollParam<F>,
}
impl<F: Float> UiScroll<F> {
    pub const fn new(param: UiScrollParam<F>) -> Self {
        Self { value: UiScrollPos::ZERO, target: UiScrollPos::ZERO, param }
    }
    /// Goes to `target`, smoothly: ex: `UiScrollPos::at(1000)`, the line of the element `1000`.
    pub fn scroll_to(&mut self, target: UiScrollPos<usize, F>) -> &mut Self {
        self.target = target;
        self
    }
    /// Is at `value` at once.
    pub fn jump_to(&mut self, value: UiScrollPos<usize, F>) -> &mut Self {
        self.target = value;
        self.value = value;
        self
    }
}
impl<F: Float + CastFrom<usize>> UiScroll<F>
where
    usize: CastFrom<F>,
{
    /// What is shown, with `columns` elements in a line: [`Self::value`], at the start of a line with [`Continuity::Discrete`].
    pub fn shown(&self, columns: usize) -> UiScrollPos<usize, F> {
        match self.param.continuity {
            Continuity::Discrete => self.value.round(columns),
            Continuity::Continuous => self.value,
        }
    }
    /// Moves the value and the target by `lines`: the animation goes on.
    pub fn shift(&mut self, lines: F, columns: usize) -> &mut Self {
        self.value = self.value.add_lines(lines, columns);
        self.target = self.target.add_lines(lines, columns);
        self
    }
    /// Keeps the value and the target between the start and `max`.
    pub fn clamp(&mut self, max: UiScrollPos<usize, F>, columns: usize) -> &mut Self {
        self.value = self.value.min(max, columns);
        self.target = self.target.min(max, columns);
        self
    }
    /// Keeps the target between the start and `max`, and moves the value toward it, after `dt` seconds. `columns` elements in a
    /// line.
    pub fn update(&mut self, dt: F, max: UiScrollPos<usize, F>, columns: usize) {
        self.target = self.target.min(max, columns);
        if matches!(self.param.continuity, Continuity::Discrete) {
            self.target = self.target.round(columns).min(max, columns);
        }
        let lerp = self.param.lerp.clamp_unit();
        let coef = if lerp >= F::ONE { F::ONE } else { F::ONE - (F::ONE - lerp).pow(dt * F::SIXTY) };
        let distance = self.value.lines_to(&self.target, columns);
        self.value = self.value.add_lines(distance * coef, columns).min(max, columns);
        if (distance * (F::ONE - coef)).abs() < F::cast_from(0.001_f64) {
            self.value = self.target;
        }
    }
}

/// What an element did with the input in this frame (see [`UiDrawer::ui_interact`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiInteraction {
    pub id: UiID,
    /// Its state, to draw it.
    pub look: UiLook,
    /// Pressed in this frame: it became the active element.
    pub pressed: bool,
    /// Released in this frame, after it was pressed.
    pub released: bool,
    /// Released over it, after it was pressed: a click. Or clicked without the mouse while focused (`Enter`, `Space`, `South`).
    pub clicked: bool,
    /// Pressed twice quickly: a double click (ex: to open a file).
    pub double_clicked: bool,
    /// Pressed with the other button: the right button of the mouse, or a long touch (ex: to open a context menu).
    pub secondary_clicked: bool,
    /// It is the focused element (see [`UiSense::focus`]).
    pub focused: bool,
    /// Focused, the direction it takes in this frame (see [`UiSense::horizontal`]).
    pub direction: Option<UiDirection>,
}
impl UiInteraction {
    /// Clicked: pressed, then released over it.
    pub fn is_clicked(&self) -> bool {
        self.clicked
    }
    /// Under the cursor: the hot element.
    pub fn is_hot(&self) -> bool {
        self.look.hot
    }
    /// Held down: the active element.
    pub fn is_down(&self) -> bool {
        self.look.active
    }
    /// The focused element.
    pub fn is_focused(&self) -> bool {
        self.focused
    }
}

/// When an element was seen.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct UiSeen {
    /// The time when it became visible.
    since: float,
    /// The last frame where it was visible.
    frame: FrameIndex,
    /// How much it is hot, from `0` to `1`: [`UiLook::hover`].
    hover: float,
    /// A number that follows a target ([`UiMemory::animate`]): ex: the knob of a switch. `None` before its first animation.
    animated: Option<float>,
}

/// What the ui remembers from one frame to the next, and its input: the hot, the active and the focused elements, since when
/// each element is visible, the scrolls, the sizes of the areas, the places of the windows, the popups...
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiMemory {
    /// The number of the frame.
    pub frame: FrameIndex,
    /// The time of the frame, in seconds.
    pub time: float,
    /// The time since the previous frame, in seconds.
    pub dt: float,
    /// The input of the frame.
    pub input: UiInput,
    /// The keys pressed since the previous frame: what a focused text reads.
    pub keys: Vec<UiKeyPress>,
    /// The element under the cursor: the last one drawn under it, at the previous frame (it is on top of the others).
    pub hot: Option<UiID>,
    /// Since when [`Self::hot`] is the hot element, in seconds: a tooltip shows after a moment.
    pub hot_since: float,
    /// The element held down, until the main button is released.
    pub active: Option<UiID>,
    /// The scrolled element under the cursor: it takes the wheel.
    pub scroll_hot: Option<UiID>,
    /// The element the fingers scroll, zoom or rotate in this frame, in pixels: see [`Self::gesture`].
    pub(crate) gesture: Option<(UiID, UiGesture)>,
    /// The scale factor of the screen: how many pixels a finger moves for a small move (`3` on many phones). Set by the drawer,
    /// `1` by default.
    pub touch_scale: float,
    /// The focused element: the one `Enter` clicks, or the text input that takes the keys. See [`UiNavigation`].
    pub focus: Option<UiID>,
    /// The focus was moved without the mouse: it is shown over the focused element ([`UiTheme::focus`]).
    pub focus_visible: bool,
    /// The text input that the keys of a [`UiVirtualKeyboard`] type in: the last one focused.
    pub text_target: Option<UiID>,
    /// How the focus moves without the mouse.
    pub navigation: UiNavigation,
    /// The device used last.
    pub device: UiDevice,
    seen: BTreeMap<UiID, UiSeen>,
    /// The scroll of each scrolled element.
    pub scrolls: BTreeMap<UiID, UiScroll>,
    /// How far the texts on several lines are scrolled ([`UiTextInput::multiline`]), in the world: only the ones that are.
    pub(crate) text_scrolls: BTreeMap<UiID, float>,
    /// What each scrolled list showed in the previous frame: to keep the same element in view when its layout changes.
    pub scroll_anchors: BTreeMap<UiID, UiScrollAnchor>,
    /// The size of each resized area or window transferred from native mode, in pixels. The size of the content of a scroll
    /// area, or of a part that opens.
    pub sizes: BTreeMap<UiID, Vec2>,
    /// Where each window was moved: the offset of its center from the center of the viewport, in pixels. The scroll of a
    /// scroll area, the camera of a viewport...
    pub positions: BTreeMap<UiID, Vec2>,
    /// The windows that are, or were, minimized or maximized. See [`UiWindow::minimizable`].
    pub windows: BTreeMap<UiID, UiWindowState>,
    /// A number kept for an element: if a part is open, the page of a list, the part of a splitter, the sorted column of a
    /// table...
    pub numbers: BTreeMap<UiID, float>,
    /// The concept of each named element drawn ([`UiDrawer::ui_name`]): to know which looks it can have, in an editor.
    pub concepts: BTreeMap<u64, UiConcept>,
    /// A text kept for the focused element: ex: what is typed in a [`UiNumberInput`] (it may not be a number yet).
    pub texts: BTreeMap<UiID, String>,
    /// The focused text: its cursor, its selection and its history.
    pub edit: Option<UiTextEdit>,
    /// A text to put in the clipboard (copied from a text input): taken by the drawer, with [`UiState::take_clipboard`].
    pub clipboard: Option<String>,
    /// The focused text asks for the text of the clipboard (`Ctrl + V`): the drawer reads it, and types it with
    /// [`UiState::paste`] before the next frame (see [`UiState::take_paste_request`]).
    pub paste: bool,
    /// The cursor of the mouse asked for by the elements in this frame ([`UiDrawer::ui_set_cursor`]): the drawer shows it.
    pub cursor: UiCursor,
    /// The popup open over the rest of the ui (a list of choices, a menu, a color picker...): drawn at the end of the frame.
    pub overlay: Option<UiOverlay>,
    /// The tooltip of the frame: drawn at the end of the frame.
    pub tooltip: Option<UiTooltip>,
    /// The short messages shown in a corner ([`UiDrawer::ui_toast`]).
    pub toasts: Vec<UiToast>,
    /// What is dragged ([`UiDrawer::ui_drag`]).
    pub drag: Option<UiDrag>,
    /// The search in the ui (`Ctrl + F`), while it is open.
    pub find: Option<UiFind>,
    /// The drop zones of the frame, and of the previous one ([`UiDrawer::ui_drop_zone`]).
    pub(crate) drops: UiDrops,
    /// The focused element takes the keys: they are consumed. Set while it is drawn.
    pub(crate) focus_keyboard: bool,
    /// The last frame with a [`UiVirtualKeyboard`].
    pub(crate) keyboard_frame: FrameIndex,
    /// Where the focused element was drawn, in pixels: its focus is drawn over it at the end of the frame.
    pub(crate) focus_rect: Option<Rect2>,
    /// The parts of the ui of the frame drawn last: they take the events received before the next one.
    pub(crate) hits: Vec<UiHit>,
    pub(crate) pointer: UiPointer,
    /// When a held direction repeats.
    repeat_at: Option<float>,
}

impl UiMemory {
    pub const fn new() -> Self {
        Self {
            frame: 0,
            time: 0.,
            dt: 0.,
            input: UiInput {
                cursor: None,
                delta: Vec2::ZERO,
                down: false,
                pressed: false,
                released: false,
                double_pressed: false,
                secondary_pressed: false,
                wheel: Vec2::ZERO,
                modifiers: KeyModifiersFlags::EMPTY,
                activate: false,
                cancel: false,
                copy: false,
                cut: false,
                undo: false,
                redo: false,
                back: false,
                forward: false,
                direction: None,
                stick: Vec2::ZERO,
            },
            keys: Vec::new(),
            hot: None,
            hot_since: 0.,
            active: None,
            scroll_hot: None,
            gesture: None,
            touch_scale: 1.,
            focus: None,
            focus_visible: false,
            text_target: None,
            navigation: UiNavigation::DEFAULT,
            device: UiDevice::Mouse,
            seen: BTreeMap::new(),
            scrolls: BTreeMap::new(),
            text_scrolls: BTreeMap::new(),
            scroll_anchors: BTreeMap::new(),
            sizes: BTreeMap::new(),
            positions: BTreeMap::new(),
            windows: BTreeMap::new(),
            numbers: BTreeMap::new(),
            concepts: BTreeMap::new(),
            texts: BTreeMap::new(),
            edit: None,
            clipboard: None,
            paste: false,
            cursor: UiCursor::Default,
            overlay: None,
            tooltip: None,
            toasts: Vec::new(),
            drag: None,
            find: None,
            drops: UiDrops::new(),
            focus_keyboard: false,
            keyboard_frame: 0,
            focus_rect: None,
            hits: Vec::new(),
            pointer: UiPointer {
                cursor: None,
                old_cursor: None,
                down: false,
                was_down: false,
                presses: 0,
                releases: 0,
                press_at: None,
                grab: None,
                lifted: false,
                touches: UiTouches::NONE,
                secondary_presses: 0,
                wheel: Vec2::ZERO,
                last_press: None,
                double: false,
                touch_since: None,
                modifiers: KeyModifiersFlags::EMPTY,
                keys: Vec::new(),
                overlay_keys: Vec::new(),
                tab: 0,
                direction: None,
                held: None,
                stick: Vec2::ZERO,
                activate: false,
                cancel: false,
                copy: false,
                cut: false,
                undo: false,
                redo: false,
                back: false,
                forward: false,
                taken: UiTaken::NONE,
            },
            repeat_at: None,
        }
    }

    /// Starts a frame at `time`, in seconds: the input of the frame is made from the events received since the previous one, and
    /// what was drawn in the previous frame becomes what takes the events. The focus moves (`Tab`, the arrows, a gamepad).
    pub fn begin_frame(&mut self, time: float) {
        self.frame += 1;
        self.dt = if self.frame == 1 { 0. } else { (time - self.time).max(0.) };
        self.time = time;
        self.begin_touches();
        // A finger pressed: where it did, whatever it did since then.
        let press_at = self.pointer.press_at.take();
        let cursor = press_at.or(self.pointer.cursor);
        // What is on top is drawn last.
        let under = |sensed: fn(&UiSense) -> bool| cursor.and_then(|cursor| self.hits.iter().rev().find(|hit| sensed(&hit.sense) && contains(hit.rect, cursor))).map(|hit| hit.id);
        let hot = self.pointer.grab.or_else(|| under(|sense| sense.click));
        let scroll_hot = under(|sense| sense.scroll);
        let over_ui = cursor.is_some_and(|cursor| self.hits.iter().any(|hit| contains(hit.rect, cursor)));
        self.pointer.grab = None;
        if hot != self.hot {
            self.hot_since = time;
        }
        (self.hot, self.scroll_hot) = (hot, scroll_hot);
        let frame = self.frame;
        self.seen.retain(|_, seen| seen.frame + 1 >= frame);
        self.cursor = UiCursor::Default;

        // `South` in a list open over the rest, and not on the focused element.
        if !self.is_list_open() {
            self.pointer.overlay_keys.clear();
        } else if std::mem::take(&mut self.pointer.activate) {
            self.pointer.overlay_keys.push(UiKeyPress::key(KeyCode::Enter));
        }
        let (is_touch, finger_since, finger_drags, scale) = (self.device == UiDevice::Touch, self.finger_since(), self.is_finger_dragging(), self.touch_scale.max(1.));
        let pointer = &mut self.pointer;
        let pressed = pointer.presses > 0 || (pointer.down && !pointer.was_down);
        let released = press_at.is_none() && (pointer.releases > 0 || (!pointer.down && pointer.was_down));
        let down = pointer.down || press_at.is_some();
        let delta = match (cursor, pointer.old_cursor) {
            (Some(cursor), Some(old)) if press_at.is_none() => cursor - old,
            _ => Vec2::ZERO,
        };
        // Twice quickly at the same place.
        let mut double_pressed = false;
        if pressed {
            let at = cursor.unwrap_or_default();
            // A finger is less precise than a mouse.
            let near = if is_touch { 24. * scale } else { 8. };
            double_pressed = pointer.last_press.is_some_and(|(when, pos)| time - when < 0.4 && (at - pos).length() < near);
            pointer.last_press = if double_pressed { None } else { Some((time, at)) };
            pointer.touch_since = finger_since.filter(|_| is_touch);
        }
        // A long touch is the other button.
        let mut secondary_pressed = pointer.secondary_presses > 0;
        if !down || finger_drags {
            pointer.touch_since = None;
        } else if let Some(since) = pointer.touch_since
            && time - since > 0.5
        {
            pointer.touch_since = None;
            secondary_pressed = true;
            // Its release is not a click.
            self.active = None;
        }
        self.input = UiInput {
            cursor,
            delta,
            down,
            pressed,
            released,
            double_pressed,
            secondary_pressed,
            wheel: pointer.wheel,
            modifiers: pointer.modifiers,
            activate: std::mem::take(&mut pointer.activate),
            cancel: std::mem::take(&mut pointer.cancel),
            copy: std::mem::take(&mut pointer.copy),
            cut: std::mem::take(&mut pointer.cut),
            undo: std::mem::take(&mut pointer.undo),
            redo: std::mem::take(&mut pointer.redo),
            back: std::mem::take(&mut pointer.back),
            forward: std::mem::take(&mut pointer.forward),
            direction: None,
            stick: pointer.stick,
        };
        self.keys = std::mem::take(&mut pointer.keys);
        pointer.old_cursor = cursor;
        pointer.was_down = down;
        // Nothing stays under a finger that left the screen.
        if released && std::mem::take(&mut pointer.lifted) {
            (pointer.cursor, pointer.old_cursor) = (None, None);
        }
        pointer.presses = 0;
        pointer.releases = 0;
        pointer.secondary_presses = 0;
        pointer.wheel = Vec2::ZERO;
        // Update before any drop targets are drawn, including targets preceding the source in a list.
        let threshold = self.drag_threshold();
        if let (Some(drag), Some(cursor)) = (&mut self.drag, self.input.cursor) {
            drag.moved |= (cursor - drag.start).length() > threshold;
            drag.pos = cursor;
        }
        // Where it would go: among the drop zones drawn last.
        self.drops.begin_frame();
        if let Some(drag) = &mut self.drag {
            drag.over = if drag.moved { self.drops.over(drag.pos) } else { None };
        }
        // An element released out of the ui.
        if !self.input.down && !self.input.released {
            self.active = None;
        }
        if !self.input.down && !self.input.released {
            self.drag = None;
        }

        // The focus, among what was drawn last.
        self.navigate();
        if (self.input.pressed && !over_ui) || (self.input.cancel && self.overlay.is_none()) {
            self.unfocus();
        }
        if self.input.cancel {
            self.overlay = None;
        }
        self.hits.clear();
        self.focus_keyboard = false;
        self.focus_rect = None;
        self.tooltip = None;
        if let Some(find) = &mut self.find {
            find.begin_frame();
        }
        let time = self.time;
        self.toasts.retain(|toast| time - toast.since < toast.duration);
        let focus = self.focus;
        self.texts.retain(|id, _| Some(*id) == focus);
    }

    /// A list is open over the rest: it takes the keys.
    fn is_list_open(&self) -> bool {
        self.overlay.as_ref().is_some_and(|overlay| !overlay.closed && matches!(overlay.kind, UiOverlayKind::List { .. }))
    }
    /// The keys pressed for the list open over the rest.
    pub(crate) fn take_overlay_keys(&mut self) -> Vec<UiKeyPress> {
        std::mem::take(&mut self.pointer.overlay_keys)
    }

    /// A text is focused, and the ui has no [`UiVirtualKeyboard`] to write in it: on a touch screen, the drawer shows the keyboard of
    /// the system.
    pub fn needs_keyboard(&self) -> bool {
        let drawn = self.keyboard_frame > 0 && self.keyboard_frame + 1 >= self.frame;
        self.focus.is_some() && self.edit.as_ref().map(|edit| edit.id) == self.focus && !drawn
    }

    /// Removes the focus.
    pub fn unfocus(&mut self) {
        self.focus = None;
        self.focus_visible = false;
        self.text_target = None;
    }

    /// A click focused the element `id`, that isn't a text: its focus isn't shown.
    pub(crate) fn focus_clicked(&mut self, id: UiID) {
        self.unfocus();
        self.focus = Some(id);
    }

    /// Moves the focus as the keys and the gamepads asked, among the elements drawn last that can be focused (in the order they
    /// were drawn).
    fn navigate(&mut self) {
        let tab = std::mem::take(&mut self.pointer.tab);
        let mut direction = self.pointer.direction.take();
        match (self.pointer.held, self.repeat_at) {
            (None, _) => self.repeat_at = None,
            (Some(_), None) => self.repeat_at = Some(self.time + self.navigation.repeat_delay),
            (Some(held), Some(at)) if self.time >= at => {
                direction = Some(held);
                self.repeat_at = Some(self.time + self.navigation.repeat_rate.max(0.01));
            }
            _ => {}
        }
        if tab != 0 && self.is_list_open() {
            self.overlay = None;
        }
        if self.is_list_open() {
            // The ones of a gamepad.
            self.pointer.overlay_keys.extend(direction.map(UiKeyPress::direction));
            return;
        }
        let focusables = || self.hits.iter().filter(|hit| hit.sense.focus);
        let current = self.focus.and_then(|focus| focusables().position(|hit| hit.id == focus));
        // The focused element is gone.
        if self.focus.is_some() && current.is_none() && !self.hits.is_empty() {
            self.focus = None;
        }
        let count = focusables().count();
        if count == 0 {
            return;
        }
        // The focused element takes it: it doesn't move the focus.
        if let Some(taken) = direction
            && current.and_then(|index| focusables().nth(index)).is_some_and(|hit| hit.sense.takes(taken))
        {
            self.input.direction = direction.take();
        }
        let mut next = None;
        if tab != 0 {
            let index = match current {
                Some(index) => (index as i64 + tab as i64).rem_euclid(count as i64) as usize,
                None if tab > 0 => 0,
                None => count - 1,
            };
            next = focusables().nth(index).map(|hit| hit.id);
        }
        if let Some(direction) = direction.map(UiDirection::to_vec2) {
            next = match current.and_then(|index| focusables().nth(index)) {
                None => focusables().next().map(|hit| hit.id),
                Some(from) => {
                    let center = from.rect.center();
                    focusables()
                        .filter(|hit| hit.id != from.id)
                        .filter_map(|hit| {
                            let delta = hit.rect.center() - center;
                            let along = delta.x * direction.x + delta.y * direction.y;
                            let across = (delta - direction * along).length();
                            (along > 0.5).then_some((along + across * 2., hit.id))
                        })
                        .min_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal))
                        .map(|(_, id)| id)
                        .or(Some(from.id))
                }
            };
        }
        if let Some(next) = next {
            self.focus = Some(next);
            self.focus_visible = true;
        }
    }

    /// The element was seen in this frame: its [`UiLook`], without the input.
    pub fn see(&mut self, id: UiID) -> UiLook {
        let (time, frame) = (self.time, self.frame);
        let seen = self.seen.entry(id).or_insert(UiSeen { since: time, frame, hover: 0., animated: None });
        seen.frame = frame;
        UiLook { id, hot: false, active: self.active == Some(id), focused: false, hover: seen.hover, visible: time - seen.since }
    }

    /// A number of the element `id` that goes toward `target`, a change of `1` taking `duration` seconds (`0`: at once): ex: the
    /// knob of a switch, from `0` (off) to `1` (on). It is at `target` the first time, and is forgotten with the element.
    pub fn animate(&mut self, id: UiID, target: float, duration: float) -> float {
        let (time, frame, dt) = (self.time, self.frame, self.dt);
        let seen = self.seen.entry(id).or_insert(UiSeen { since: time, frame, hover: 0., animated: None });
        seen.frame = frame;
        let value = match seen.animated {
            Some(value) if duration > 0. => {
                let step = dt / duration;
                value + (target - value).clamp(-step, step)
            }
            _ => target,
        };
        seen.animated = Some(value);
        value
    }

    /// For how long the element has been visible, in seconds. `0` when it wasn't drawn in the previous frame.
    pub fn visible_time(&self, id: UiID) -> float {
        match self.seen.get(&id) {
            Some(seen) if seen.frame + 1 >= self.frame => self.time - seen.since,
            _ => 0.,
        }
    }

    /// The element `id`, at `rect` in pixels (where it can be seen: clipped by its containers), reads the input. `hover_time`:
    /// see [`UiStyle::hover_time`].
    pub fn interact(&mut self, id: UiID, rect: Rect2, sense: UiSense, hover_time: float) -> UiInteraction {
        let mut look = self.see(id);
        let input = self.input;
        let visible = rect.size.x > 0. && rect.size.y > 0.;
        let over = visible && input.cursor.is_some_and(|cursor| contains(rect, cursor));
        if visible {
            self.hits.push(UiHit { id, rect, sense });
        }
        let free = self.active.is_none() || self.active == Some(id);
        let hot = sense.click && over && free && self.hot == Some(id);
        let mut interaction = UiInteraction { id, ..Default::default() };
        if hot && input.pressed {
            self.active = Some(id);
            interaction.pressed = true;
            interaction.double_clicked = input.double_pressed;
            // A click focuses what takes the keys, and removes the focus from the rest.
            if sense.keyboard {
                self.focus = Some(id);
                self.focus_visible = false;
            } else if sense.horizontal || sense.vertical {
                self.focus_clicked(id);
            } else if !sense.keep_focus {
                self.unfocus();
            }
        }
        interaction.secondary_clicked = hot && input.secondary_pressed;
        let mut active = self.active == Some(id);
        if active && input.released {
            interaction.released = true;
            interaction.clicked = hot;
            self.active = None;
            active = false;
        }
        // Without the mouse: the focused element is clicked by `Enter`, `Space` or `South`.
        let focused = sense.focus && self.focus == Some(id);
        if focused {
            if input.activate && !sense.keyboard {
                interaction.pressed = true;
                interaction.released = true;
                interaction.clicked = true;
            }
            if sense.keyboard {
                self.focus_keyboard = true;
                self.text_target = Some(id);
            }
            if self.focus_visible && visible {
                self.focus_rect = Some(rect);
            }
            interaction.direction = input.direction.filter(|direction| sense.takes(*direction));
        }
        interaction.focused = focused;
        // The hover follows the hot state.
        let shown = hot || active || (focused && self.focus_visible);
        let (dt, frame) = (self.dt, self.frame);
        let seen = self.seen.entry(id).or_insert(UiSeen { since: self.time, frame, hover: 0., animated: None });
        let step = if hover_time > 0. { dt / hover_time } else { 1. };
        seen.hover = if shown { (seen.hover + step).min(1.) } else { (seen.hover - step).max(0.) };
        look.hot = hot;
        look.active = active;
        look.focused = focused && self.focus_visible;
        look.hover = seen.hover;
        interaction.look = look;
        interaction
    }

    /// Asks to go in `direction` at the next frame, as with a key of [`UiNavigation::directions`]: ex: a text on one line gives the
    /// arrows up and down to the navigation.
    pub fn navigate_to(&mut self, direction: UiDirection) {
        self.pointer.direction = Some(direction);
    }
    /// Types `key` in the focused text input (or in [`Self::text_target`]) at the next frame: a key of a [`UiVirtualKeyboard`].
    pub fn type_key(&mut self, key: UiKeyPress) {
        let direction = key.direction.or(self.navigation.direction(key.code));
        self.pointer.keys.push(UiKeyPress { direction, ..key });
    }

    /// The cursor is over a part of the ui of the frame drawn last that reacts to `sense`.
    pub fn is_over(&self, sense: UiSense) -> bool {
        self.pointer.cursor.is_some_and(|cursor| {
            self.hits.iter().any(|hit| ((sense.click && hit.sense.click) || (sense.scroll && hit.sense.scroll)) && contains(hit.rect, cursor))
        })
    }
    /// The cursor is over the ui of the frame drawn last: a click there is for the ui.
    pub fn is_hovered(&self) -> bool {
        self.pointer.cursor.is_some_and(|cursor| self.hits.iter().any(|hit| contains(hit.rect, cursor)))
    }
    /// Something of the ui drawn last can be focused.
    fn is_focusable(&self) -> bool {
        self.hits.iter().any(|hit| hit.sense.focus)
    }

    /// Reads an event: the mouse, the touches, the keys, the gamepads. Gives `true` if the ui takes it (based on the ui of the
    /// frame drawn last): a click on a button, the wheel over a list, a key typed in a text input... What it took when it went down,
    /// it also takes when it goes up.
    pub fn consumes(&mut self, event: &AppEventAction) -> bool {
        let reads = self.reads(event);
        let taken = &mut self.pointer.taken;
        match event {
            AppEventAction::Mouse(MouseEvent::Click(click)) => UiTaken::takes(&mut taken.mouse, click.button, click.state.is_down(), click.repeat.is_repeated(), reads),
            AppEventAction::Key(key) => UiTaken::takes(&mut taken.keys, key.code, key.state.is_down(), key.repeat.is_repeated(), reads),
            #[cfg(feature = "gamepad")]
            AppEventAction::Gamepad(GamepadEvent { id, kind: GamepadEventKind::Button(button) }) => {
                UiTaken::takes(&mut taken.gamepads, (*id, button.button), button.state.is_down(), false, reads)
            }
            _ => reads,
        }
    }

    fn reads(&mut self, event: &AppEventAction) -> bool {
        match event {
            AppEventAction::Mouse(MouseEvent::Move(pos)) => {
                self.pointer.cursor = Some(*pos);
                self.active.is_some()
            }
            AppEventAction::Mouse(MouseEvent::Focus(inside)) => {
                if !inside {
                    self.pointer.cursor = None;
                }
                false
            }
            AppEventAction::Mouse(MouseEvent::Wheel(wheel)) => {
                // MouseWheel is already normalized to lines by the platform.
                self.pointer.wheel += wheel.delta;
                self.is_over(UiSense::SCROLL)
            }
            AppEventAction::Mouse(MouseEvent::Click(click)) => {
                self.device = UiDevice::Mouse;
                let consumed = self.is_over(UiSense::CLICK) || self.active.is_some();
                match click.button {
                    MouseButton::Left => self.press(click.state.is_down()),
                    MouseButton::Right if click.state.is_down() => self.pointer.secondary_presses += 1,
                    MouseButton::Back if click.state.is_down() => self.pointer.back = true,
                    MouseButton::Forward if click.state.is_down() => self.pointer.forward = true,
                    _ => {}
                }
                consumed
            }
            AppEventAction::Touch(touch) => self.touch(touch),
            AppEventAction::Gesture(gesture) => self.app_gesture(gesture),
            AppEventAction::Window(WindowEvent::Focus(false)) => {
                self.cancel_touches();
                false
            }
            AppEventAction::Key(key) => self.key(key),
            AppEventAction::KeyModifiers(modifiers) => {
                self.pointer.modifiers = *modifiers;
                false
            }
            AppEventAction::Clipboard(clipboard) if self.focus_keyboard => {
                match clipboard {
                    ClipboardEvent::Paste(text) => self.pointer.keys.push(UiKeyPress::text(text.as_str())),
                    // Not a text.
                    ClipboardEvent::PasteImage(_) => return false,
                    ClipboardEvent::Copy => self.pointer.copy = true,
                    ClipboardEvent::Cut => self.pointer.cut = true,
                }
                true
            }
            AppEventAction::Action(ActionEvent::Undo) if self.focus_keyboard => {
                self.pointer.undo = true;
                true
            }
            AppEventAction::Action(ActionEvent::Redo) if self.focus_keyboard => {
                self.pointer.redo = true;
                true
            }
            #[cfg(feature = "gamepad")]
            AppEventAction::Gamepad(gamepad) => self.gamepad(gamepad),
            _ => false,
        }
    }

    /// A key: typed in the focused text input, or it moves the focus.
    fn key(&mut self, key: &KeyEvent) -> bool {
        self.device = UiDevice::Keyboard;
        self.pointer.modifiers = key.modifiers;
        let down = key.state.is_down();
        let shortcut = key.modifiers.is_control() || key.modifiers.is_super();
        let direction = self.navigation.direction(key.code);
        if self.find_key(key, Self::letter(key) == Some('f'), !self.seen.is_empty()) {
            return true;
        }
        if self.is_list_open() && (!shortcut || key.modifiers.is_alt()) {
            // `Enter` held down since it opened the list doesn't choose.
            let choose = matches!(key.code, KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space);
            if down && (!choose || key.repeat.is_not_repeated()) {
                match key.code {
                    KeyCode::Escape => self.pointer.cancel = true,
                    KeyCode::Tab => self.pointer.tab += if key.modifiers.is_shift() { -1 } else { 1 },
                    _ => self.pointer.overlay_keys.push(UiKeyPress { code: key.code, modifiers: key.modifiers, text: key.text.clone(), direction }),
                }
            }
            return true;
        }
        // The focused element takes directions (a slider, a carousel): not a text, a letter is a direction too.
        let sense = self.hits.iter().find(|hit| Some(hit.id) == self.focus).map_or(UiSense::NONE, |hit| hit.sense);
        if let Some(asked) = direction
            && (sense.horizontal || sense.vertical)
            && (sense.takes(asked) || self.navigation.keyboard)
            && !shortcut
            && !key.modifiers.is_alt()
        {
            if down {
                self.pointer.direction = direction;
            }
            return true;
        }
        if self.focus_keyboard {
            // Copy, cut, paste, undo, redo and select all: for the text, whatever the app does with the key.
            if let Some(edit) = Self::text_shortcut(key) {
                if down {
                    match edit {
                        UiTextShortcut::Copy => self.pointer.copy = true,
                        UiTextShortcut::Cut => self.pointer.cut = true,
                        UiTextShortcut::Paste => self.paste = true,
                        UiTextShortcut::Undo => self.pointer.undo = true,
                        UiTextShortcut::Redo => self.pointer.redo = true,
                        // `A` as the text reads it, wherever it is on the keyboard.
                        UiTextShortcut::SelectAll => self.pointer.keys.push(UiKeyPress { code: KeyCode::A, modifiers: key.modifiers, text: None, direction: None }),
                    }
                }
                return true;
            }
            // The other shortcuts go through, for the app (save, quit...). Not the ones that move in a text.
            let text_shortcut = matches!(key.code, KeyCode::Left | KeyCode::Right | KeyCode::Up | KeyCode::Down | KeyCode::Backspace | KeyCode::Delete | KeyCode::Home | KeyCode::End);
            if shortcut && !text_shortcut && !key.modifiers.is_alt() {
                return false;
            }
            if down {
                match key.code {
                    KeyCode::Escape => self.pointer.cancel = true,
                    KeyCode::Tab if self.navigation.keyboard => self.pointer.tab += if key.modifiers.is_shift() { -1 } else { 1 },
                    _ => self.pointer.keys.push(UiKeyPress { code: key.code, modifiers: key.modifiers, text: key.text.clone(), direction }),
                }
            }
            return true;
        }
        // Back and forward in a history: noted, but not consumed (nothing says an element uses them).
        let back = matches!(key.key, Key::Named(KeyNamed::BrowserBack | KeyNamed::GoBack)) || (key.modifiers.is_alt() && key.code == KeyCode::Left);
        let forward = matches!(key.key, Key::Named(KeyNamed::BrowserForward)) || (key.modifiers.is_alt() && key.code == KeyCode::Right);
        if back || forward {
            if down {
                self.pointer.back |= back;
                self.pointer.forward |= forward;
            }
            return false;
        }
        if !self.navigation.keyboard || shortcut {
            return false;
        }
        let focused = self.focus.is_some();
        match key.code {
            KeyCode::Tab if self.is_focusable() => {
                if down {
                    self.pointer.tab += if key.modifiers.is_shift() { -1 } else { 1 };
                }
                true
            }
            _ if direction.is_some() && focused => {
                if down {
                    self.pointer.direction = direction;
                }
                true
            }
            KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space if focused && self.focus_visible => {
                if down && key.repeat.is_not_repeated() {
                    self.pointer.activate = true;
                }
                true
            }
            KeyCode::Escape if focused || self.overlay.is_some() => {
                if down {
                    self.pointer.cancel = true;
                }
                true
            }
            _ => false,
        }
    }

    /// The letter of a key, in lower case: the one of the layout of the keyboard (its [`KeyEvent::key`]: `Z` on the key `W` of
    /// an azerty keyboard), else the one of its place ([`KeyEvent::code`]).
    fn letter(key: &KeyEvent) -> Option<char> {
        if let Key::Text(text) = &key.key
            && let Some(c) = text.chars().next().filter(char::is_ascii_alphabetic)
        {
            return Some(c.to_ascii_lowercase());
        }
        Some(match key.code {
            KeyCode::A => 'a',
            KeyCode::C => 'c',
            KeyCode::F => 'f',
            KeyCode::V => 'v',
            KeyCode::X => 'x',
            KeyCode::Y => 'y',
            KeyCode::Z => 'z',
            _ => return None,
        })
    }
    /// The shortcut of a text of `key`: `Ctrl` (`Cmd` on macOS) and `C`, `X`, `V`, `Z`, `Y`, `Shift + Z`, `A`. And the old ones:
    /// `Ctrl + Insert`, `Shift + Insert`, `Shift + Delete`.
    fn text_shortcut(key: &KeyEvent) -> Option<UiTextShortcut> {
        let modifiers = key.modifiers;
        let command = (modifiers.is_control() || modifiers.is_super()) && !modifiers.is_alt();
        let shift = modifiers.is_shift();
        match (key.code, Self::letter(key)) {
            (KeyCode::Insert, _) if command && !shift => Some(UiTextShortcut::Copy),
            (KeyCode::Insert, _) if shift && !command => Some(UiTextShortcut::Paste),
            (KeyCode::Delete, _) if shift && !command => Some(UiTextShortcut::Cut),
            _ if !command => None,
            (_, Some('c')) => Some(UiTextShortcut::Copy),
            (_, Some('x')) => Some(UiTextShortcut::Cut),
            (_, Some('v')) => Some(UiTextShortcut::Paste),
            (_, Some('z')) if shift => Some(UiTextShortcut::Redo),
            (_, Some('z')) => Some(UiTextShortcut::Undo),
            (_, Some('y')) => Some(UiTextShortcut::Redo),
            (_, Some('a')) => Some(UiTextShortcut::SelectAll),
            _ => None,
        }
    }

    /// A gamepad: the d-pad and the left stick move the focus, `South` clicks, `East` goes back.
    #[cfg(feature = "gamepad")]
    fn gamepad(&mut self, event: &GamepadEvent) -> bool {
        if !self.navigation.gamepad {
            return false;
        }
        let focusable = self.is_focusable();
        let pointer = &mut self.pointer;
        match event.kind {
            GamepadEventKind::Button(button) => {
                self.device = UiDevice::Gamepad;
                let down = button.state.is_down();
                let direction = match button.button {
                    GamepadButton::DPadUp => Some(UiDirection::Up),
                    GamepadButton::DPadDown => Some(UiDirection::Down),
                    GamepadButton::DPadLeft => Some(UiDirection::Left),
                    GamepadButton::DPadRight => Some(UiDirection::Right),
                    _ => None,
                };
                if let Some(direction) = direction {
                    if down {
                        pointer.direction = Some(direction);
                        pointer.held = Some(direction);
                        self.repeat_at = None;
                    } else if pointer.held == Some(direction) {
                        pointer.held = None;
                    }
                    return focusable;
                }
                match button.button {
                    GamepadButton::South if self.focus.is_some() => {
                        if down {
                            pointer.activate = true;
                        }
                        true
                    }
                    GamepadButton::East if self.focus.is_some() || self.overlay.is_some() => {
                        if down {
                            pointer.cancel = true;
                        }
                        true
                    }
                    _ => false,
                }
            }
            GamepadEventKind::Axis(axis) => {
                match axis.axis {
                    GamepadAxis::LeftStickX => pointer.stick.x = axis.value,
                    // The pixels go down.
                    GamepadAxis::LeftStickY => pointer.stick.y = -axis.value,
                    _ => return false,
                }
                let threshold = self.navigation.stick_threshold;
                let stick = pointer.stick;
                let direction = if stick.x.abs() >= stick.y.abs() {
                    if stick.x > threshold { Some(UiDirection::Right) } else if stick.x < -threshold { Some(UiDirection::Left) } else { None }
                } else if stick.y > threshold {
                    Some(UiDirection::Down)
                } else if stick.y < -threshold {
                    Some(UiDirection::Up)
                } else {
                    None
                };
                match direction {
                    Some(direction) if pointer.held != Some(direction) => {
                        self.device = UiDevice::Gamepad;
                        pointer.direction = Some(direction);
                        pointer.held = Some(direction);
                        self.repeat_at = None;
                    }
                    None => pointer.held = None,
                    _ => {}
                }
                focusable && self.focus.is_some()
            }
            _ => false,
        }
    }

    pub(crate) fn press(&mut self, down: bool) {
        if down && !self.pointer.down {
            self.pointer.presses += 1;
        } else if !down && self.pointer.down {
            self.pointer.releases += 1;
        }
        self.pointer.down = down;
    }
}

/// `point` is in `rect` (its max edges excluded).
pub(crate) fn contains(rect: Rect2, point: Vec2) -> bool {
    let (min, max) = (rect.pos, rect.pos + rect.size);
    point.x >= min.x && point.y >= min.y && point.x < max.x && point.y < max.y
}

#[cfg(test)]
mod tests {
    use super::*;
    use hexga_utils::button::prelude::*;

    fn click(state: ButtonState) -> AppEventAction {
        AppEventAction::Mouse(MouseEvent::Click(MouseClick { button: MouseButton::Left, state, repeat: ButtonRepeat::NotRepeated }))
    }

    #[test]
    fn a_drag_moves_before_targets_are_drawn_on_the_release_frame() {
        let mut memory = UiMemory::new();
        memory.consumes(&AppEventAction::Mouse(MouseEvent::Move(vec2(10., 10.))));
        memory.consumes(&click(ButtonState::Down));
        memory.begin_frame(0.);
        memory.drag = Some(UiDrag { source: UiID(7), start: vec2(10., 10.), ..Default::default() });
        memory.consumes(&AppEventAction::Mouse(MouseEvent::Move(vec2(100., 10.))));
        memory.consumes(&click(ButtonState::Up));
        memory.begin_frame(0.1);
        assert!(memory.input.released);
        assert!(memory.drag.unwrap().moved);
        // A drop target can now accept it without first drawing the source row.
        memory.begin_frame(0.2);
        assert!(memory.drag.is_none());
    }

    #[test]
    fn a_release_is_for_the_one_that_got_the_press() {
        let mut memory = UiMemory::new();
        let hits = vec![UiHit { id: UiID(1), rect: Rect2::new(Vec2::ZERO, Vec2::splat(20.)), sense: UiSense::COVER }];
        let move_to = |x| AppEventAction::Mouse(MouseEvent::Move(vec2(x, 10.)));
        memory.hits = hits;
        // Pressed on a panel (nothing is active), released over the game: the game doesn't see any of them.
        memory.consumes(&move_to(10.));
        assert!(memory.consumes(&click(ButtonState::Down)));
        memory.consumes(&move_to(100.));
        assert!(memory.consumes(&click(ButtonState::Up)));
        // Pressed in the game, released over the panel: the game sees both.
        assert!(!memory.consumes(&click(ButtonState::Down)));
        memory.consumes(&move_to(10.));
        assert!(!memory.consumes(&click(ButtonState::Up)));
        // The same for a key, when a text is focused while it is held.
        let key_up = |code| match key_down(code, "", KeyModifiersFlags::EMPTY) {
            AppEventAction::Key(key) => AppEventAction::Key(KeyEvent { state: ButtonState::Up, ..key }),
            event => event,
        };
        assert!(!press(&mut memory, KeyCode::W));
        memory.focus_keyboard = true;
        assert!(press(&mut memory, KeyCode::X));
        assert!(!memory.consumes(&key_up(KeyCode::W)));
        memory.focus_keyboard = false;
        assert!(memory.consumes(&key_up(KeyCode::X)));
    }

    #[test]
    fn a_click_is_a_press_then_a_release_over_the_same_element() {
        let mut memory = UiMemory::new();
        let button = UiID(7);
        let rect = rect2(10., 10., 20., 20.);
        memory.consumes(&AppEventAction::Mouse(MouseEvent::Move(vec2(15., 15.))));
        memory.begin_frame(0.);
        // The first frame: not hot yet (nothing was drawn before).
        assert!(!memory.interact(button, rect, UiSense::CLICK, 0.).is_hot());
        // The click is taken by the ui: the button was drawn under the cursor.
        assert!(memory.consumes(&click(ButtonState::Down)));
        memory.begin_frame(0.1);
        let pressed = memory.interact(button, rect, UiSense::CLICK, 0.);
        assert!(pressed.is_hot() && pressed.pressed && pressed.is_down());
        assert!(memory.consumes(&click(ButtonState::Up)));
        memory.begin_frame(0.2);
        assert!(memory.interact(button, rect, UiSense::CLICK, 0.).is_clicked());
        assert_eq!(memory.active, None);
        // Elsewhere, the clicks are for the app.
        memory.consumes(&AppEventAction::Mouse(MouseEvent::Move(vec2(100., 15.))));
        assert!(!memory.consumes(&click(ButtonState::Down)));
    }

    #[test]
    fn an_element_is_visible_since_it_was_drawn() {
        let mut memory = UiMemory::new();
        memory.begin_frame(1.);
        memory.see(UiID(1));
        memory.begin_frame(1.5);
        assert_eq!(memory.see(UiID(1)).visible, 0.5);
        // Not drawn for a frame: visible again from now.
        memory.begin_frame(2.);
        memory.begin_frame(2.5);
        assert_eq!(memory.visible_time(UiID(1)), 0.);
        assert_eq!(memory.see(UiID(1)).visible, 0.);
    }

    #[test]
    fn a_scroll_follows_its_target() {
        let mut scroll = UiScroll::new(UiScrollParam::DEFAULT.with_lerp(1.));
        scroll.scroll_to(UiScrollPos::at(50)).update(1. / 60., UiScrollPos::at(20), 1);
        assert_eq!(scroll.value, UiScrollPos::at(20));
        let mut discrete = UiScroll::new(UiScrollParam::DEFAULT.with_continuity(Continuity::Discrete).with_lerp(0.5));
        discrete.scroll_to(UiScrollPos::new(2, 0.6)).update(1. / 60., UiScrollPos::at(10), 1);
        assert_eq!(discrete.target, UiScrollPos::at(3));
        assert_eq!(discrete.shown(1), UiScrollPos::at(2));
    }

    #[test]
    fn a_scroll_in_double_precision() {
        let mut scroll = UiScroll::<f64>::new(UiScrollParam::DEFAULT);
        assert_eq!((scroll.param.lerp, scroll.param.step), (0.25, 3.));
        scroll.scroll_to(UiScrollPos::at(8)).update(1. / 60., UiScrollPos::at(20), 1);
        assert_eq!(scroll.value.index, 2);
        assert!(scroll.value.fract.abs() < 1e-9);
    }

    #[test]
    fn a_position_stays_precise_far_in_a_list() {
        // An `f32` alone only has steps of 0.0625 lines there.
        let far = UiScrollPos::<usize, f32>::at(10_000_000).add_lines(0.25, 1);
        assert_eq!(far, UiScrollPos::new(10_000_000, 0.25));
        assert_eq!(far.lines_to(&UiScrollPos::new(10_000_003, 0.5), 1), 3.25);
        assert_eq!(UiScrollPos::new(10_000_003, 0.5).lines_to(&far, 1), -3.25);
    }

    #[test]
    fn a_position_is_an_element_whatever_the_columns() {
        let pos = UiScrollPos::<usize, f32>::new(14, 0.5);
        // The element 14 is on the line 2 with 7 columns, and on the line 4 with 3.
        assert_eq!((pos.line(7), pos.line(3)), (2, 4));
        // Moved by lines, it keeps its column.
        assert_eq!(pos.add_lines(1.75, 3), UiScrollPos::new(20, 0.25));
        assert_eq!(pos.add_lines(-0.75, 3), UiScrollPos::new(11, 0.75));
        // Not before the start of the list.
        assert_eq!(pos.add_lines(-10., 3), UiScrollPos::new(2, 0.));
        assert_eq!(UiScrollPos::<usize, f32>::new(5, 0.5).round(1), UiScrollPos::at(6));
        assert_eq!(UiScrollPos::<usize, f32>::at(usize::MAX).min(UiScrollPos::at(100), 1), UiScrollPos::at(100));
    }

    #[test]
    fn a_shifted_scroll_keeps_its_animation() {
        let mut scroll = UiScroll::<f32>::new(UiScrollParam::DEFAULT);
        scroll.value = UiScrollPos::at(10);
        scroll.scroll_to(UiScrollPos::at(40));
        scroll.shift(5.5, 1);
        assert_eq!((scroll.value, scroll.target), (UiScrollPos::new(15, 0.5), UiScrollPos::new(45, 0.5)));
        // Still on its way.
        assert_eq!(scroll.value.lines_to(&scroll.target, 1), 30.);
    }

    /// `code` pressed with `modifiers`, typing the letter `key` of the layout.
    fn key_down(code: KeyCode, key: &str, modifiers: KeyModifiersFlags) -> AppEventAction {
        AppEventAction::Key(KeyEvent {
            code,
            state: KeyState::Down,
            modifiers,
            repeat: ButtonRepeat::NotRepeated,
            key: Key::Text(key.into()),
            location: KeyLocation::Standard,
            text: None,
        })
    }

    #[test]
    fn a_focused_text_takes_its_shortcuts_by_the_letters_of_the_layout() {
        let mut memory = UiMemory::new();
        memory.focus_keyboard = true;
        let control = KeyModifiersFlags::Control;
        assert!(memory.consumes(&key_down(KeyCode::C, "c", control)));
        assert!(memory.consumes(&key_down(KeyCode::V, "v", control)));
        // The key `W` of an azerty keyboard is its `Z`.
        assert!(memory.consumes(&key_down(KeyCode::W, "z", control)));
        assert!(memory.paste);
        // Not a shortcut of a text: for the app.
        assert!(!memory.consumes(&key_down(KeyCode::A, "q", control)));
        memory.begin_frame(0.);
        assert!(memory.input.copy && memory.input.undo && !memory.input.cut);
    }

    /// Two buttons side by side, then an element that reacts to `sense` under them.
    fn draw_three(memory: &mut UiMemory, time: float, sense: UiSense) -> UiInteraction {
        memory.begin_frame(time);
        memory.interact(UiID(1), rect2(0., 0., 20., 20.), UiSense::CLICK, 0.);
        memory.interact(UiID(2), rect2(40., 0., 20., 20.), UiSense::CLICK, 0.);
        memory.interact(UiID(3), rect2(0., 40., 20., 20.), sense, 0.)
    }
    fn press(memory: &mut UiMemory, code: KeyCode) -> bool {
        memory.consumes(&key_down(code, "", KeyModifiersFlags::EMPTY))
    }

    #[test]
    fn the_keys_of_the_directions_move_the_focus() {
        let mut memory = UiMemory::new();
        draw_three(&mut memory, 0., UiSense::CLICK);
        // Nothing is focused: for the app.
        assert!(!press(&mut memory, KeyCode::D));
        memory.focus = Some(UiID(1));
        for (time, (code, focus)) in [(KeyCode::Right, 2), (KeyCode::A, 1), (KeyCode::S, 3), (KeyCode::Up, 1), (KeyCode::D, 2)].into_iter().enumerate() {
            assert!(press(&mut memory, code));
            draw_three(&mut memory, time as float, UiSense::CLICK);
            assert_eq!(memory.focus, Some(UiID(focus)), "{code:?}");
        }
        // Other keys.
        memory.navigation.directions = DpadActions::arrows();
        assert!(!press(&mut memory, KeyCode::A));
        assert!(press(&mut memory, KeyCode::Left));
    }

    #[test]
    fn a_focused_element_takes_its_directions() {
        for sense in [UiSense::PAGES, UiSense { horizontal: true, ..UiSense::FIELD }] {
            let mut memory = UiMemory::new();
            draw_three(&mut memory, 0., sense);
            memory.focus = Some(UiID(3));
            for (code, direction) in [(KeyCode::Right, UiDirection::Right), (KeyCode::A, UiDirection::Left)] {
                assert!(press(&mut memory, code));
                assert_eq!(draw_three(&mut memory, 1., sense).direction, Some(direction));
                assert_eq!(memory.focus, Some(UiID(3)));
            }
            // Only once.
            assert_eq!(draw_three(&mut memory, 1., sense).direction, None);
            // The others move the focus.
            press(&mut memory, KeyCode::W);
            assert_eq!(draw_three(&mut memory, 1., sense).direction, None);
            assert_eq!(memory.focus, Some(UiID(1)));
        }
    }

    #[test]
    fn a_click_focuses_an_element_with_directions() {
        let mut memory = UiMemory::new();
        memory.consumes(&AppEventAction::Mouse(MouseEvent::Move(vec2(5., 45.))));
        draw_three(&mut memory, 0., UiSense::PAGES);
        memory.consumes(&click(ButtonState::Down));
        assert!(draw_three(&mut memory, 0.1, UiSense::PAGES).pressed);
        assert_eq!((memory.focus, memory.focus_visible), (Some(UiID(3)), false));
    }

    #[test]
    fn a_letter_of_a_direction_is_typed_in_a_text() {
        let mut memory = UiMemory::new();
        draw_three(&mut memory, 0., UiSense::FIELD);
        memory.focus = Some(UiID(3));
        draw_three(&mut memory, 0.1, UiSense::FIELD);
        assert!(press(&mut memory, KeyCode::D));
        assert_eq!(draw_three(&mut memory, 0.2, UiSense::FIELD).direction, None);
        assert_eq!((memory.keys.len(), memory.keys[0].code), (1, KeyCode::D));
        assert_eq!(memory.focus, Some(UiID(3)));
    }

    #[test]
    fn back_and_forward_are_seen_but_not_consumed() {
        let mut memory = UiMemory::new();
        assert!(!memory.consumes(&key_down(KeyCode::Left, "", KeyModifiersFlags::Alt)));
        memory.consumes(&AppEventAction::Mouse(MouseEvent::Click(MouseClick { button: MouseButton::Forward, state: ButtonState::Down, repeat: ButtonRepeat::NotRepeated })));
        memory.begin_frame(0.);
        assert!(memory.input.back && memory.input.forward);
        memory.begin_frame(0.1);
        assert!(!memory.input.back);
    }
}

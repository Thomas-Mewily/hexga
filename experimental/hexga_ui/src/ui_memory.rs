//! What the ui remembers from one frame to the next: the input, the hot and the active elements, since when each element is
//! visible, the scrolls, the sizes of the areas and the places of the windows.
use super::*;
use std::collections::BTreeMap;

/// The main button (the left button of the mouse, or a finger) in a frame, made from the events: see [`UiMemory::input`].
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
    /// How much the wheel of the mouse turned since the previous frame, in lines (`y` is positive up).
    pub wheel: Vec2,
}

/// The pointer between two frames: updated by the events.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct UiPointer {
    cursor: Option<Vec2>,
    /// Where the cursor was at the previous frame.
    old_cursor: Option<Vec2>,
    down: bool,
    was_down: bool,
    presses: u32,
    releases: u32,
    wheel: Vec2,
}

/// What a part of the ui reacts to: it then takes the events over it (see [`UiMemory::consumes`]).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiSense {
    /// Clicks and touches: a button, a panel (they don't go through it).
    pub click: bool,
    /// The wheel of the mouse: a scrolled list.
    pub scroll: bool,
}
impl UiSense {
    pub const NONE: Self = Self { click: false, scroll: false };
    pub const CLICK: Self = Self { click: true, scroll: false };
    pub const SCROLL: Self = Self { click: false, scroll: true };
}

/// A part of the ui of a frame, in pixels: the events over it are consumed in the next frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiHit {
    pub id: UiId,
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

/// The scroll of an element: where it is, in elements, on both axes (a grid scrolls by rows and by columns). Get and set it with
/// [`UiDrawer::ui_scroll`] and [`UiDrawer::ui_set_scroll`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiScroll<F: Float = float> {
    /// Where it is: the index of the first element shown, with the part of it scrolled out.
    pub value: Vector2<F>,
    /// Where it goes: [`Self::value`] follows it, as [`UiScrollParam::lerp`] says.
    pub target: Vector2<F>,
    pub param: UiScrollParam<F>,
}
impl<F: Float> UiScroll<F> {
    pub const fn new(param: UiScrollParam<F>) -> Self {
        Self { value: Vector2::ZERO, target: Vector2::ZERO, param }
    }
    /// Goes to `target`, smoothly.
    pub fn scroll_to(&mut self, target: Vector2<F>) -> &mut Self {
        self.target = target;
        self
    }
    /// Is at `value` at once.
    pub fn jump_to(&mut self, value: Vector2<F>) -> &mut Self {
        self.target = value;
        self.value = value;
        self
    }
    /// What is shown: [`Self::value`], rounded with [`Continuity::Discrete`].
    pub fn shown(&self) -> Vector2<F> {
        match self.param.continuity {
            Continuity::Discrete => self.value.round(),
            Continuity::Continuous => self.value,
        }
    }
    /// Keeps the target between `0` and `max`, and moves the value toward it, after `dt` seconds.
    pub fn update(&mut self, dt: F, max: Vector2<F>) {
        let clamp = |v: Vector2<F>| vector2(v.x.clamp(F::ZERO, max.x.max(F::ZERO)), v.y.clamp(F::ZERO, max.y.max(F::ZERO)));
        self.target = clamp(self.target);
        if matches!(self.param.continuity, Continuity::Discrete) {
            self.target = self.target.round();
        }
        let lerp = self.param.lerp.clamp_unit();
        let coef = if lerp >= F::ONE { F::ONE } else { F::ONE - (F::ONE - lerp).pow(dt * F::SIXTY) };
        self.value = clamp(self.value + (self.target - self.value) * coef);
        if (self.target - self.value).length() < F::cast_from(0.001_f64) {
            self.value = self.target;
        }
    }
}

/// What an element did with the input in this frame (see [`UiDrawer::ui_interact`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiInteraction {
    pub id: UiId,
    /// Its state, to draw it.
    pub look: UiLook,
    /// Pressed in this frame: it became the active element.
    pub pressed: bool,
    /// Released in this frame, after it was pressed.
    pub released: bool,
    /// Released over it, after it was pressed: a click.
    pub clicked: bool,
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

/// What the ui remembers from one frame to the next, and its input: the hot and the active elements, since when each element is
/// visible, the scrolls, the sizes of the areas and the places of the windows.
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
    /// The element under the cursor: the last one drawn under it, at the previous frame (it is on top of the others).
    pub hot: Option<UiId>,
    hot_next: Option<UiId>,
    /// The element held down, until the main button is released.
    pub active: Option<UiId>,
    /// The scrolled element under the cursor: it takes the wheel.
    pub scroll_hot: Option<UiId>,
    scroll_hot_next: Option<UiId>,
    seen: BTreeMap<UiId, UiSeen>,
    /// The scroll of each scrolled element.
    pub scrolls: BTreeMap<UiId, UiScroll>,
    /// The size of each resized area, in pixels.
    pub sizes: BTreeMap<UiId, Vec2>,
    /// Where each window was moved: the offset of its center from the center of the viewport, in pixels.
    pub positions: BTreeMap<UiId, Vec2>,
    /// The parts of the ui of the frame drawn last: they take the events received before the next one.
    hits: Vec<UiHit>,
    pointer: UiPointer,
}

impl UiMemory {
    pub const fn new() -> Self {
        Self {
            frame: 0,
            time: 0.,
            dt: 0.,
            input: UiInput { cursor: None, delta: Vec2::ZERO, down: false, pressed: false, released: false, wheel: Vec2::ZERO },
            hot: None,
            hot_next: None,
            active: None,
            scroll_hot: None,
            scroll_hot_next: None,
            seen: BTreeMap::new(),
            scrolls: BTreeMap::new(),
            sizes: BTreeMap::new(),
            positions: BTreeMap::new(),
            hits: Vec::new(),
            pointer: UiPointer { cursor: None, old_cursor: None, down: false, was_down: false, presses: 0, releases: 0, wheel: Vec2::ZERO },
        }
    }

    /// Starts a frame at `time`, in seconds: the input of the frame is made from the events received since the previous one, and
    /// what was drawn in the previous frame becomes what takes the events.
    pub fn begin_frame(&mut self, time: float) {
        self.frame += 1;
        self.dt = if self.frame == 1 { 0. } else { (time - self.time).max(0.) };
        self.time = time;
        self.hot = self.hot_next.take();
        self.scroll_hot = self.scroll_hot_next.take();
        self.hits.clear();
        let frame = self.frame;
        self.seen.retain(|_, seen| seen.frame + 1 >= frame);

        let pointer = &mut self.pointer;
        let pressed = pointer.presses > 0 || (pointer.down && !pointer.was_down);
        let released = pointer.releases > 0 || (!pointer.down && pointer.was_down);
        let delta = match (pointer.cursor, pointer.old_cursor) {
            (Some(cursor), Some(old)) => cursor - old,
            _ => Vec2::ZERO,
        };
        self.input = UiInput { cursor: pointer.cursor, delta, down: pointer.down, pressed, released, wheel: pointer.wheel };
        pointer.old_cursor = pointer.cursor;
        pointer.was_down = pointer.down;
        pointer.presses = 0;
        pointer.releases = 0;
        pointer.wheel = Vec2::ZERO;
        // An element released out of the ui.
        if !self.input.down && !self.input.released {
            self.active = None;
        }
    }

    /// The element was seen in this frame: its [`UiLook`], without the input.
    pub fn see(&mut self, id: UiId) -> UiLook {
        let (time, frame) = (self.time, self.frame);
        let seen = self.seen.entry(id).or_insert(UiSeen { since: time, frame, hover: 0., animated: None });
        seen.frame = frame;
        UiLook { id, hot: false, active: self.active == Some(id), hover: seen.hover, visible: time - seen.since }
    }

    /// A number of the element `id` that goes toward `target`, a change of `1` taking `duration` seconds (`0`: at once): ex: the
    /// knob of a switch, from `0` (off) to `1` (on). It is at `target` the first time, and is forgotten with the element.
    pub fn animate(&mut self, id: UiId, target: float, duration: float) -> float {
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
    pub fn visible_time(&self, id: UiId) -> float {
        match self.seen.get(&id) {
            Some(seen) if seen.frame + 1 >= self.frame => self.time - seen.since,
            _ => 0.,
        }
    }

    /// The element `id`, at `rect` in pixels (where it can be seen: clipped by its containers), reads the input. `hover_time`:
    /// see [`UiStyle::hover_time`].
    pub fn interact(&mut self, id: UiId, rect: Rect2, sense: UiSense, hover_time: float) -> UiInteraction {
        let mut look = self.see(id);
        let input = self.input;
        let visible = rect.size.x > 0. && rect.size.y > 0.;
        let over = visible && input.cursor.is_some_and(|cursor| contains(rect, cursor));
        if visible {
            self.hits.push(UiHit { id, rect, sense });
        }
        if over && sense.click {
            self.hot_next = Some(id);
        }
        if over && sense.scroll {
            self.scroll_hot_next = Some(id);
        }
        let free = self.active.is_none() || self.active == Some(id);
        let hot = sense.click && over && free && self.hot == Some(id);
        let mut interaction = UiInteraction { id, ..Default::default() };
        if hot && input.pressed {
            self.active = Some(id);
            interaction.pressed = true;
        }
        let mut active = self.active == Some(id);
        if active && input.released {
            interaction.released = true;
            interaction.clicked = hot;
            self.active = None;
            active = false;
        }
        // The hover follows the hot state.
        let (dt, frame) = (self.dt, self.frame);
        let seen = self.seen.entry(id).or_insert(UiSeen { since: self.time, frame, hover: 0., animated: None });
        let step = if hover_time > 0. { dt / hover_time } else { 1. };
        seen.hover = if hot || active { (seen.hover + step).min(1.) } else { (seen.hover - step).max(0.) };
        look.hot = hot;
        look.active = active;
        look.hover = seen.hover;
        interaction.look = look;
        interaction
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

    /// Reads an event: the mouse, the touches. Gives `true` if the ui takes it (based on the ui of the frame drawn last): a click
    /// on a button, the wheel over a list...
    pub fn consumes(&mut self, event: &AppEventAction) -> bool {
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
                // In lines. A wheel in pixels (a browser, a touchpad) is about 100 pixels for each line.
                let pixels = wheel.delta.x.abs().max(wheel.delta.y.abs()) > 10.;
                self.pointer.wheel += if pixels { wheel.delta / 100. } else { wheel.delta };
                self.is_over(UiSense::SCROLL)
            }
            AppEventAction::Mouse(MouseEvent::Click(click)) => {
                let consumed = self.is_over(UiSense::CLICK) || self.active.is_some();
                if click.button == MouseButton::Left {
                    self.press(click.state.is_down());
                }
                consumed
            }
            AppEventAction::Touch(touch) => {
                self.pointer.cursor = Some(touch.pos);
                let consumed = self.is_over(UiSense::CLICK) || self.active.is_some();
                match touch.phase {
                    TouchPhase::Begin => self.press(true),
                    TouchPhase::End | TouchPhase::Cancel => self.press(false),
                    TouchPhase::Move => {}
                }
                consumed
            }
            _ => false,
        }
    }

    fn press(&mut self, down: bool) {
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
    fn a_click_is_a_press_then_a_release_over_the_same_element() {
        let mut memory = UiMemory::new();
        let button = UiId(7);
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
        memory.see(UiId(1));
        memory.begin_frame(1.5);
        assert_eq!(memory.see(UiId(1)).visible, 0.5);
        // Not drawn for a frame: visible again from now.
        memory.begin_frame(2.);
        memory.begin_frame(2.5);
        assert_eq!(memory.visible_time(UiId(1)), 0.);
        assert_eq!(memory.see(UiId(1)).visible, 0.);
    }

    #[test]
    fn a_scroll_follows_its_target() {
        let mut scroll = UiScroll::new(UiScrollParam::DEFAULT.with_lerp(1.));
        scroll.scroll_to(vec2(0., 50.)).update(1. / 60., vec2(0., 20.));
        assert_eq!(scroll.value, vec2(0., 20.));
        let mut discrete = UiScroll::new(UiScrollParam::DEFAULT.with_continuity(Continuity::Discrete).with_lerp(0.5));
        discrete.scroll_to(vec2(0., 2.6)).update(1. / 60., vec2(0., 10.));
        assert_eq!(discrete.target, vec2(0., 3.));
        assert_eq!(discrete.shown(), vec2(0., 2.));
    }

    #[test]
    fn a_scroll_in_double_precision() {
        let mut scroll = UiScroll::<f64>::new(UiScrollParam::DEFAULT);
        assert_eq!((scroll.param.lerp, scroll.param.step), (0.25, 3.));
        scroll.scroll_to(vector2(0., 8.)).update(1. / 60., vector2(0., 20.));
        assert!((scroll.value.y - 2.).abs() < 1e-9);
    }
}

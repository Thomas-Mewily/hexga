//! The fingers over the ui: a tap clicks, a finger that moves scrolls what is under it (or drags it), two fingers zoom and rotate.
use super::*;
use hexga_app_event::input::GestureReader;

/// The axes along which a finger does something: see [`UiSense::pan`] and [`UiSense::drag`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
pub enum UiFingerAxes {
    /// Nothing: what is under it can take the finger.
    #[default]
    None,
    /// To the left and to the right.
    Horizontal,
    /// Up and down.
    Vertical,
    Both,
}
impl UiFingerAxes {
    pub const fn new(horizontal: bool, vertical: bool) -> Self {
        match (horizontal, vertical) {
            (false, false) => Self::None,
            (true, false) => Self::Horizontal,
            (false, true) => Self::Vertical,
            (true, true) => Self::Both,
        }
    }
    /// A finger that moves along `axis` is for it.
    pub const fn takes(self, axis: UiAxis) -> bool {
        match axis {
            UiAxis::X => matches!(self, Self::Horizontal | Self::Both),
            UiAxis::Y => matches!(self, Self::Vertical | Self::Both),
        }
    }
}

/// What the fingers do over an element in a frame: it scrolls ([`UiSense::pan`]), zooms and rotates ([`UiSense::zoom`]). It goes on
/// for a moment once the fingers left the screen, slower and slower. See [`UiDrawer::ui_gesture`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiGesture {
    /// The center of the fingers: what is there stays under them.
    pub pos: Vec2,
    /// How much the content follows the fingers.
    pub scroll: Vec2,
    /// The coef of each axis: `2` is twice bigger, `1` doesn't change. The same on both (see [`GestureKind::Zoom`]).
    pub zoom: Vec2,
    /// Positive counterclockwise, as it is seen on the screen.
    pub rotate: Angle,
}
impl UiGesture {
    /// Nothing moved.
    pub const NONE: Self = Self { pos: Vec2::ZERO, scroll: Vec2::ZERO, zoom: Vec2::ONE, rotate: Angle::ZERO };
}
impl Default for UiGesture {
    fn default() -> Self {
        Self::NONE
    }
}

/// The finger that clicks, as the main button of the mouse.
#[derive(Clone, Copy, Debug, PartialEq)]
struct UiFinger {
    id: TouchID,
    /// Where it began, in pixels.
    start: Vec2,
    pos: Vec2,
    /// The time of the first frame with it.
    since: Option<float>,
    /// It began over the ui.
    over: bool,
    /// The elements see it: it no longer waits to know if it scrolls.
    pressed: bool,
    /// It drags what it pressed: it won't scroll.
    dragged: bool,
}

/// The fingers between two frames.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct UiTouches {
    /// The ones that began over the ui: they are for the ui until they leave the screen, wherever they go.
    fingers: Vec<TouchID>,
    /// The gestures of [`Self::fingers`] only: a finger in the game doesn't change them.
    reader: Option<GestureReader>,
    main: Option<UiFinger>,
    /// The element the fingers scroll, zoom or rotate.
    owner: Option<UiID>,
    /// What they did since the previous frame, in pixels.
    pending: UiGesture,
    /// How fast they scroll, in pixels for each second.
    velocity: Vec2,
    /// The element that still scrolls once the fingers left the screen.
    fling: Option<UiID>,
    /// The zoom of a touchpad, over this element.
    touchpad: Option<UiID>,
    /// The last touch that began was with a finger of the ui on the screen: the [`GestureEvent`]s are for the ui.
    taken: bool,
}
impl UiTouches {
    pub(crate) const NONE: Self =
        Self { fingers: Vec::new(), reader: None, main: None, owner: None, pending: UiGesture::NONE, velocity: Vec2::ZERO, fling: None, touchpad: None, taken: false };
    /// A finger that doesn't move presses what is under it after this time, in seconds: before, it may still scroll.
    const PRESS_TIME: float = 0.12;
    /// What can be dragged in a scrolled list is held for this time first, in seconds: else the list scrolls.
    const DRAG_TIME: float = 0.25;
    /// The part of the speed lost in a second once the fingers left the screen (as `exp(-FRICTION)`).
    const FRICTION: float = 3.2;
    /// Slower, in pixels for each second (at a scale of `1`), it stops.
    const MIN_SPEED: float = 20.;
    /// Faster, a finger stops it, and doesn't click.
    const CATCH_SPEED: float = 120.;
}
impl Default for UiTouches {
    fn default() -> Self {
        Self::NONE
    }
}

/// What a finger that moves is for.
enum UiFingerTarget {
    Pan(UiID),
    Drag(UiID),
}

impl UiMemory {
    /// What the fingers do over the element `id` in this frame, in pixels: it scrolls it by [`UiGesture::scroll`]. `None` when no
    /// finger moves it.
    pub fn gesture(&self, id: UiID) -> Option<UiGesture> {
        self.gesture.filter(|(owner, _)| *owner == id).map(|(_, gesture)| gesture)
    }
    /// The element `id` can't scroll further on these axes: it stops there.
    pub(crate) fn stop_fling(&mut self, id: UiID, horizontal: bool, vertical: bool) {
        let touches = &mut self.pointer.touches;
        if touches.fling == Some(id) {
            let keep = |speed: float, stop: bool| if stop { 0. } else { speed };
            touches.velocity = vec2(keep(touches.velocity.x, horizontal), keep(touches.velocity.y, vertical));
        }
    }
    /// How far what is held goes before it is dragged, in pixels: a finger is less precise than a mouse.
    pub(crate) fn drag_threshold(&self) -> float {
        UiDrag::THRESHOLD * if self.device == UiDevice::Touch { self.touch_scale.max(1.) } else { 1. }
    }
    /// The main finger drags something.
    pub(crate) fn is_finger_dragging(&self) -> bool {
        self.pointer.touches.main.is_some_and(|finger| finger.dragged)
    }
    /// When the main finger touched the screen.
    pub(crate) fn finger_since(&self) -> Option<float> {
        self.pointer.touches.main.and_then(|finger| finger.since)
    }

    /// Reads a touch: gives `true` if this finger is for the ui.
    pub(crate) fn touch(&mut self, touch: &TouchEvent) -> bool {
        self.device = UiDevice::Touch;
        let touches = &mut self.pointer.touches;
        let is_main = touches.main.is_some_and(|finger| finger.id == touch.id);
        let taken = touches.fingers.iter().any(|finger| *finger == touch.id);
        match touch.phase {
            TouchPhase::Begin => {
                let over = self.hits.iter().any(|hit| (hit.sense.click || hit.sense.scroll) && contains(hit.rect, touch.pos));
                self.finger_begins(touch, over);
                over
            }
            TouchPhase::Move => {
                if let Some(finger) = touches.main.as_mut().filter(|_| is_main) {
                    finger.pos = touch.pos;
                    if finger.pressed {
                        self.pointer.cursor = Some(touch.pos);
                    }
                }
                if taken {
                    self.read_gestures(touch);
                }
                taken
            }
            TouchPhase::End | TouchPhase::Cancel => {
                if is_main && touch.phase == TouchPhase::Cancel {
                    self.cancel_finger();
                } else if is_main {
                    // A tap: it waited to know if it scrolls.
                    if !touches.main.is_some_and(|finger| finger.pressed) {
                        self.press_finger();
                    }
                    self.pointer.touches.main = None;
                    self.pointer.lifted = true;
                    self.press(false);
                }
                if taken {
                    self.read_gestures(touch);
                    self.pointer.touches.fingers.retain(|finger| *finger != touch.id);
                }
                taken
            }
        }
    }

    fn finger_begins(&mut self, touch: &TouchEvent, over: bool) {
        let scale = self.touch_scale.max(0.01);
        let touches = &mut self.pointer.touches;
        touches.fingers.retain(|finger| *finger != touch.id);
        if over {
            touches.fingers.push(touch.id);
        }
        touches.taken = !touches.fingers.is_empty();
        if over {
            // The first one: whatever happened to the ones before.
            if touches.fingers.len() == 1 {
                touches.reader = None;
            }
            let reader = touches.reader.get_or_insert_default();
            reader.param.scale = scale;
            let _ = reader.read(touch);
            // It stops what still scrolls under it: it is not a click.
            if let Some(owner) = touches.fling.take()
                && std::mem::take(&mut touches.velocity).length() > UiTouches::CATCH_SPEED * scale
                && self.hits.iter().any(|hit| hit.id == owner && contains(hit.rect, touch.pos))
            {
                touches.owner = Some(owner);
            }
            if touches.owner.is_some() {
                return;
            }
        }
        // A finger over the ui clicks instead of the one in the game.
        if touches.main.is_none_or(|main| over && !main.over) {
            touches.main = Some(UiFinger { id: touch.id, start: touch.pos, pos: touch.pos, since: None, over, pressed: false, dragged: false });
            self.pointer.down = false;
            self.pointer.lifted = false;
            if over && self.may_pan(touch.pos) {
                self.pointer.cursor = None;
            } else {
                self.press_finger();
            }
        }
    }

    /// The elements see the main finger from now: pressed where it began.
    fn press_finger(&mut self) {
        let Some(finger) = &mut self.pointer.touches.main else { return };
        finger.pressed = true;
        let (start, pos) = (finger.start, finger.pos);
        let pointer = &mut self.pointer;
        (pointer.press_at, pointer.cursor) = (Some(start), Some(pos));
        pointer.presses += 1;
        pointer.releases = 0;
        pointer.down = true;
    }

    /// The main finger doesn't press anything anymore: what it pressed isn't clicked.
    fn cancel_finger(&mut self) {
        self.active = None;
        self.drag = None;
        let pointer = &mut self.pointer;
        pointer.touches.main = None;
        (pointer.down, pointer.was_down, pointer.presses, pointer.releases) = (false, false, 0, 0);
        (pointer.press_at, pointer.grab, pointer.cursor, pointer.old_cursor) = (None, None, None, None);
        pointer.touch_since = None;
    }
    /// The touches won't be received anymore: the window lost the focus.
    pub(crate) fn cancel_touches(&mut self) {
        if self.pointer.touches.main.is_some() {
            self.cancel_finger();
        }
        self.pointer.touches = UiTouches::NONE;
    }

    /// What is under `pos`, the top first, down to what covers the rest ([`UiSense::COVER`]).
    fn hits_under(&self, pos: Vec2) -> impl Iterator<Item = &UiHit> {
        let mut covered = false;
        self.hits.iter().rev().filter(move |hit| contains(hit.rect, pos)).take_while(move |hit| {
            let shown = !covered;
            // Not a text on many lines.
            covered |= hit.sense.click && hit.sense.scroll && !hit.sense.focus;
            shown
        })
    }
    /// A finger at `pos` may scroll: what is under it waits before it is pressed.
    fn may_pan(&self, pos: Vec2) -> bool {
        self.hits_under(pos).take_while(|hit| hit.sense.drag != UiFingerAxes::Both).any(|hit| hit.sense.pan != UiFingerAxes::None)
    }
    /// What a finger that began at `pos` and goes along `axis` moves.
    fn finger_target(&self, pos: Vec2, axis: UiAxis) -> Option<UiFingerTarget> {
        self.hits_under(pos).find_map(|hit| {
            if hit.sense.drag.takes(axis) {
                Some(UiFingerTarget::Drag(hit.id))
            } else {
                hit.sense.pan.takes(axis).then_some(UiFingerTarget::Pan(hit.id))
            }
        })
    }
    /// What two fingers around `pos` zoom.
    fn zoomed(&self, pos: Vec2) -> Option<UiID> {
        self.hits_under(pos).find(|hit| hit.sense.zoom).map(|hit| hit.id)
    }

    /// The gestures of the fingers of the ui.
    fn read_gestures(&mut self, touch: &TouchEvent) {
        let Some(reader) = &mut self.pointer.touches.reader else { return };
        for gesture in reader.read(touch) {
            if gesture.phase == TouchPhase::Begin && self.pointer.touches.owner.is_none() {
                self.gesture_begins(&gesture);
            }
            let touches = &mut self.pointer.touches;
            if touches.owner.is_some() {
                touches.pending.add(&gesture);
            }
        }
    }

    /// Finds what the gesture is for: an element that scrolls or zooms, or what the finger pressed (it drags it).
    fn gesture_begins(&mut self, gesture: &GestureEvent) {
        let main = self.pointer.touches.main;
        if main.is_some_and(|finger| finger.dragged) {
            return;
        }
        let mut owner = if gesture.fingers >= 2 { self.zoomed(gesture.pos) } else { None };
        if owner.is_none()
            && let (GestureKind::Scroll(_), Some(finger)) = (gesture.kind, main)
        {
            let moved = finger.pos - finger.start;
            let axis = if moved.x.abs() > moved.y.abs() { UiAxis::X } else { UiAxis::Y };
            // Held for long enough: dragged, and not scrolled.
            let held = finger.since.is_some_and(|since| self.time - since >= UiTouches::DRAG_TIME) && self.drag.is_some_and(|drag| self.active == Some(drag.source));
            match if held { None } else { self.finger_target(finger.start, axis) } {
                Some(UiFingerTarget::Pan(id)) => owner = Some(id),
                target => {
                    if let Some(finger) = &mut self.pointer.touches.main {
                        finger.dragged = true;
                    }
                    match target {
                        // It may have pressed something else first: a button in a carousel.
                        Some(UiFingerTarget::Drag(id)) if self.active != Some(id) => {
                            self.active = None;
                            self.drag = None;
                            self.pointer.grab = Some(id);
                            self.press_finger();
                        }
                        _ if !finger.pressed => self.press_finger(),
                        _ => {}
                    }
                }
            }
        }
        if let Some(owner) = owner {
            self.cancel_finger();
            self.pointer.touches.owner = Some(owner);
            // As a click out of it.
            if self.overlay.as_ref().is_some_and(|overlay| list_id(overlay.owner, &[]) != owner) {
                self.overlay = None;
            }
        }
    }

    /// A gesture received by the app: gives `true` if it is for the ui. The ones of its fingers are already read.
    pub(crate) fn app_gesture(&mut self, gesture: &GestureEvent) -> bool {
        if self.device == UiDevice::Touch || gesture.fingers > 0 {
            return self.pointer.touches.taken;
        }
        // A touchpad.
        let zoomed = self.zoomed(gesture.pos);
        if zoomed.is_some() {
            self.pointer.touches.touchpad = zoomed;
            self.pointer.touches.pending.add(gesture);
        }
        zoomed.is_some() || self.is_over(UiSense::CLICK)
    }

    /// The fingers of the new frame: a finger that waited presses, and the gesture of the frame is made.
    pub(crate) fn begin_touches(&mut self) {
        let (time, dt) = (self.time, self.dt);
        if let Some(finger) = &mut self.pointer.touches.main {
            let since = *finger.since.get_or_insert(time);
            if !finger.pressed && time - since > UiTouches::PRESS_TIME {
                self.press_finger();
            }
        }
        let scale = self.touch_scale.max(0.01);
        let touches = &mut self.pointer.touches;
        let mut gesture = std::mem::take(&mut touches.pending);
        self.gesture = None;
        if let Some(owner) = touches.owner {
            let left = touches.fingers.is_empty();
            // The speed of the last moments. The last finger can leave just after the last move: it didn't stop.
            if dt > 0. && (!left || gesture.scroll != Vec2::ZERO) {
                let coef = 1. - (-dt / 0.035).exp();
                touches.velocity += (gesture.scroll / dt - touches.velocity) * coef;
            }
            if left {
                touches.owner = None;
                touches.fling = Some(owner);
            }
            self.gesture = Some((owner, gesture));
        } else if let Some(id) = touches.touchpad.take() {
            self.gesture = Some((id, gesture));
        } else if let Some(id) = touches.fling {
            gesture.scroll = touches.velocity * dt;
            touches.velocity = touches.velocity * (-dt * UiTouches::FRICTION).exp();
            if touches.velocity.length() < UiTouches::MIN_SPEED * scale {
                (touches.fling, touches.velocity) = (None, Vec2::ZERO);
            }
            self.gesture = Some((id, gesture));
        }
    }
}

impl UiGesture {
    fn add(&mut self, gesture: &GestureEvent) {
        self.pos = gesture.pos;
        match gesture.kind {
            GestureKind::Scroll(delta) => self.scroll += delta,
            GestureKind::Zoom(coef) => self.zoom *= coef,
            GestureKind::Rotate(angle) => self.rotate += angle,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: UiID = UiID(1);
    const BUTTON: UiID = UiID(2);
    const DT: float = 1. / 60.;

    fn touch(memory: &mut UiMemory, phase: TouchPhase, id: u64, x: float, y: float) -> bool {
        memory.consumes(&AppEventAction::Touch(TouchEvent { phase, pos: vec2(x, y), id: TouchID::from(id) }))
    }
    /// A list that scrolls up and down, with an element in it. Gives what the element did.
    fn draw(memory: &mut UiMemory, sense: UiSense) -> UiInteraction {
        let time = memory.time + DT;
        memory.begin_frame(time);
        memory.interact(LIST, rect2(0., 0., 200., 400.), UiSense::SCROLL.with_pan(UiFingerAxes::Vertical), 0.);
        memory.interact(BUTTON, rect2(20., 100., 100., 40.), sense, 0.)
    }

    #[test]
    fn a_tap_clicks_the_first_time() {
        let mut memory = UiMemory::new();
        draw(&mut memory, UiSense::CLICK);
        assert!(touch(&mut memory, TouchPhase::Begin, 1, 50., 120.));
        assert!(touch(&mut memory, TouchPhase::End, 1, 50., 120.));
        assert!(draw(&mut memory, UiSense::CLICK).pressed);
        assert!(draw(&mut memory, UiSense::CLICK).clicked);
        // Nothing stays under a cursor.
        assert!(!draw(&mut memory, UiSense::CLICK).is_hot());
        assert_eq!((memory.input.cursor, memory.active), (None, None));
    }

    #[test]
    fn a_finger_that_stays_presses_after_a_moment() {
        let mut memory = UiMemory::new();
        draw(&mut memory, UiSense::CLICK);
        touch(&mut memory, TouchPhase::Begin, 1, 50., 120.);
        assert!(!draw(&mut memory, UiSense::CLICK).is_down());
        assert!((0..12).any(|_| draw(&mut memory, UiSense::CLICK).pressed));
        assert!(draw(&mut memory, UiSense::CLICK).is_down());
        touch(&mut memory, TouchPhase::End, 1, 50., 120.);
        assert!(draw(&mut memory, UiSense::CLICK).clicked);
    }

    #[test]
    fn a_finger_that_moves_scrolls_and_does_not_click() {
        let mut memory = UiMemory::new();
        draw(&mut memory, UiSense::CLICK);
        touch(&mut memory, TouchPhase::Begin, 1, 50., 120.);
        let mut scrolled = 0.;
        for y in [140., 160., 180.] {
            assert!(touch(&mut memory, TouchPhase::Move, 1, 50., y));
            let button = draw(&mut memory, UiSense::CLICK);
            assert!(!button.pressed && !button.clicked);
            scrolled += memory.gesture(LIST).unwrap().scroll.y;
        }
        // All the way, except the distance to know that it moves.
        assert_eq!(scrolled, 52.);
        touch(&mut memory, TouchPhase::End, 1, 50., 180.);
        assert!(!draw(&mut memory, UiSense::CLICK).clicked);
        // It goes on, slower and slower.
        let speeds: Vec<float> = (0..3).map(|_| (draw(&mut memory, UiSense::CLICK), memory.gesture(LIST).unwrap().scroll.y).1).collect();
        assert!(speeds[0] > speeds[1] && speeds[1] > speeds[2] && speeds[2] > 0.);
        // A finger stops it, without a click.
        touch(&mut memory, TouchPhase::Begin, 2, 50., 120.);
        touch(&mut memory, TouchPhase::End, 2, 50., 120.);
        for _ in 0..4 {
            let button = draw(&mut memory, UiSense::CLICK);
            assert!(!button.pressed && !button.clicked);
        }
        assert_eq!(memory.gesture(LIST), None);
    }

    #[test]
    fn a_fling_ends() {
        let mut memory = UiMemory::new();
        draw(&mut memory, UiSense::CLICK);
        touch(&mut memory, TouchPhase::Begin, 1, 50., 100.);
        for y in [130., 160.] {
            touch(&mut memory, TouchPhase::Move, 1, 50., y);
            draw(&mut memory, UiSense::CLICK);
        }
        touch(&mut memory, TouchPhase::End, 1, 50., 160.);
        assert!((0..200).any(|_| (draw(&mut memory, UiSense::CLICK), memory.gesture(LIST).is_none()).1));
        // Stopped by the end of the list.
        memory.pointer.touches.fling = Some(LIST);
        memory.pointer.touches.velocity = vec2(0., 900.);
        memory.stop_fling(LIST, true, true);
        draw(&mut memory, UiSense::CLICK);
        draw(&mut memory, UiSense::CLICK);
        assert_eq!(memory.gesture(LIST), None);
    }

    #[test]
    fn a_slider_in_a_list_is_dragged_along_its_axis_only() {
        let slider = UiSense::FIELD.with_drag(UiFingerAxes::Horizontal);
        // Along it: pressed where the finger began.
        let mut memory = UiMemory::new();
        draw(&mut memory, slider);
        touch(&mut memory, TouchPhase::Begin, 1, 50., 120.);
        draw(&mut memory, slider);
        touch(&mut memory, TouchPhase::Move, 1, 90., 122.);
        assert!(draw(&mut memory, slider).pressed);
        assert_eq!(memory.input.cursor, Some(vec2(50., 120.)));
        assert!(draw(&mut memory, slider).is_down());
        assert_eq!((memory.input.cursor, memory.input.delta), (Some(vec2(90., 122.)), vec2(40., 2.)));
        // Even if it then goes out of it.
        touch(&mut memory, TouchPhase::Move, 1, 90., 300.);
        assert!(draw(&mut memory, slider).is_down());
        assert_eq!(memory.gesture(LIST), None);
        // Across it: the list scrolls, and the slider sees nothing.
        let mut memory = UiMemory::new();
        draw(&mut memory, slider);
        touch(&mut memory, TouchPhase::Begin, 1, 50., 120.);
        touch(&mut memory, TouchPhase::Move, 1, 52., 160.);
        assert!(!draw(&mut memory, slider).pressed);
        assert!(memory.gesture(LIST).is_some());
    }

    #[test]
    fn two_fingers_zoom_what_can_be_zoomed() {
        let mut memory = UiMemory::new();
        let sense = UiSense { zoom: true, ..UiSense::COVER.with_pan(UiFingerAxes::Both) };
        let draw = |memory: &mut UiMemory| {
            let time = memory.time + DT;
            memory.begin_frame(time);
            memory.interact(LIST, rect2(0., 0., 400., 400.), sense, 0.)
        };
        draw(&mut memory);
        touch(&mut memory, TouchPhase::Begin, 1, 150., 200.);
        touch(&mut memory, TouchPhase::Begin, 2, 250., 200.);
        draw(&mut memory);
        touch(&mut memory, TouchPhase::Move, 1, 100., 200.);
        touch(&mut memory, TouchPhase::Move, 2, 300., 200.);
        assert!(!draw(&mut memory).pressed);
        let gesture = memory.gesture(LIST).unwrap();
        assert!(gesture.zoom.x > 1.5 && gesture.zoom.x == gesture.zoom.y && gesture.pos == vec2(200., 200.), "{gesture:?}");
    }

    #[test]
    fn a_finger_in_the_game_and_one_on_the_ui() {
        let mut memory = UiMemory::new();
        draw(&mut memory, UiSense::CLICK);
        // Out of the ui: for the game, with its gestures.
        let scroll = AppEventAction::Gesture(GestureEvent { phase: TouchPhase::Begin, pos: vec2(500., 10.), fingers: 1, kind: GestureKind::Scroll(vec2(10., 0.)) });
        assert!(!touch(&mut memory, TouchPhase::Begin, 1, 500., 10.));
        assert!(!memory.consumes(&scroll));
        draw(&mut memory, UiSense::CLICK);
        // The other one still clicks.
        assert!(touch(&mut memory, TouchPhase::Begin, 2, 50., 120.));
        assert!(memory.consumes(&scroll));
        assert!(!touch(&mut memory, TouchPhase::Move, 1, 520., 10.));
        assert!(touch(&mut memory, TouchPhase::End, 2, 50., 120.));
        assert!(draw(&mut memory, UiSense::CLICK).pressed);
        assert!(draw(&mut memory, UiSense::CLICK).clicked);
        assert!(!touch(&mut memory, TouchPhase::End, 1, 520., 10.));
    }

    #[test]
    fn a_window_over_a_list_keeps_the_finger() {
        let mut memory = UiMemory::new();
        let draw = |memory: &mut UiMemory| {
            let time = memory.time + DT;
            memory.begin_frame(time);
            memory.interact(LIST, rect2(0., 0., 200., 400.), UiSense::SCROLL.with_pan(UiFingerAxes::Vertical), 0.);
            memory.interact(UiID(5), rect2(20., 20., 100., 100.), UiSense::COVER, 0.);
        };
        draw(&mut memory);
        touch(&mut memory, TouchPhase::Begin, 1, 50., 50.);
        touch(&mut memory, TouchPhase::Move, 1, 50., 100.);
        draw(&mut memory);
        assert_eq!(memory.gesture(LIST), None);
    }

    #[test]
    fn the_touches_end_with_the_focus_of_the_window() {
        let mut memory = UiMemory::new();
        draw(&mut memory, UiSense::CLICK);
        touch(&mut memory, TouchPhase::Begin, 1, 50., 120.);
        touch(&mut memory, TouchPhase::Move, 1, 50., 160.);
        draw(&mut memory, UiSense::CLICK);
        assert!(memory.gesture(LIST).is_some());
        memory.consumes(&AppEventAction::Window(WindowEvent::Focus(false)));
        assert!(!draw(&mut memory, UiSense::CLICK).clicked);
        assert_eq!(memory.gesture(LIST), None);
        touch(&mut memory, TouchPhase::Begin, 2, 50., 120.);
        touch(&mut memory, TouchPhase::End, 2, 50., 120.);
        draw(&mut memory, UiSense::CLICK);
        assert!(draw(&mut memory, UiSense::CLICK).clicked);
    }
}

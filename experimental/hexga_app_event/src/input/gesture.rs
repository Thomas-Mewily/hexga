//! What the fingers do together: they scroll, zoom and rotate ([`GestureEvent`]). Made from the touches by a [`GestureReader`].
use super::*;

pub mod prelude {
    pub use super::{GestureEvent, GestureKind, Gestures};
}

/// The fingers scroll (move the camera), zoom or rotate. Received as [`AppEventAction::Gesture`], after the [`TouchEvent`] that
/// makes it.
///
/// Each kind of gesture is on its own: two fingers can scroll, zoom and rotate at the same time (one event for each). It starts
/// with a [`TouchPhase::Begin`] once the fingers moved enough for it (see [`GestureParam`]), then each [`TouchPhase::Move`] says
/// what changed since the previous event, and it finishes with a [`TouchPhase::End`] or a [`TouchPhase::Cancel`] (that change
/// nothing).
///
/// ```ignore
/// match gesture.kind {
///     GestureKind::Scroll(pixels) => camera.pos -= pixels / camera.zoom,
///     GestureKind::Zoom(coef) => camera.scale *= coef,
///     GestureKind::Rotate(angle) => camera.angle += angle,
/// }
/// ```
///
/// ## Platform-specific
///
/// - A touchpad makes the zoom and the rotation on **macOS** only. Its scroll is a [`MouseEvent::Wheel`] everywhere.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GestureEvent {
    pub phase: TouchPhase,
    /// The center of the fingers, in pixels: what is there stays under them when it scrolls, zooms and rotates.
    pub pos: Vec2,
    /// How many fingers are on the screen. `0` when it isn't made by fingers on the screen: a touchpad.
    pub fingers: usize,
    pub kind: GestureKind,
}

/// What a [`GestureEvent`] does, and how much since the previous one of this kind.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GestureKind {
    /// The center of the fingers moved, in pixels (`y` going down): one finger is enough.
    Scroll(Vec2),
    /// Two fingers (or more) moved away from each other: `2` is twice bigger, `0.5` twice smaller, `1` doesn't change.
    /// The coef of each axis, to multiply a scale: the fingers and a touchpad give the same one on both, whichever way they move.
    Zoom(Vec2),
    /// Two fingers (or more) turned around their center: positive counterclockwise, as it is seen on the screen.
    Rotate(Angle),
}

/// How far the fingers move before a gesture starts: a finger never stays exactly still. For a [`GestureReader`].
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(default))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GestureParam {
    /// How far the center of the fingers moves before it scrolls, in pixels at a [`Self::scale`] of `1`.
    pub scroll: float,
    /// How far the fingers move away from their center before they zoom, in pixels at a [`Self::scale`] of `1`.
    pub zoom: float,
    /// How much the fingers turn before they rotate.
    pub rotate: Angle,
    /// The pixels of the screen for one of these distances: the scale factor of the screen (`3` on many phones). The event loop
    /// sets it.
    pub scale: float,
}
impl Default for GestureParam {
    fn default() -> Self {
        Self { scroll: 8., zoom: 6., rotate: Angle::from_degree(8.), scale: 1. }
    }
}

/// Makes the [`GestureEvent`]s from the [`TouchEvent`]s: used by the event loop, the app only receives the events.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GestureReader {
    pub param: GestureParam,
    /// The fingers on the screen, the used ones first.
    fingers: [Option<(TouchID, Vec2)>; TOUCH_MAX],
    /// The gestures that started.
    scrolls: bool,
    zooms: bool,
    rotates: bool,
    /// What the fingers did since they are on the screen, for the gestures that didn't start.
    pending_scroll: Vec2,
    pending_zoom: float,
    pending_rotate: Angle,
}

impl GestureReader {
    /// The part of `total` past `slop`. `None` if it is not further.
    fn past(total: float, slop: float) -> Option<float> {
        (total.abs() > slop).then(|| total - slop.copysign(total))
    }

    fn fingers(&self) -> impl Iterator<Item = Vec2> + '_ {
        self.fingers.iter().flatten().map(|(_, pos)| *pos)
    }
    /// How many fingers are on the screen, and their center.
    fn center(&self) -> (usize, Vec2) {
        let (count, sum) = self.fingers().fold((0, Vec2::ZERO), |(count, sum), pos| (count + 1, sum + pos));
        (count, sum / Max::max(count, 1) as float)
    }
    /// The average distance of the fingers from `center`.
    fn spread(&self, center: Vec2) -> float {
        let (count, sum) = self.fingers().fold((0, 0.), |(count, sum), pos| (count + 1, sum + (pos - center).length()));
        sum / Max::max(count, 1) as float
    }

    /// The gestures made by this touch: to call with each one of them.
    pub fn read(&mut self, touch: &TouchEvent) -> impl Iterator<Item = GestureEvent> + use<> {
        let index = self.fingers.iter().position(|finger| finger.is_some_and(|(id, _)| id == touch.id));
        match (touch.phase, index) {
            (TouchPhase::Begin, index) => {
                if let Some(index) = index.or_else(|| self.fingers.iter().position(Option::is_none)) {
                    self.fingers[index] = Some((touch.id, touch.pos));
                    self.forget_pending();
                }
                [None; 3]
            }
            (TouchPhase::Move, Some(index)) => self.moved(index, touch.pos),
            (TouchPhase::End | TouchPhase::Cancel, Some(index)) => {
                let (_, center) = self.center();
                self.fingers[index] = None;
                self.forget_pending();
                self.stop(touch.phase, center)
            }
            _ => [None; 3],
        }
        .into_iter()
        .flatten()
    }

    /// The end of the gestures: the touches won't be received anymore, ex: the window lost the focus.
    pub fn cancel(&mut self) -> impl Iterator<Item = GestureEvent> + use<> {
        let (_, center) = self.center();
        self.fingers = [None; TOUCH_MAX];
        self.forget_pending();
        self.stop(TouchPhase::Cancel, center).into_iter().flatten()
    }

    fn forget_pending(&mut self) {
        (self.pending_scroll, self.pending_zoom, self.pending_rotate) = (Vec2::ZERO, 0., Angle::ZERO);
    }

    /// The gestures that don't have enough fingers anymore.
    fn stop(&mut self, phase: TouchPhase, pos: Vec2) -> [Option<GestureEvent>; 3] {
        let (fingers, _) = self.center();
        let end = |active: &mut bool, needed: usize, kind| (fingers < needed && std::mem::take(active)).then_some(GestureEvent { phase, pos, fingers, kind });
        [
            end(&mut self.zooms, 2, GestureKind::Zoom(Vec2::ONE)),
            end(&mut self.rotates, 2, GestureKind::Rotate(Angle::ZERO)),
            end(&mut self.scrolls, 1, GestureKind::Scroll(Vec2::ZERO)),
        ]
    }

    /// The finger of this slot moved to `pos`.
    fn moved(&mut self, index: usize, pos: Vec2) -> [Option<GestureEvent>; 3] {
        let old = *self;
        if let Some((_, finger)) = &mut self.fingers[index] {
            *finger = pos;
        }
        let ((fingers, center), (_, old_center)) = (self.center(), old.center());
        let scale = Max::max(self.param.scale, 0.01);
        let mut events = [None; 3];
        let phase = |started: &mut bool| if std::mem::replace(started, true) { TouchPhase::Move } else { TouchPhase::Begin };
        let event = |phase, kind| Some(GestureEvent { phase, pos: center, fingers, kind });

        if self.scrolls {
            events[0] = event(TouchPhase::Move, GestureKind::Scroll(center - old_center));
        } else {
            self.pending_scroll += center - old_center;
            let length = self.pending_scroll.length();
            if let Some(past) = Self::past(length, self.param.scroll * scale) {
                events[0] = event(phase(&mut self.scrolls), GestureKind::Scroll(self.pending_scroll * (past / length)));
            }
        }
        if fingers < 2 {
            return events;
        }

        let (spread, old_spread) = (Max::max(self.spread(center), 1.), Max::max(old.spread(old_center), 1.));
        if self.zooms {
            events[1] = event(TouchPhase::Move, GestureKind::Zoom(Vec2::splat(spread / old_spread)));
        } else {
            self.pending_zoom += spread - old_spread;
            if let Some(past) = Self::past(self.pending_zoom, self.param.zoom * scale) {
                events[1] = event(phase(&mut self.zooms), GestureKind::Zoom(Vec2::splat(spread / Max::max(spread - past, 1.))));
            }
        }

        // The average turn of the fingers around their center. The pixels go down: the other way.
        let turned: float = self
            .fingers()
            .zip(old.fingers())
            .map(|(pos, old_pos)| {
                let (to, from) = (pos - center, old_pos - old_center);
                -(from.x * to.y - from.y * to.x).atan2(from.x * to.x + from.y * to.y)
            })
            .sum::<float>()
            / fingers as float;
        let turned = Angle::from_radian(turned);
        if self.rotates {
            events[2] = event(TouchPhase::Move, GestureKind::Rotate(turned));
        } else {
            self.pending_rotate += turned;
            if let Some(past) = Self::past(self.pending_rotate.radian(), self.param.rotate.radian()) {
                events[2] = event(phase(&mut self.rotates), GestureKind::Rotate(Angle::from_radian(past)));
            }
        }
        events
    }
}

/// What the fingers did during the frame, all the [`GestureEvent`]s together: how much to move, zoom and rotate a camera. See
/// [`InputState::gestures`].
///
/// ```ignore
/// let gestures = Input.gestures();
/// camera.scale *= gestures.zoom;
/// camera.angle += gestures.rotate;
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gestures {
    /// The fingers moved, in pixels (`y` going down). See [`GestureKind::Scroll`].
    pub scroll: Vec2,
    /// The coef of each axis: `1` when nothing zooms. See [`GestureKind::Zoom`].
    pub zoom: Vec2,
    /// See [`GestureKind::Rotate`].
    pub rotate: Angle,
    /// The center of the fingers, in pixels: where it was for the last event.
    pub pos: Vec2,
    /// The fingers of the last event.
    pub fingers: usize,
    /// It started, and is not finished: even if the fingers don't move.
    pub is_scrolling: bool,
    pub is_zooming: bool,
    pub is_rotating: bool,
}
impl Default for Gestures {
    fn default() -> Self {
        Self { scroll: Vec2::ZERO, zoom: Vec2::ONE, rotate: Angle::ZERO, pos: Vec2::ZERO, fingers: 0, is_scrolling: false, is_zooming: false, is_rotating: false }
    }
}
impl Gestures {
    /// A gesture started, and is not finished.
    pub fn is_active(&self) -> bool {
        self.is_scrolling || self.is_zooming || self.is_rotating
    }
}

impl<'a> EventHandler<&'a GestureEvent> for Gestures {
    type Error = ();
    fn handle_event(&mut self, event: &'a GestureEvent) -> EventResult<&'a GestureEvent, Self::Error> {
        self.pos = event.pos;
        self.fingers = event.fingers;
        let active = matches!(event.phase, TouchPhase::Begin | TouchPhase::Move);
        match event.kind {
            GestureKind::Scroll(delta) => {
                self.scroll += delta;
                self.is_scrolling = active;
            }
            GestureKind::Zoom(coef) => {
                self.zoom *= coef;
                self.is_zooming = active;
            }
            GestureKind::Rotate(angle) => {
                self.rotate += angle;
                self.is_rotating = active;
            }
        }
        Ok(None)
    }
}

/// Starts the next frame: nothing moved yet. The gestures that are not finished go on.
impl EndFrame for Gestures {
    fn end_frame(&mut self) {
        (self.scroll, self.zoom, self.rotate) = (Vec2::ZERO, Vec2::ONE, Angle::ZERO);
    }
}

/// The gestures are finished.
impl ButtonReleaseAll for Gestures {
    fn release_all(&mut self) {
        (self.is_scrolling, self.is_zooming, self.is_rotating) = (false, false, false);
    }
}

/// Forgets the gestures.
impl Clear for Gestures {
    fn clear(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn touch(phase: TouchPhase, id: u64, x: float, y: float) -> TouchEvent {
        TouchEvent { phase, pos: vec2(x, y), id: TouchID::from(id) }
    }
    /// The gestures of these touches, together.
    fn read(reader: &mut GestureReader, gestures: &mut Gestures, touches: &[TouchEvent]) -> Vec<GestureEvent> {
        let events: Vec<GestureEvent> = touches.iter().flat_map(|touch| reader.read(touch)).collect();
        for event in &events {
            let _ = gestures.handle_event(event);
        }
        events
    }

    #[test]
    fn a_finger_scrolls_once_it_moved_enough() {
        let (mut reader, mut gestures) = Default::default();
        let events = read(&mut reader, &mut gestures, &[touch(TouchPhase::Begin, 1, 0., 0.), touch(TouchPhase::Move, 1, 0., 5.)]);
        assert!(events.is_empty());
        let events = read(&mut reader, &mut gestures, &[touch(TouchPhase::Move, 1, 0., 20.), touch(TouchPhase::Move, 1, 0., 50.)]);
        assert_eq!((events[0].phase, events[1].phase), (TouchPhase::Begin, TouchPhase::Move));
        // Without what it moved before it started.
        assert_eq!(gestures.scroll, vec2(0., 42.));
        assert!(gestures.is_scrolling && !gestures.is_zooming);
        gestures.end_frame();
        let events = read(&mut reader, &mut gestures, &[touch(TouchPhase::End, 1, 0., 50.)]);
        assert_eq!((events.len(), events[0].phase), (1, TouchPhase::End));
        assert!(!gestures.is_active() && gestures.scroll == Vec2::ZERO);
    }

    #[test]
    fn the_distance_follows_the_scale_of_the_screen() {
        let (mut reader, mut gestures): (GestureReader, Gestures) = Default::default();
        reader.param.scale = 3.;
        assert!(read(&mut reader, &mut gestures, &[touch(TouchPhase::Begin, 1, 0., 0.), touch(TouchPhase::Move, 1, 20., 0.)]).is_empty());
        assert_eq!(read(&mut reader, &mut gestures, &[touch(TouchPhase::Move, 1, 30., 0.)]).len(), 1);
    }

    #[test]
    fn two_fingers_zoom() {
        let (mut reader, mut gestures) = Default::default();
        read(&mut reader, &mut gestures, &[touch(TouchPhase::Begin, 1, 100., 0.), touch(TouchPhase::Begin, 2, 200., 0.)]);
        // Away from each other, one after the other: their center comes back at its place.
        read(&mut reader, &mut gestures, &[touch(TouchPhase::Move, 1, 93., 0.), touch(TouchPhase::Move, 2, 207., 0.)]);
        assert!(gestures.is_zooming && !gestures.is_scrolling && !gestures.is_rotating);
        gestures.end_frame();
        read(&mut reader, &mut gestures, &[touch(TouchPhase::Move, 1, 36., 0.), touch(TouchPhase::Move, 2, 264., 0.)]);
        assert!((gestures.zoom - Vec2::splat(2.)).length() < 1e-4, "{gestures:?}");
        assert_eq!((gestures.pos, gestures.fingers), (vec2(150., 0.), 2));
        // A finger goes up: no more zoom.
        let events = read(&mut reader, &mut gestures, &[touch(TouchPhase::End, 2, 264., 0.)]);
        assert!(events.iter().any(|event| matches!(event.kind, GestureKind::Zoom(_)) && event.phase == TouchPhase::End));
        assert!(!gestures.is_zooming);
    }

    #[test]
    fn two_fingers_rotate() {
        let (mut reader, mut gestures) = Default::default();
        let around = |turn: float| {
            // Counterclockwise on the screen: `y` goes down.
            let to = Angle::from_turn(turn).to_vec2(100.);
            vec2(to.x, -to.y)
        };
        read(&mut reader, &mut gestures, &[touch(TouchPhase::Begin, 1, 100., 0.), touch(TouchPhase::Begin, 2, -100., 0.)]);
        for i in 1..=50 {
            let pos = around(i as float * 0.25 / 50.);
            read(&mut reader, &mut gestures, &[touch(TouchPhase::Move, 1, pos.x, pos.y), touch(TouchPhase::Move, 2, -pos.x, -pos.y)]);
        }
        // A quarter of a turn, without what it turned before it started.
        assert!((gestures.rotate.degree() - 82.).abs() < 0.5, "{gestures:?}");
        assert!(gestures.is_rotating && !gestures.is_zooming);
    }

    #[test]
    fn a_new_finger_doesn_t_make_the_scroll_jump() {
        let (mut reader, mut gestures) = Default::default();
        read(&mut reader, &mut gestures, &[touch(TouchPhase::Begin, 1, 0., 0.), touch(TouchPhase::Move, 1, 8.5, 0.)]);
        gestures.end_frame();
        read(&mut reader, &mut gestures, &[touch(TouchPhase::Begin, 2, 500., 0.), touch(TouchPhase::Move, 2, 510., 0.), touch(TouchPhase::End, 1, 8.5, 0.)]);
        // Half of what one of the two fingers moved.
        assert!((gestures.scroll - vec2(5., 0.)).length() < 1e-3, "{gestures:?}");
        assert!(gestures.is_scrolling);
        assert_eq!(reader.cancel().map(|event| event.phase).collect::<Vec<_>>(), [TouchPhase::Cancel]);
    }
}

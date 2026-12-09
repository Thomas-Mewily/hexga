use super::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{Touch, Touchs, TouchEvent};
}
pub mod traits {}

/// Represents a touch event
///
/// Every time the user touches the screen, a new [`TouchPhase::Started`] event with an unique
/// identifier for the finger is generated. When the finger is lifted, an [`TouchPhase::Ended`]
/// event is generated with the same finger id.
///
/// After a `Started` event has been emitted, there may be zero or more `Move`
/// events when the finger is moved or the touch pressure changes.
///
/// The finger id may be reused by the system after an `Ended` event. The user
/// should assume that a new `Started` event received with the same id has nothing
/// to do with the old finger and is a new finger.
///
/// A [`TouchPhase::Cancelled`] event is emitted when the system has canceled tracking this
/// touch, such as when the window loses focus, or on iOS if the user moves the
/// device against their face.
///
/// ## Platform-specific
///
/// - **Web:** Doesn't take into account CSS [`border`], [`padding`], or [`transform`].
/// - **macOS:** Unsupported.
///
/// [`border`]: https://developer.mozilla.org/en-US/docs/Web/CSS/border
/// [`padding`]: https://developer.mozilla.org/en-US/docs/Web/CSS/padding
/// [`transform`]: https://developer.mozilla.org/en-US/docs/Web/CSS/transform
#[derive(Debug, Clone, Copy, PartialEq)]
//#[non_exhaustive]
pub struct TouchEvent {
    pub phase: TouchPhase,
    pub pos: Vec2,
    /*
    /// Describes how hard the screen was pressed. May be `None` if the platform
    /// does not support pressure sensitivity.
    ///
    /// ## Platform-specific
    ///
    /// - Only available on **iOS** 9.0+, **Windows** 8+, **Web**, and **Android**.
    /// - **Android**: This will never be [None]. If the device doesn't support pressure
    ///   sensitivity, force will either be 0.0 or 1.0. Also see the
    ///   [android documentation](https://developer.android.com/reference/android/view/MotionEvent#AXIS_PRESSURE).
    pub force: Option<Force>,
    */
    /// Unique identifier of a finger.
    pub id: TouchID,
}

hexga_core::wrap_id! {
    /// Unique identifier of a finger. The system can reuse it after the finger went up.
    pub struct TouchID(u64);
}

/// The most fingers tracked at the same time. A finger that goes down while every slot is used is given back, not tracked.
pub const TOUCH_MAX: usize = 10;

/// A finger on the screen, read from [`Touchs`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Touch {
    /// Position now, in pixels.
    pub pos: Vec2,
    /// Where the finger went down, in pixels.
    pub origin: Vec2,
    /// Position at the end of the previous frame, or where the finger went down during this frame.
    pub old_pos: Vec2,
    /// `Begin` while it went down during the frame, `Move` while it is held, `End` or `Cancel` once it went up during the frame.
    /// Its slot is freed by [`EndFrame::end_frame`].
    pub phase: TouchPhase,
}

impl Touch {
    /// Moved during the frame, in pixels.
    pub fn delta(&self) -> Vec2 {
        self.pos - self.old_pos
    }

    /// Moved from the origin, in pixels.
    pub fn delta_origin(&self) -> Vec2 {
        self.pos - self.origin
    }

    /// Down now.
    pub fn is_down(&self) -> bool {
        matches!(self.phase, TouchPhase::Begin | TouchPhase::Move)
    }
    /// Went down during the frame.
    pub fn is_pressed(&self) -> bool {
        matches!(self.phase, TouchPhase::Begin)
    }
    /// Went up during the frame.
    pub fn is_released(&self) -> bool {
        matches!(self.phase, TouchPhase::End | TouchPhase::Cancel)
    }
}

/// The fingers on the screen, up to [`TOUCH_MAX`] at the same time. Fed with [`TouchEvent`] through [`EventHandler`].
///
/// Read the fingers down now with [`FrameChanges::down`], and the ones that went down or up during the frame with [`FrameChanges::pressed`] and [`FrameChanges::released`].
/// [`EndFrame::end_frame`] starts the next frame.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Touchs {
    fingers: [Option<(TouchID, Touch)>; TOUCH_MAX],
}

impl Touchs {
    fn index_of(&self, id: TouchID) -> Option<usize> {
        self.fingers.iter().position(|slot| matches!(slot, Some((finger_id, _)) if *finger_id == id))
    }
    fn free_index(&self) -> Option<usize> {
        self.fingers.iter().position(Option::is_none)
    }
    /// The slot of the finger with this id, if it is down.
    fn down_index(&self, id: TouchID) -> Option<usize> {
        self.fingers.iter().position(|slot| matches!(slot, Some((finger_id, touch)) if *finger_id == id && touch.is_down()))
    }
}

/// The fingers down now by id: `get(id)` gives one. A finger that went up is only in [`FrameChanges::released`].
impl Collection<Touch> for Touchs {
    type Ref<'a>
        = &'a Touch
    where
        Self: 'a,
        Touch: 'a;
}
impl CollectionMut<Touch> for Touchs {
    type RefMut<'a>
        = &'a mut Touch
    where
        Self: 'a,
        Touch: 'a;
}
impl CollectionIndex<TouchID> for Touchs {
    type Output = Touch;
    type Ref<'a>
        = &'a Touch
    where
        Self: 'a,
        Self::Output: 'a;
}
impl CollectionIndexMut<TouchID> for Touchs {
    type OutputMut = Touch;
    type RefMut<'a>
        = &'a mut Touch
    where
        Self: 'a,
        Self::OutputMut: 'a;
}
impl Get<TouchID> for Touchs {
    fn get<'a>(&'a self, id: TouchID) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        let index = self.down_index(id)?;
        self.fingers[index].as_ref().map(|(_, touch)| touch)
    }
}
impl GetMut<TouchID> for Touchs {
    fn get_mut<'a>(&'a mut self, id: TouchID) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        let index = self.down_index(id)?;
        self.fingers[index].as_mut().map(|(_, touch)| touch)
    }
}
impl GetManyMut<TouchID> for Touchs {
    fn try_get_many_mut<'a, const N: usize>(&'a mut self, ids: [TouchID; N]) -> Result<[Self::RefMut<'a>; N], ManyMutError>
    where
        Self::OutputMut: 'a,
    {
        let indices = ids.map(|id| self.down_index(id));
        if indices.iter().any(Option::is_none) {
            return Err(ManyMutError::IndexOutOfBounds);
        }
        // The same id twice gives the same slot: `OverlappingIndices`.
        let slots = self.fingers.get_disjoint_mut(indices.map(Option::unwrap))?;
        Ok(slots.map(|slot| &mut slot.as_mut().expect("a down finger has a slot").1))
    }
}

/// The fingers, read through [`FrameChanges`]. The down ones are the fingers on the screen now.
impl FrameChanges for Touchs {
    type Item = (TouchID, Touch);
    fn down(&self) -> impl Iterator<Item = (TouchID, Touch)> + '_ {
        self.fingers.iter().flatten().filter(|(_, touch)| touch.is_down()).copied()
    }
    fn pressed(&self) -> impl Iterator<Item = (TouchID, Touch)> + '_ {
        self.fingers.iter().flatten().filter(|(_, touch)| touch.is_pressed()).copied()
    }
    fn released(&self) -> impl Iterator<Item = (TouchID, Touch)> + '_ {
        self.fingers.iter().flatten().filter(|(_, touch)| touch.is_released()).copied()
    }
}

/// How many fingers are down now.
impl Length for Touchs {
    fn len(&self) -> usize {
        self.down().count()
    }
}

/// Each event updates the finger it names. An event that can't be used (no free slot, or a finger that isn't down) is given back.
impl<'a> EventHandler<&'a TouchEvent> for Touchs {
    type Error = ();
    fn handle_event(&mut self, ev: &'a TouchEvent) -> EventResult<&'a TouchEvent, Self::Error> {
        let handled = match ev.phase {
            TouchPhase::Begin => match self.index_of(ev.id).or_else(|| self.free_index()) {
                Some(index) => {
                    self.fingers[index] = Some((ev.id, Touch { pos: ev.pos, origin: ev.pos, old_pos: ev.pos, phase: TouchPhase::Begin }));
                    true
                }
                None => false,
            },
            TouchPhase::Move => match self.get_mut(ev.id) {
                Some(finger) => {
                    finger.pos = ev.pos;
                    true
                }
                None => false,
            },
            TouchPhase::End | TouchPhase::Cancel => match self.get_mut(ev.id) {
                Some(finger) => {
                    finger.pos = ev.pos;
                    finger.phase = ev.phase;
                    true
                }
                None => false,
            },
        };
        if handled { Ok(None) } else { Ok(Some(ev)) }
    }
}

/// Starts the next frame: the fingers that went up are forgotten, and the fingers still down start their next frame.
impl EndFrame for Touchs {
    fn end_frame(&mut self) {
        for slot in self.fingers.iter_mut() {
            if slot.is_some_and(|(_, touch)| touch.is_released()) {
                *slot = None;
            } else if let Some((_, finger)) = slot {
                finger.old_pos = finger.pos;
                if finger.is_pressed() {
                    finger.phase = TouchPhase::Move;
                }
            }
        }
    }
}

/// Forgets every finger, down or released.
impl Clear for Touchs {
    fn clear(&mut self) {
        self.fingers = [None; TOUCH_MAX];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(id: u64, phase: TouchPhase, x: float) -> TouchEvent {
        TouchEvent { phase, pos: vec2(x, 0.), id: TouchID::from(id) }
    }

    #[test]
    fn several_fingers_are_tracked_at_the_same_time() {
        let mut touch = Touchs::default();
        touch.handle_event(&ev(1, TouchPhase::Begin, 1.));
        touch.handle_event(&ev(2, TouchPhase::Begin, 2.));
        touch.handle_event(&ev(1, TouchPhase::Move, 5.));
        assert_eq!(touch.len(), 2);
        assert_eq!(touch.get(TouchID::from(1)).unwrap().pos, vec2(5., 0.));
        assert_eq!(touch.get(TouchID::from(1)).unwrap().delta(), vec2(4., 0.));
        assert_eq!(touch.get(TouchID::from(1)).unwrap().origin, vec2(1., 0.));
        assert_eq!(touch.pressed().count(), 2);
    }

    #[test]
    fn at_most_ten_fingers_are_tracked() {
        let mut touch = Touchs::default();
        for id in 0..TOUCH_MAX as u64 {
            assert!(touch.handle_event(&ev(id, TouchPhase::Begin, 0.)).unwrap().is_none());
        }
        assert!(touch.handle_event(&ev(99, TouchPhase::Begin, 0.)).unwrap().is_some());
        assert_eq!(touch.len(), TOUCH_MAX);
    }

    #[test]
    fn a_released_finger_is_forgotten_at_the_end_of_the_frame() {
        let mut touch = Touchs::default();
        touch.handle_event(&ev(1, TouchPhase::Begin, 0.));
        touch.end_frame();
        touch.handle_event(&ev(1, TouchPhase::End, 3.));
        assert_eq!(touch.len(), 0);
        assert_eq!(touch.released().count(), 1);

        touch.end_frame();
        assert_eq!(touch.released().count(), 0);
        assert!(touch.get(TouchID::from(1)).is_none());
    }

    #[test]
    fn several_fingers_can_be_borrowed_mutably() {
        let mut touch = Touchs::default();
        touch.handle_event(&ev(1, TouchPhase::Begin, 1.));
        touch.handle_event(&ev(2, TouchPhase::Begin, 2.));
        let (one, two, missing) = (TouchID::from(1), TouchID::from(2), TouchID::from(3));

        let [a, b] = touch.get_many_mut([one, two]).unwrap();
        std::mem::swap(&mut a.pos, &mut b.pos);
        assert_eq!(touch.get(one).unwrap().pos, vec2(2., 0.));

        assert!(touch.get_many_mut([one, one]).is_none());
        assert!(touch.get_many_mut([one, missing]).is_none());
    }

    #[test]
    fn a_move_without_a_begin_is_given_back() {
        let mut touch = Touchs::default();
        assert!(touch.handle_event(&ev(7, TouchPhase::Move, 1.)).unwrap().is_some());
        assert_eq!(touch.len(), 0);
    }
}

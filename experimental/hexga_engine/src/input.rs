//! [`Input`]: the keyboard and the mouse of the current frame, like [`Draw`] is for drawing.
use super::*;

/// Every item of the input of the event loop. Its `prelude` and `traits` are shadowed by the ones below, which extend them.
pub use crate::event_loop::input::*;



singleton_zst!(
    /// The keyboard and the mouse during the current frame (a frame ends after each draw).
    ///
    /// A singleton like [`Draw`]: read it anywhere with [`ButtonInput`] and [`MouseInput`].
    ///
    /// ```ignore
    /// if Input.is_pressed(KeyCode::Space) { jump(); }
    /// if Input.is_down(MouseButton::Left) { shoot_at(Input.mouse_pos()); }
    /// ```
    ///
    /// [`ButtonInput::is_pressed`] stays true until the end of the frame, so with several updates
    /// before a draw, every update sees the press.
    pub struct Input;
);

impl Input {
    /// A copy of the whole state (keyboard, mouse).
    pub fn state(&self) -> InputState {
        INPUT.get_mut().clone()
    }
    /// A copy of the fingers on the screen, read with [`FrameChanges`]. The mouse is always the first one, while its left button is
    /// down: no need to handle it on its own.
    ///
    /// ```ignore
    /// for (id, touch) in Input.touchs().down() {
    ///     DrawCircle::new(touch.pos_world(), 0.5).draw();
    /// }
    /// ```
    pub fn touchs(&self) -> Touchs {
        INPUT.get_mut().touchs
    }
    /// What the fingers did during the frame: how much they scrolled, zoomed and rotated. One [`GestureEvent`] at a time in the
    /// events of the app.
    ///
    /// ```ignore
    /// let gestures = Input.gestures();
    /// camera.pos -= gestures.scroll_world();
    /// camera.scale *= gestures.zoom;
    /// camera.angle += gestures.rotate;
    /// ```
    ///
    /// The gestures over the ui too: the events of the app are only the ones the ui didn't take.
    pub fn gestures(&self) -> Gestures {
        INPUT.get_mut().gestures
    }
}

impl<B> ButtonInput<B> for Input
where
    InputState: ButtonInput<B>,
{
    fn button_state(&self, button: B) -> ButtonState {
        INPUT.get_mut().button_state(button)
    }
    fn old_button_state(&self, button: B) -> ButtonState {
        INPUT.get_mut().old_button_state(button)
    }
    fn is_pressed(&self, button: B) -> bool {
        INPUT.get_mut().is_pressed(button)
    }
    fn is_released(&self, button: B) -> bool {
        INPUT.get_mut().is_released(button)
    }
}

impl<B> ButtonActionInput<B> for Input
where
    InputState: ButtonActionInput<B>,
{
    fn button_evolution(&self, button: B, repeat: ButtonRepeat) -> ButtonEvolution {
        INPUT.get_mut().button_evolution(button, repeat)
    }
}

/// Evaluates an action with the current [`Input`]:
///
/// ```ignore
/// let jump = KeyActions::new().with_primary(Some(KeyCode::Space)).with_secondary(Some(KeyCode::Up));
/// if jump.is_requested() { jump(); }
/// ```
pub trait InputRequestable: Requestable<Input> {
    fn is_requested(&self) -> bool {
        self.is_requested_in(&Input)
    }
    fn requested_by(&self) -> Option<&Self::Item> { self.requested_by_in(&Input) }
}
impl<T: Requestable<Input> + ?Sized> InputRequestable for T {}

impl<T: Requestable<Self>> InputDirection<&Dpad<T>> for Input {
    fn direction_int(&self, dpad: &Dpad<T>) -> Vec2i {
        dpad.direction_int(self)
    }
    fn direction_float(&self, dpad: &Dpad<T>) -> Vec2 {
        dpad.direction_float(self)
    }
}
impl<T: Requestable<Self>> InputDirection<Dpad<T>> for Input {
    fn direction_int(&self, dpad: Dpad<T>) -> Vec2i {
        dpad.direction_int(self)
    }
    fn direction_float(&self, dpad: Dpad<T>) -> Vec2 {
        dpad.direction_float(self)
    }
}
/// `dpad.direction_int(Input)`, without the `&`.
impl<T: Requestable<Input>> InputDirection<Input> for Dpad<T> {
    fn direction_int(&self, input: Input) -> Vec2i {
        self.direction_int(&input)
    }
    fn direction_float(&self, input: Input) -> Vec2 {
        self.direction_float(&input)
    }
}

impl MouseInput for Input {
    fn mouse_pos(&self) -> Vec2 {
        INPUT.get_mut().mouse_pos()
    }
    fn mouse_old_pos(&self) -> Vec2 {
        INPUT.get_mut().mouse_old_pos()
    }
    fn mouse_delta(&self) -> Vec2 {
        INPUT.get_mut().mouse_delta()
    }
    fn mouse_wheel(&self) -> Vec2 {
        INPUT.get_mut().mouse_wheel()
    }
    fn is_mouse_inside(&self) -> bool {
        INPUT.get_mut().is_mouse_inside()
    }
}

/// The mouse in the current world: the positions drawn with the current matrix of [`Draw`], in its current viewport.
///
/// So the same mouse has another position after a `Draw.push_matrix`, or in each `Draw.focus`. See [`PixelWorldExt::pixel_to_world`]
/// for the cameras in 3D.
///
/// ```ignore
/// let _focus = Draw.focus(Rect2::ASPECT_16_9);
/// // Under the cursor.
/// DrawCircle::new(Input.mouse_pos_world(), 0.2).draw();
/// ```
pub trait MouseWorldExt: MouseInput {
    /// [`MouseInput::mouse_pos`] in the current world.
    fn mouse_pos_world(&self) -> Vec2 {
        Draw.pixel_to_world(self.mouse_pos())
    }
    /// [`MouseInput::mouse_old_pos`] in the current world: not where the world was in the previous frame.
    fn mouse_old_pos_world(&self) -> Vec2 {
        Draw.pixel_to_world(self.mouse_old_pos())
    }
    /// Moved since the previous frame, in the current world: to drag something.
    fn mouse_delta_world(&self) -> Vec2 {
        self.mouse_pos_world() - self.mouse_old_pos_world()
    }
}
impl<T: MouseInput + ?Sized> MouseWorldExt for T {}

/// A finger (or the mouse while it is clicked) in the current world: the positions drawn with the current matrix of [`Draw`], in its current viewport. Like
/// [`MouseWorldExt`].
pub trait TouchWorldExt {
    /// [`Touch::pos`] in the current world.
    fn pos_world(&self) -> Vec2;
    /// [`Touch::old_pos`] in the current world: not where the world was in the previous frame.
    fn old_pos_world(&self) -> Vec2;
    /// [`Touch::origin`] in the current world: not where the world was when the finger went down.
    fn origin_world(&self) -> Vec2;
    /// [`Touch::delta`] in the current world.
    fn delta_world(&self) -> Vec2 {
        self.pos_world() - self.old_pos_world()
    }
    /// [`Touch::delta_origin`] in the current world.
    fn delta_origin_world(&self) -> Vec2 {
        self.pos_world() - self.origin_world()
    }
}
impl TouchWorldExt for Touch {
    fn pos_world(&self) -> Vec2 {
        Draw.pixel_to_world(self.pos)
    }
    fn old_pos_world(&self) -> Vec2 {
        Draw.pixel_to_world(self.old_pos)
    }
    fn origin_world(&self) -> Vec2 {
        Draw.pixel_to_world(self.origin)
    }
}

/// The gestures in the current world: the positions drawn with the current matrix of [`Draw`], in its current viewport. Like
/// [`TouchWorldExt`].
pub trait GestureWorldExt {
    /// [`Gestures::pos`] in the current world: the center of the fingers.
    fn pos_world(&self) -> Vec2;
    /// [`Gestures::scroll`] in the current world.
    fn scroll_world(&self) -> Vec2;
}
impl GestureWorldExt for Gestures {
    fn pos_world(&self) -> Vec2 {
        Draw.pixel_to_world(self.pos)
    }
    fn scroll_world(&self) -> Vec2 {
        Draw.pixel_to_world(self.pos) - Draw.pixel_to_world(self.pos - self.scroll)
    }
}

pub mod prelude {
    pub use super::traits::*;
    pub use super::Input;
    pub use crate::event_loop::input::prelude::*;
}

pub mod traits {
    pub use super::{GestureWorldExt, InputRequestable, MouseWorldExt, TouchWorldExt};
    pub use crate::event_loop::input::traits::*;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Requested or not, whatever the input is.
    struct Fixed(bool);
    impl Requestable<Input> for Fixed {
        type Item = Self;
        fn requested_by_in(&self, _: &Input) -> Option<&Self> {
            self.0.then_some(self)
        }
    }

    #[test]
    fn direction_from_the_input_or_the_dpad() {
        let dpad = Dpad { up: Fixed(false), down: Fixed(true), left: Fixed(false), right: Fixed(false) };
        assert_eq!(dpad.direction_int(Input), vec2i(0, -1));
        assert_eq!(dpad.direction_int(&Input), vec2i(0, -1));
        assert_eq!(Input.direction_int(&dpad), vec2i(0, -1));
        assert_eq!(Input.direction_float(dpad), vec2(0., -1.));
    }
}

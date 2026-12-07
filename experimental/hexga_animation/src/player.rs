use super::*;

/// The playback state of an [`AnimationOf`]: where it is, how fast it goes, if it loops...
///
/// Separated from the animation, so the same animation can be played by many players (one per entity...).
///
/// ```ignore
/// player.update(dt);
/// let image = player.value(&animation);
/// ```
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub struct AnimationPlayer {
    /// Time played since the start, already scaled by the speed.
    pub time: Duration,
    /// `1.0` is the normal speed, `2.0` twice as fast.
    pub speed: float,
    pub paused: bool,
    /// Loops at the end of the animation, otherwise it stays on the last frame.
    pub repeat: bool, // Todo remove repeat. An animation should be able to finish. If it loop it's defined by the model
}

impl Default for AnimationPlayer {
    fn default() -> Self {
        Self::new()
    }
}

impl Updatable for AnimationPlayer {
    /// Advances by `dt` (scaled by the speed), unless paused.
    fn update(&mut self, dt: Duration) {
        if !self.paused {
            self.time += dt * self.speed;
        }
    }
}

impl AnimationPlayer {
    pub const fn new() -> Self {
        Self {
            time: Duration::from_secs(0.),
            speed: 1.,
            paused: false,
            repeat: true,
        }
    }

    pub const fn with_speed(self, speed: float) -> Self {
        Self { speed, ..self }
    }
    pub const fn with_paused(self, paused: bool) -> Self {
        Self { paused, ..self }
    }
    pub const fn with_repeat(self, repeat: bool) -> Self {
        Self { repeat, ..self }
    }
    pub const fn with_time(self, time: Duration) -> Self {
        Self { time, ..self }
    }

    pub fn restart(&mut self) -> &mut Self {
        self.time = Duration::default();
        self
    }

    /// The time inside the animation: looped when it repeats, else it stays at the end.
    pub fn time_in<T, S>(&self, animation: &AnimationOf<T, S>) -> Duration {
        let duration = animation.duration();
        if self.repeat && duration > Duration::default() {
            let time = self.time % duration;
            // Played backward (negative speed): `%` keeps the sign.
            if time < Duration::default() { time + duration } else { time }
        } else {
            self.time
        }
    }

    /// Played until the end, and doesn't repeat.
    pub fn is_finished<T, S>(&self, animation: &AnimationOf<T, S>) -> bool {
        !self.repeat && self.time >= animation.duration()
    }

    pub fn index<T, S>(&self, animation: &AnimationOf<T, S>) -> Option<usize> {
        animation.index_at(self.time_in(animation))
    }
    pub fn frame<'a, T, S>(&self, animation: &'a AnimationOf<T, S>) -> Option<&'a AnimationFrame<T>> {
        animation.frame_at(self.time_in(animation))
    }
    /// The value of the current frame (the image, the texture...). `None` when the animation is empty.
    pub fn value<'a, T, S>(&self, animation: &'a AnimationOf<T, S>) -> Option<&'a T> {
        animation.value_at(self.time_in(animation))
    }
}

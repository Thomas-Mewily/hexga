//! [`IAnimationPlayer`]: the playback state of a model. [`AnimationPlayer`] plays one model, a [`NonEmptyStack`](hexga_utils::non_empty_stack::NonEmptyStack) of players
//! is interrupted, a [`NonEmptyVecDeque`](hexga_utils::non_empty_vec_deque::NonEmptyVecDeque) of players plays one after the other.
use super::*;

/// The playback state of a model `M`: where it is, how fast it goes, if it is paused...
///
/// Separated from the model, so the same model can be played by many players (one per entity...).
/// [`Animation`] keeps a model and its player together.
pub trait IAnimationPlayer<M: ?Sized> {
    type Value;

    /// Advances by `dt`. Returns the part of `dt` that was not used: when it finished during it, else zero.
    fn update(&mut self, model: &M, dt: Duration) -> Duration;

    /// The current value. `None` when there is nothing to show.
    fn value(&self, model: &M) -> Option<Self::Value>;

    /// Played until its end, and doesn't repeat.
    fn is_finished(&self, model: &M) -> bool;

    /// Plays from the start.
    fn restart(&mut self, model: &M);
}

/// Plays a single [`IAnimationModel`]: its time, its speed, and if it is paused.
///
/// The model decides if it repeats (see [`IAnimationModel::repeat`]).
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub struct AnimationPlayer {
    /// Time played since the start of the cycle, already scaled by the speed.
    pub time: Duration,
    /// `1.0` is the normal speed, `2.0` twice as fast, `-1.0` backward.
    pub speed: float,
    pub paused: bool,
}

impl Default for AnimationPlayer {
    fn default() -> Self {
        Self::new()
    }
}

impl AnimationPlayer {
    pub const fn new() -> Self {
        Self { time: Duration::from_secs(0.), speed: 1., paused: false }
    }

    pub const fn with_speed(self, speed: float) -> Self {
        Self { speed, ..self }
    }
    pub const fn with_paused(self, paused: bool) -> Self {
        Self { paused, ..self }
    }
    pub const fn with_time(self, time: Duration) -> Self {
        Self { time, ..self }
    }

    /// The time inside the cycle of a model of this duration, `0..=duration`.
    pub fn time_in(&self, duration: Duration) -> Duration {
        self.time.clamp_partial(Duration::default(), duration)
    }
}

impl<M> IAnimationPlayer<M> for AnimationPlayer
where
    M: IAnimationModel + ?Sized,
{
    type Value = M::Value;

    fn update(&mut self, model: &M, dt: Duration) -> Duration {
        if self.paused || self.speed == 0. {
            return Duration::default();
        }
        let zero = Duration::default();
        let duration = model.duration();
        let time = self.time + dt * self.speed;

        if model.repeat() {
            self.time = if duration > zero {
                // Backward (negative speed): `%` keeps the sign.
                let wrapped = time % duration;
                if wrapped < zero { wrapped + duration } else { wrapped }
            } else {
                zero
            };
            return zero;
        }

        // Stops at the end it goes to: what goes past it is not used.
        let (end, past) = if self.speed > 0. { (duration, time - duration) } else { (zero, zero - time) };
        if past >= zero {
            self.time = end;
            past / self.speed.abs()
        } else {
            self.time = time;
            zero
        }
    }

    fn value(&self, model: &M) -> Option<Self::Value> {
        model.value_at(self.time_in(model.duration()))
    }

    fn is_finished(&self, model: &M) -> bool {
        if model.repeat() {
            return false;
        }
        if self.speed >= 0. { self.time >= model.duration() } else { self.time <= Duration::default() }
    }

    /// Backward (negative speed), it starts at the end.
    fn restart(&mut self, model: &M) {
        self.time = if self.speed < 0. { model.duration() } else { Duration::default() };
    }
}

/// The last player pushed plays (it interrupts the other ones): it is popped when it finishes, and the previous one
/// continues with the time that was left. The first one is never popped.
///
/// Pause one with [`DerefMut`] (the current one) or [`GetMut`].
impl<M, P, S> IAnimationPlayer<M> for NonEmptyStackOf<P, S>
where
    M: ?Sized,
    P: IAnimationPlayer<M>,
    S: NonEmptyStackPolicy,
{
    type Value = P::Value;

    fn update(&mut self, model: &M, mut dt: Duration) -> Duration {
        loop {
            let rest = (**self).update(model, dt);
            if self.len() > 1 && (**self).is_finished(model) {
                NonEmptyStackOf::pop(self);
                dt = rest;
                continue;
            }
            return rest;
        }
    }
    fn value(&self, model: &M) -> Option<Self::Value> {
        (**self).value(model)
    }
    fn is_finished(&self, model: &M) -> bool {
        self.len() == 1 && (**self).is_finished(model)
    }
    /// Restarts the current one.
    fn restart(&mut self, model: &M) {
        (**self).restart(model);
    }
}

/// The players play one after the other, from the front: the front is popped when it finishes, and the next one
/// starts with the time that was left. The last one is never popped. [`Push`] a player to play it after the others.
impl<M, P, S> IAnimationPlayer<M> for NonEmptyVecDequeOf<P, S>
where
    M: ?Sized,
    P: IAnimationPlayer<M>,
    S: NonEmptyVecDequePolicy,
{
    type Value = P::Value;

    fn update(&mut self, model: &M, mut dt: Duration) -> Duration {
        loop {
            let rest = (**self).update(model, dt);
            if self.len() > 1 && (**self).is_finished(model) {
                PopFront::pop_front(self);
                dt = rest;
                continue;
            }
            return rest;
        }
    }
    fn value(&self, model: &M) -> Option<Self::Value> {
        (**self).value(model)
    }
    fn is_finished(&self, model: &M) -> bool {
        self.len() == 1 && (**self).is_finished(model)
    }
    /// Restarts the current one.
    fn restart(&mut self, model: &M) {
        (**self).restart(model);
    }
}

use super::*;
use hexga_number::prelude::*;
use hexga_time::prelude::*;
use hexga_typedef::float;
use hexga_utils::Restart;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// An [`IAnimation`] going to a destination value in a given duration, along an easing: [`Tween`] and [`Spring`].
pub trait ITween<F = float>: IAnimation<F>
where
    F: Float,
{
    /// The elapsed time, `0..=duration`.
    fn time(&self) -> TimeOf<F>;
    fn set_time(&mut self, time: TimeOf<F>);
    fn duration(&self) -> DurationOf<F>;

    /// Goes from the current value to `dest`, during the same duration.
    fn animate_to(&mut self, dest: Self::Value) -> &mut Self;

    /// Goes the other way (see the implementation for what is swapped), the elapsed time is kept.
    fn reverse(&mut self) -> &mut Self;

    /// [`Self::reverse`], then [`Restart::restart`].
    fn reset_reverse(&mut self) -> &mut Self {
        self.reverse().restart();
        self
    }

    /// The progress: `0.` at the beginning, `1.` at the end.
    fn coef(&self) -> F {
        let duration = self.duration().secs();
        if duration.is_zero() {
            return F::ONE;
        }
        self.time().secs().remap_unchecked(F::ZERO..duration, F::ZERO..F::ONE)
    }
}

/// Moves `time` by `dt` inside `0..=duration`, and returns what goes past the end (or before the beginning with a
/// negative `dt`).
fn advance<F: Float>(time: &mut TimeOf<F>, duration: DurationOf<F>, dt: DurationOf<F>) -> DurationOf<F> {
    let next = *time + dt;
    *time = if next > duration {
        duration
    } else if next < zero() {
        zero()
    } else {
        next
    };
    next - *time
}

/// Animates a value from `from` to `dest` during `duration`, with an [`Easing`].
///
/// [`ITween::reverse`] swaps `from` and `dest`. [`EvalWithCoef`] gives the value at any progress.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Tween<T, F: Float = float> {
    pub from: T,
    pub dest: T,

    /// The elapsed time, `0..=duration`.
    pub time: TimeOf<F>,
    pub duration: DurationOf<F>,

    pub ease: Easing<F>,
}

impl<T: Copy, F: Float> Tween<T, F> {
    /// A tween that stays on `val`.
    pub fn new(val: T) -> Self {
        Self { from: val, dest: val, time: zero(), duration: zero(), ease: Default::default() }
    }
}

impl<T, F> Update<DurationOf<F>> for Tween<T, F>
where
    F: Float,
{
    type Output = DurationOf<F>;
    fn update(&mut self, dt: DurationOf<F>) -> DurationOf<F> {
        advance(&mut self.time, self.duration, dt)
    }
}
impl<T, F: Float> Finishable for Tween<T, F> {
    fn is_finished(&self) -> bool {
        self.time >= self.duration
    }
}

impl<T, F> Restart for Tween<T, F>
where
    T: Lerp<F, Output = T> + Copy,
    F: Float,
{
    fn restart(&mut self) {
        self.time = zero();
    }
}
impl<T, F> IAnimation<F> for Tween<T, F>
where
    T: Lerp<F, Output = T> + Copy,
    F: Float,
{
    type Value = T;

    /// Always `Some`.
    fn value(&self) -> Option<T> {
        Some((*self).eval(self.coef()))
    }
}

impl<T, F> ITween<F> for Tween<T, F>
where
    T: Lerp<F, Output = T> + Copy,
    F: Float,
{
    fn time(&self) -> TimeOf<F> {
        self.time
    }
    fn set_time(&mut self, time: TimeOf<F>) {
        self.time = time;
    }
    fn duration(&self) -> DurationOf<F> {
        self.duration
    }
    fn animate_to(&mut self, dest: T) -> &mut Self {
        self.from = (*self).eval(self.coef());
        self.dest = dest;
        self.restart();
        self
    }
    /// Swaps `from` and `dest`.
    fn reverse(&mut self) -> &mut Self {
        std::mem::swap(&mut self.from, &mut self.dest);
        self
    }
}

/// The value at the progress `coef`, without time: `0.` is the beginning, `1.` the end.
impl<T, F> EvalWithCoef<F> for Tween<T, F>
where
    T: Lerp<F, Output = T> + Copy,
    F: Float,
{
    type Output = T;

    /// `from` and `dest` exactly at the ends, whatever the easing gives there.
    fn eval(self, coef: F) -> T {
        if coef >= F::ONE {
            self.dest
        } else if coef <= F::ZERO {
            self.from
        } else {
            self.eval_unclamped(coef)
        }
    }

    fn eval_unclamped(self, coef: F) -> T {
        self.from.ease_unclamped(self.dest, coef, self.ease)
    }
}

/// Like a [`Tween`] for real time: it only knows its current `value`, which [`Update::update`] moves toward `dest`.
/// So `dest` can change at any time without a jump.
///
/// With a `dest` that doesn't move, it follows the same curve as a [`Tween`]. The easings that overshoot (back, elastic)
/// are only accurate in that case. It only plays forward: a negative `dt` moves the time back, not the value.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Spring<T, F: Float = float> {
    pub value: T,
    pub dest: T,

    /// The elapsed time, `0..=duration`.
    pub time: TimeOf<F>,
    pub duration: DurationOf<F>,

    pub ease: Easing<F>,
}

impl<T: Copy, F: Float> Spring<T, F> {
    /// A spring that stays on `val`.
    pub fn new(val: T) -> Self {
        Self { value: val, dest: val, time: zero(), duration: zero(), ease: Default::default() }
    }
}

impl<T, F> Update<DurationOf<F>> for Spring<T, F>
where
    T: Lerp<F, Output = T> + Copy,
    F: Float,
{
    type Output = DurationOf<F>;

    /// Moves `value` toward `dest`.
    fn update(&mut self, dt: DurationOf<F>) -> DurationOf<F> {
        let previous = self.coef();
        let unused = advance(&mut self.time, self.duration, dt);
        let coef = self.coef();

        if coef >= F::ONE {
            self.value = self.dest;
        } else if coef > previous {
            // The part of the remaining distance that the easing covers during this step.
            let eased = self.ease.eval_unclamped(previous);
            let remaining = F::ONE - eased;
            let tiny = F::HALF / (F::TEN * F::TEN * F::TEN);
            let part = if remaining > tiny || remaining < F::ZERO - tiny {
                (self.ease.eval_unclamped(coef) - eased) / remaining
            } else {
                // The easing is already at its end: what is left of the time is used linearly.
                (coef - previous) / (F::ONE - previous)
            };
            // Close to `remaining == 0` with a `dest` that moved, the part would be huge.
            let part = if part > F::ONE {
                F::ONE
            } else if part < F::ZERO - F::ONE {
                F::ZERO - F::ONE
            } else {
                part
            };
            self.value = self.value.lerp_unclamped(self.dest, part);
        }
        unused
    }
}
/// The time is over: the value is at `dest`.
impl<T, F: Float> Finishable for Spring<T, F> {
    fn is_finished(&self) -> bool {
        self.time >= self.duration
    }
}

/// Restarts the time, from the current value.
impl<T, F> Restart for Spring<T, F>
where
    T: Lerp<F, Output = T> + Copy,
    F: Float,
{
    fn restart(&mut self) {
        self.time = zero();
    }
}
impl<T, F> IAnimation<F> for Spring<T, F>
where
    T: Lerp<F, Output = T> + Copy,
    F: Float,
{
    type Value = T;

    /// Always `Some`.
    fn value(&self) -> Option<T> {
        Some(self.value)
    }
}

impl<T, F> ITween<F> for Spring<T, F>
where
    T: Lerp<F, Output = T> + Copy,
    F: Float,
{
    fn time(&self) -> TimeOf<F> {
        self.time
    }
    fn set_time(&mut self, time: TimeOf<F>) {
        self.time = time;
    }
    fn duration(&self) -> DurationOf<F> {
        self.duration
    }
    fn animate_to(&mut self, dest: T) -> &mut Self {
        self.dest = dest;
        self.restart();
        self
    }
    /// Swaps `value` and `dest`.
    fn reverse(&mut self) -> &mut Self {
        std::mem::swap(&mut self.value, &mut self.dest);
        self
    }
}

/// Goes on from the current value of the spring: a tween from it to `dest`, during the time that was left.
impl<T, F> From<Spring<T, F>> for Tween<T, F>
where
    T: Copy,
    F: Float,
{
    fn from(spring: Spring<T, F>) -> Self {
        let duration = spring.duration - spring.time;
        Self { from: spring.value, dest: spring.dest, time: zero(), duration, ease: spring.ease }
    }
}

/// Goes on exactly like the tween: from its current value, at the same time.
impl<T, F> From<Tween<T, F>> for Spring<T, F>
where
    T: Lerp<F, Output = T> + Copy,
    F: Float,
{
    fn from(tween: Tween<T, F>) -> Self {
        let value = tween.eval(tween.coef());
        Self { value, dest: tween.dest, time: tween.time, duration: tween.duration, ease: tween.ease }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Secs = TimeOf<f32>;

    #[test]
    fn tween_goes_from_a_value_to_the_next_one() {
        let secs = Secs::from_secs;
        let mut tween = Tween::<f32, f32>::new(0.);
        tween.duration = secs(2.);
        tween.animate_to(10.);
        assert_eq!(tween.value(), Some(0.));
        assert_eq!(tween.update(secs(1.)), secs(0.));
        assert_eq!(tween.value(), Some(5.));
        assert!(!tween.is_finished());
        assert_eq!(tween.update(secs(3.)), secs(2.));
        assert_eq!(tween.value(), Some(10.));
        assert!(tween.is_finished());
        assert_eq!(tween.update(secs(-5.)), secs(-3.));
        assert_eq!(tween.value(), Some(0.));
        assert_eq!(tween.eval(0.5), 5.);
        assert_eq!(tween.eval_unclamped(2.), 20.);

        tween.update(secs(0.5));
        assert_eq!(tween.reverse().value(), Some(7.5));
        assert_eq!(tween.reset_reverse().value(), Some(0.));
        assert_eq!(tween.time, secs(0.));
    }

    #[test]
    fn spring_follows_the_tween_curve_and_a_moving_dest() {
        let secs = Secs::from_secs;
        let mut tween = Tween::<f32, f32>::new(0.);
        let mut spring = Spring::<f32, f32>::new(0.);
        tween.duration = secs(1.);
        spring.duration = secs(1.);
        tween.ease = Easing::QuadInOut;
        spring.ease = Easing::QuadInOut;
        tween.animate_to(10.);
        spring.animate_to(10.);
        for _ in 0..7 {
            tween.update(secs(0.125));
            spring.update(secs(0.125));
            assert!((tween.value().unwrap() - spring.value).abs() < 0.001);
        }

        let before = spring.value;
        spring.dest = -10.;
        assert_eq!(spring.value, before);
        assert_eq!(spring.update(secs(1.)), secs(0.875));
        assert_eq!(spring.value, -10.);
        assert!(spring.is_finished());
    }

    #[test]
    fn tween_and_spring_convert_without_a_jump() {
        let secs = Secs::from_secs;
        let mut tween = Tween::<f32, f32>::new(0.);
        tween.duration = secs(1.);
        tween.animate_to(10.);
        tween.update(secs(0.25));

        let mut spring = Spring::from(tween);
        assert_eq!(spring.value, 2.5);
        spring.update(secs(0.25));
        assert!((spring.value - 5.).abs() < 0.001);

        let back = Tween::from(spring);
        assert_eq!(back.value(), Some(spring.value));
        assert_eq!(back.duration, secs(0.5));
    }
}

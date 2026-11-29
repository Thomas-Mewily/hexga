use super::*;

/// Animates a value from `src` to `dest`, starting at `begin` and lasting `duration`, with an [`Easing`].
///
/// The time is passed by value: [`Tween::get`] gives the value at a given time.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Tween<T, F : Float = float> {
    pub from: T,
    pub dest: T,

    pub begin: TimeOf<F>,
    pub duration: DurationOf<F>,

    pub ease: Easing<F>,
}

impl<T, F> Tween<T, F>
where
    T: Lerp<F, Output = T> + Copy,
    F: Float,
{
    /// A tween that stays on `val`.
    pub fn new(val: T) -> Self {
        Self { from: val, dest: val, begin: zero(), duration: zero(), ease: ___() }
    }

    pub fn end(&self) -> TimeOf<F> {
        self.begin + self.duration
    }

    /// Animates from the current value to `dest`, starting at `time`.
    pub fn animate_to(&mut self, time: TimeOf<F>, dest: T) -> &mut Self {
        self.from = self.get(time);
        self.dest = dest;
        self.begin = time;
        self
    }

    /// The progress at `time`: `0.` at the beginning, `1.` at the end. Not clamped.
    pub fn time_to_coef(&self, time: TimeOf<F>) -> F {
        let duration = self.duration.secs();
        if duration.is_zero() { F::ONE } else { (time - self.begin).secs() / duration }
    }

    /// The value at `time`.
    pub fn get(&self, time: TimeOf<F>) -> T {
        self.get_from_coef(self.time_to_coef(time))
    }

    /// The value at the progress `coef`: `src` before `0.`, `dest` after `1.`.
    pub fn get_from_coef(&self, coef: F) -> T {
        if coef >= F::ONE {
            return self.dest;
        }
        if coef <= F::ZERO {
            return self.from;
        }
        self.from.lerp_unclamped(self.dest, self.ease.apply(coef))
    }
}

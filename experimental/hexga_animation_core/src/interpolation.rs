//! How the value between two keyframes is computed: [`IInterpolation`], [`Step`] and [`Interpolation`].
use super::*;

/// The keyframes in the order they play: the frames, then with ping-pong the same ones backward (`a b c b`), without
/// the last one (and without the first one when it repeats, as the next cycle starts with it).
#[derive(Debug)]
pub struct Keyframes<'a, T> {
    frames: &'a [AnimationFrame<T>],
    /// When each frame ends, played forward.
    ends: &'a [Duration],
    repeat: bool,
    ping_pong: bool,
}
impl<T> Clone for Keyframes<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for Keyframes<'_, T> {}

/// The number of positions played in a cycle: more than the frames with ping-pong.
impl<T> Length for Keyframes<'_, T> {
    fn len(&self) -> usize {
        let len = self.frames.len();
        match (self.ping_pong && len > 1, self.repeat) {
            (false, _) => len,
            (true, true) => 2 * len - 2,
            (true, false) => 2 * len - 1,
        }
    }
}

impl<'a, T> Keyframes<'a, T> {
    pub(crate) fn new(frames: &'a [AnimationFrame<T>], ends: &'a [Duration], repeat: bool, ping_pong: bool) -> Self {
        Self { frames, ends, repeat, ping_pong }
    }

    /// Starts again after the last one.
    pub fn repeat(&self) -> bool {
        self.repeat
    }
    /// The index of the frame played at the position `index`.
    pub fn frame_index(&self, index: usize) -> usize {
        let len = self.frames.len();
        if index < len { index } else { 2 * len - 2 - index }
    }
    pub fn frame(&self, index: usize) -> &'a AnimationFrame<T> {
        &self.frames[self.frame_index(index)]
    }
    /// When the position `index` ends, since the start of the cycle.
    pub fn end(&self, index: usize) -> Duration {
        let len = self.frames.len();
        if index < len {
            return self.ends[index];
        }
        // Backward: the frames from the one before the last, down to this one.
        let frame = self.frame_index(index);
        let start = if frame == 0 { Duration::default() } else { self.ends[frame - 1] };
        self.ends[len - 1] + (self.ends[len - 2] - start)
    }
    /// The duration of a cycle.
    pub fn duration(&self) -> Duration {
        match self.len() {
            0 => Duration::default(),
            len => self.end(len - 1),
        }
    }
    /// The position played at `time`: the first one that ends after it, clamped to the last one.
    pub fn index_at(&self, time: Duration) -> usize {
        let (mut low, mut high) = (0, self.len().saturating_sub(1));
        while low < high {
            let middle = (low + high) / 2;
            if self.end(middle) <= time {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        low
    }
    /// The frames in the order they play.
    pub fn iter(self) -> impl Iterator<Item = &'a AnimationFrame<T>> {
        (0..self.len()).map(move |index| self.frame(index))
    }
}

/// How the value of an [`AnimationModel`] is computed at a time, from its keyframes.
pub trait IInterpolation<T> {
    /// The value at `time`, in `0..=duration`.
    ///
    /// `frames` is not empty. The position `i` ends at `frames.end(i)` (it starts at the end of the previous one).
    /// When it repeats, the last one goes to the first one.
    fn interpolate(&self, frames: Keyframes<'_, T>, time: Duration) -> T;
}

/// Each value is shown during its duration, without any interpolation: the frames of a gif, of a sprite sheet...
///
/// Works with any value: it is only cloned.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Step;

impl<T: Clone> IInterpolation<T> for Step {
    fn interpolate(&self, frames: Keyframes<'_, T>, time: Duration) -> T {
        frames.frame(frames.index_at(time)).value.clone()
    }
}

/// How the value between two keyframes is computed, for the values that can be interpolated ([`Lerp`]): a color, a position...
///
/// A keyframe starts at its value, and goes to the value of the next one during its duration. The last one goes to the
/// first one when the animation repeats, else it stays on its value.
///
/// Serialized as `step`, `lerp(<easing>)` (ex: `lerp(linear)`, `lerp(quad_in)`) or `bezier`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum Interpolation<E = Easing> {
    /// Each value is shown during its duration, like [`Step`].
    #[default]
    Step,
    /// From a value to the next one, along an easing ([`Easing::Linear`] for a constant speed).
    Lerp(E),
    /// A smooth curve through every value (a cubic Bézier, whose handles come from the previous and the next values:
    /// a Catmull-Rom spline), so the speed doesn't change abruptly at a keyframe.
    Bezier,
}

/// The constants give the type of the easing: `Interpolation::Bezier` alone doesn't (the default type parameters are
/// not used to infer a type).
impl Interpolation {
    /// [`Interpolation::Step`].
    pub const STEP: Self = Self::Step;
    /// [`Interpolation::Lerp`] with [`Easing::Linear`].
    pub const LINEAR: Self = Self::Lerp(Easing::Linear);
    /// [`Interpolation::Bezier`].
    pub const BEZIER: Self = Self::Bezier;
    /// [`Interpolation::Lerp`] along an easing (ex: `Interpolation::lerp(Easing::QuadInOut)`).
    pub const fn lerp(easing: Easing) -> Self {
        Self::Lerp(easing)
    }
}

impl<T, E> IInterpolation<T> for Interpolation<E>
where
    T: Lerp<float, Output = T> + Clone,
    E: EvalWithCoef<float, Output = float> + Copy,
{
    fn interpolate(&self, frames: Keyframes<'_, T>, time: Duration) -> T {
        let i = frames.index_at(time);
        let (len, repeat) = (frames.len(), frames.repeat());
        let current = frames.frame(i);
        // The next keyframe, if the value goes somewhere.
        let next = if i + 1 < len { Some(i + 1) } else if repeat && len > 1 { Some(0) } else { None };
        let Some(next) = next else {
            return current.value.clone();
        };
        let start = frames.end(i) - current.duration;
        let duration = current.duration.secs();
        let coef = if duration > 0. { (time - start).secs() / duration } else { 1. };

        match self {
            Self::Step => current.value.clone(),
            Self::Lerp(easing) => current.value.clone().ease(frames.frame(next).value.clone(), coef, *easing),
            Self::Bezier => {
                let previous = if i > 0 { Some(i - 1) } else if repeat && len > 1 { Some(len - 1) } else { None };
                let after = if next + 1 < len { Some(next + 1) } else if repeat { Some((next + 1) % len) } else { None };
                catmull_rom(frames, i, next, previous, after, coef.clamp(0., 1.))
            }
        }
    }
}

/// A Catmull-Rom spline from `p1` to `p2`, timed by the durations of the frames (the non-uniform one: the speed is
/// continuous in time), with the pyramidal algorithm of Barry and Goldman: only lerps, so it works for any [`Lerp`] value.
///
/// A missing previous (or next) keyframe is the same as the first (or last) one.
fn catmull_rom<T>(frames: Keyframes<'_, T>, i1: usize, i2: usize, i0: Option<usize>, i3: Option<usize>, coef: float) -> T
where
    T: Lerp<float, Output = T> + Clone,
{
    let value = |i: usize| frames.frame(i).value.clone();
    let (p1, p2) = (value(i1), value(i2));
    let d1 = frames.frame(i1).duration.secs();
    if d1 <= 0. {
        return p2;
    }
    let p0 = i0.map(value).unwrap_or_else(|| p1.clone());
    let p3 = i3.map(value).unwrap_or_else(|| p2.clone());
    // The knots: when each value is reached. A missing or empty spacing is the one of the current frame.
    let spacing = |i: Option<usize>| i.map(|i| frames.frame(i).duration.secs()).filter(|d| *d > 0.).unwrap_or(d1);
    let (t1, t2) = (0., d1);
    let t0 = t1 - spacing(i0);
    let t3 = t2 + spacing(Some(i2));
    let t = coef * d1;

    let lerp = |a: T, b: T, from: float, to: float| a.lerp_unclamped(b, (t - from) / (to - from));
    let a1 = lerp(p0, p1.clone(), t0, t1);
    let a2 = lerp(p1, p2.clone(), t1, t2);
    let a3 = lerp(p2, p3, t2, t3);
    let b1 = lerp(a1, a2.clone(), t0, t2);
    let b2 = lerp(a2, a3, t1, t3);
    lerp(b1, b2, t1, t2)
}

//! [`AnimationModel`]: keyframes, and how the values between them are computed.
use super::*;
#[cfg(feature = "serde")]
use serde::ser::SerializeStruct;

/// A keyframe of an [`AnimationModel`]: a value (an image, a color...), and the duration until the next keyframe.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Default, PartialEq, PartialOrd, Debug)]
pub struct AnimationFrame<T> {
    pub value: T,
    pub duration: Duration,
}

impl<T> AnimationFrame<T> {
    pub const fn new(value: T, duration: Duration) -> Self {
        Self { value, duration }
    }

    pub fn map<U, F>(self, f: F) -> AnimationFrame<U>
    where
        F: FnOnce(T) -> U,
    {
        AnimationFrame::new(f(self.value), self.duration)
    }
}

/// A single animation made of keyframes: each value lasts its duration, see [`IAnimationModel`].
///
/// - `T`: the value of a keyframe (an image, a texture, a color, a position...).
/// - `I`: how the value between two keyframes is computed ([`IInterpolation`]):
///   - [`Step`] (the default): each value is shown during its duration. Works with any value.
///   - [`Interpolation`]: step, lerp with an easing, or bezier, chosen at runtime (and saved). For the values that can be
///     interpolated (colors, positions...).
///
/// It repeats by default (see [`Self::set_repeat`]).
///
/// [`Load`] and [`Save`] with the serde formats, like `(frames: [(value: ..., duration: 0.1), ...], repeat: false,
/// interpolation: bezier)`: `repeat` is omitted when it is `true`, `ping_pong` when it is `false`, and `interpolation` when it is the default one.
pub struct AnimationModel<T, I = Step> {
    frames: Vec<AnimationFrame<T>>,
    /// When each frame ends, since the start: to find the frame at a time with a binary search.
    ends: Vec<Duration>,
    repeat: bool,
    ping_pong: bool,
    interpolation: I, // Todo: interpolation stored per AnimationFrame ?
}

/// The constructors make a model without interpolation ([`Step`]): see [`AnimationModel::with_interpolation`] for the
/// other ones (the default type parameters are not used to infer a type).
impl<T> AnimationModel<T> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Every value lasts the same duration, like the frames of a sprite sheet.
    pub fn from_values<V>(values: V, duration: Duration) -> Self
    where
        V: IntoIterator<Item = T>,
    {
        values.into_iter().map(|value| AnimationFrame::new(value, duration)).collect()
    }
}

impl<T, I> AnimationModel<T, I> {
    /// Starts again at the end (`true` by default), otherwise it stays on the last value and finishes.
    pub fn set_repeat(&mut self, repeat: bool) -> &mut Self {
        self.repeat = repeat;
        self
    }
    pub fn with_repeat(mut self, repeat: bool) -> Self {
        self.repeat = repeat;
        self
    }

    /// Plays the frames in order, then in reverse (`false` by default): `a b c` plays as `a b c b`, then starts again.
    /// Without [`Self::repeat`], it ends on the first frame: `a b c b a`.
    pub fn set_ping_pong(&mut self, ping_pong: bool) -> &mut Self {
        self.ping_pong = ping_pong;
        self
    }
    pub fn with_ping_pong(mut self, ping_pong: bool) -> Self {
        self.ping_pong = ping_pong;
        self
    }
    pub fn ping_pong(&self) -> bool {
        self.ping_pong
    }

    pub fn interpolation(&self) -> &I {
        &self.interpolation
    }
    pub fn set_interpolation(&mut self, interpolation: I) -> &mut Self {
        self.interpolation = interpolation;
        self
    }
    /// The same keyframes, computed with another interpolation.
    pub fn with_interpolation<I2>(self, interpolation: I2) -> AnimationModel<T, I2> {
        AnimationModel { frames: self.frames, ends: self.ends, repeat: self.repeat, ping_pong: self.ping_pong, interpolation }
    }

    pub fn frames(&self) -> &[AnimationFrame<T>] {
        &self.frames
    }
    pub fn into_frames(self) -> Vec<AnimationFrame<T>> {
        self.frames
    }

    pub fn values(&self) -> impl Iterator<Item = &T> {
        self.frames.iter().map(|f| &f.value)
    }
    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.frames.iter_mut().map(|f| &mut f.value)
    }
    pub fn value_mut(&mut self, index: usize) -> Option<&mut T> {
        self.frames.get_mut(index).map(|f| &mut f.value)
    }

    /// When the frame starts, since the start of the animation.
    pub fn start_of(&self, index: usize) -> Option<Duration> {
        match index {
            0 => (!self.frames.is_empty()).then(Duration::default),
            _ => self.ends.get(index - 1).copied(),
        }
    }

    /// A value and its duration, at the end.
    pub fn push_value(&mut self, value: T, duration: Duration) -> &mut Self {
        Push::push(self, AnimationFrame::new(value, duration));
        self
    }

    /// Returns `false` if there is no frame at this index. A negative duration is zero.
    pub fn set_duration(&mut self, index: usize, duration: Duration) -> bool {
        let Some(frame) = self.frames.get_mut(index) else {
            return false;
        };
        frame.duration = valid_duration(duration);
        self.update_ends_from(index);
        true
    }

    /// The index of the frame shown at this time since the start: clamped (before the start it is the first one, after
    /// the end the last one). `None` when it is empty.
    pub fn index_at(&self, time: Duration) -> Option<usize> {
        (!self.frames.is_empty()).then(|| {
            let keyframes = self.keyframes();
            keyframes.frame_index(keyframes.index_at(time))
        })
    }
    /// The frame shown at this time since the start, see [`Self::index_at`].
    pub fn frame_at(&self, time: Duration) -> Option<&AnimationFrame<T>> {
        self.index_at(time).map(|index| &self.frames[index])
    }

    pub fn map<U, F>(self, mut f: F) -> AnimationModel<U, I>
    where
        F: FnMut(T) -> U,
    {
        AnimationModel {
            frames: self.frames.into_iter().map(|frame| frame.map(&mut f)).collect(),
            ends: self.ends,
            repeat: self.repeat,
            ping_pong: self.ping_pong,
            interpolation: self.interpolation,
        }
    }
    /// Ex: `images.map_ref(Texture::from)`.
    pub fn map_ref<U, F>(&self, mut f: F) -> AnimationModel<U, I>
    where
        F: FnMut(&T) -> U,
        I: Clone,
    {
        AnimationModel {
            frames: self.frames.iter().map(|frame| AnimationFrame::new(f(&frame.value), frame.duration)).collect(),
            ends: self.ends.clone(),
            repeat: self.repeat,
            ping_pong: self.ping_pong,
            interpolation: self.interpolation.clone(),
        }
    }

    /// The frames in the order they play (see [`Self::ping_pong`]).
    pub fn keyframes(&self) -> Keyframes<'_, T> {
        Keyframes::new(&self.frames, &self.ends, self.repeat, self.ping_pong)
    }

    fn update_ends_from(&mut self, index: usize) {
        self.ends.truncate(index);
        let mut end = self.ends.last().copied().unwrap_or_default();
        for frame in &self.frames[index..] {
            end += frame.duration;
            self.ends.push(end);
        }
    }
}

/// Also rejects NaN.
fn valid_duration(duration: Duration) -> Duration {
    if duration >= Duration::default() { duration } else { Duration::default() }
}

impl<T, I> IAnimationModel for AnimationModel<T, I>
where
    I: IInterpolation<T>,
{
    type Value = T;

    fn duration(&self) -> Duration {
        self.keyframes().duration()
    }
    fn repeat(&self) -> bool {
        self.repeat
    }
    fn value_at(&self, time: Duration) -> Option<T> {
        if self.frames.is_empty() {
            return None;
        }
        let time = time.clamp_partial(Duration::default(), self.duration());
        Some(self.interpolation.interpolate(self.keyframes(), time))
    }
}

impl<T, I> Length for AnimationModel<T, I> {
    fn len(&self) -> usize {
        self.frames.len()
    }
}
impl<T, I> Clear for AnimationModel<T, I> {
    fn clear(&mut self) {
        self.frames.clear();
        self.ends.clear();
    }
}
/// At the end. A negative duration is zero.
impl<T, I> Push<AnimationFrame<T>> for AnimationModel<T, I> {
    type Output = ();
    fn push(&mut self, mut frame: AnimationFrame<T>) {
        frame.duration = valid_duration(frame.duration);
        self.ends.push(self.ends.last().copied().unwrap_or_default() + frame.duration);
        self.frames.push(frame);
    }
}
impl<T, I> Pop<AnimationFrame<T>> for AnimationModel<T, I> {
    fn pop(&mut self) -> Option<AnimationFrame<T>> {
        self.ends.pop();
        self.frames.pop()
    }
}

impl<T, I> CollectionIndex<usize> for AnimationModel<T, I> {
    type Output = AnimationFrame<T>;
    type Ref<'a>
        = &'a AnimationFrame<T>
    where
        Self: 'a;
}
/// The frame (its value and its duration). Change a value with [`IndexMut`] or [`AnimationModel::value_mut`], and a
/// duration with [`AnimationModel::set_duration`].
impl<T, I> Get<usize> for AnimationModel<T, I> {
    fn get<'a>(&'a self, index: usize) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        self.frames.get(index)
    }
}

/// The value of the frame.
impl<T, I> Index<usize> for AnimationModel<T, I> {
    type Output = T;
    fn index(&self, index: usize) -> &Self::Output {
        &self.frames[index].value
    }
}
/// The value of the frame.
impl<T, I> IndexMut<usize> for AnimationModel<T, I> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.frames[index].value
    }
}

impl<T, I: Default> Default for AnimationModel<T, I> {
    fn default() -> Self {
        Self { frames: Vec::new(), ends: Vec::new(), repeat: true, ping_pong: false, interpolation: I::default() }
    }
}

impl<T: Clone, I: Clone> Clone for AnimationModel<T, I> {
    fn clone(&self) -> Self {
        Self { frames: self.frames.clone(), ends: self.ends.clone(), repeat: self.repeat, ping_pong: self.ping_pong, interpolation: self.interpolation.clone() }
    }
}

impl<T: PartialEq, I: PartialEq> PartialEq for AnimationModel<T, I> {
    fn eq(&self, other: &Self) -> bool {
        self.frames == other.frames && self.repeat == other.repeat && self.ping_pong == other.ping_pong && self.interpolation == other.interpolation
    }
}

impl<T: Debug, I: Debug> Debug for AnimationModel<T, I> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("AnimationModel")
            .field("frames", &self.frames)
            .field("repeat", &self.repeat)
            .field("ping_pong", &self.ping_pong)
            .field("interpolation", &self.interpolation)
            .finish()
    }
}

impl<T, I: Default> FromIterator<AnimationFrame<T>> for AnimationModel<T, I> {
    fn from_iter<V: IntoIterator<Item = AnimationFrame<T>>>(iter: V) -> Self {
        let mut animation = Self::default();
        animation.extend(iter);
        animation
    }
}
impl<T, I: Default> From<Vec<AnimationFrame<T>>> for AnimationModel<T, I> {
    fn from(frames: Vec<AnimationFrame<T>>) -> Self {
        frames.into_iter().collect()
    }
}
impl<T, I> Extend<AnimationFrame<T>> for AnimationModel<T, I> {
    fn extend<V: IntoIterator<Item = AnimationFrame<T>>>(&mut self, iter: V) {
        for frame in iter {
            Push::push(self, frame);
        }
    }
}

impl<T, I> IntoIterator for AnimationModel<T, I> {
    type Item = AnimationFrame<T>;
    type IntoIter = std::vec::IntoIter<AnimationFrame<T>>;
    fn into_iter(self) -> Self::IntoIter {
        self.frames.into_iter()
    }
}
impl<'a, T, I> IntoIterator for &'a AnimationModel<T, I> {
    type Item = &'a AnimationFrame<T>;
    type IntoIter = std::slice::Iter<'a, AnimationFrame<T>>;
    fn into_iter(self) -> Self::IntoIter {
        self.frames.iter()
    }
}

/// How an [`AnimationModel`] is deserialized.
#[cfg(feature = "serde")]
#[derive(Deserialize)]
#[serde(rename = "AnimationModel")]
struct AnimationModelDe<T, I> {
    frames: Vec<AnimationFrame<T>>,
    #[serde(default = "repeat_default")]
    repeat: bool,
    #[serde(default)]
    ping_pong: bool,
    #[serde(default)]
    interpolation: I,
}
#[cfg(feature = "serde")]
fn repeat_default() -> bool {
    true
}
#[cfg(feature = "serde")]
impl<T, I> Serialize for AnimationModel<T, I>
where
    T: Serialize,
    I: Serialize + Default + PartialEq,
{
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let Self { frames, ends: _, repeat, ping_pong, interpolation } = self;
        let all = !serializer.is_human_readable();
        let (has_repeat, has_ping_pong) = (all || !repeat, all || *ping_pong);
        let has_interpolation = all || *interpolation != I::default();
        let len = 1 + usize::from(has_repeat) + usize::from(has_ping_pong) + usize::from(has_interpolation);
        let mut model = serializer.serialize_struct("AnimationModel", len)?;
        model.serialize_field("frames", frames)?;
        serialize_field_if(&mut model, "repeat", repeat, has_repeat)?;
        serialize_field_if(&mut model, "ping_pong", ping_pong, has_ping_pong)?;
        serialize_field_if(&mut model, "interpolation", interpolation, has_interpolation)?;
        model.end()
    }
}
#[cfg(feature = "serde")]
impl<'de, T, I> Deserialize<'de> for AnimationModel<T, I>
where
    T: Deserialize<'de>,
    I: Deserialize<'de> + Default + PartialEq,
{
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let repr = AnimationModelDe::<T, I>::deserialize(deserializer)?;
        Ok(AnimationModel::<T, I>::from(repr.frames).with_repeat(repr.repeat).with_ping_pong(repr.ping_pong).with_interpolation(repr.interpolation))
    }
}

impl<T, I> Load for AnimationModel<T, I> where Self: for<'de> CfgDeserialize<'de> {}
impl<T, I> Save for AnimationModel<T, I> where Self: CfgSerialize {}

use super::*;

/// A frame of an [`AnimationOf`]: a value (an image, a texture...) shown during a duration.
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

/// A sequence of frames, each one shown during its duration: a gif, a sprite animation...
///
/// - `T`: the value of a frame (an [`Image`], a texture...). It doesn't need to implement anything.
/// - `S`: how the animation is serialized, saved and loaded, like the `S` of a grid:
///   [`SerdeAnimation`] (the frames as a sequence) or [`SerdeImageAnimation`] (a gif file).
///
/// The animation only stores the frames: the playback state is in an [`AnimationPlayer`],
/// so the same animation can be played by many players.
pub struct AnimationOf<T, S = SerdeAnimation> {
    frames: Vec<AnimationFrame<T>>,
    /// When each frame ends, since the start of the animation: to find the frame at a time with a binary search.
    ends: Vec<Duration>,
    marker: PhantomData<S>,
}

/// An animation serialized as a sequence of frames.
pub type Animation<T> = AnimationOf<T>;

/// An animation of images, saved and loaded as a gif (see [`SerdeImageAnimation`]).
pub type ImageAnimationOf<C = ColorU8> = AnimationOf<ImageOf<C>, SerdeImageAnimation>;
/// An animation of images, saved and loaded as a gif (see [`SerdeImageAnimation`]).
pub type ImageAnimation = ImageAnimationOf;

impl<T, S> AnimationOf<T, S> {
    pub const fn new() -> Self {
        Self {
            frames: Vec::new(),
            ends: Vec::new(),
            marker: PhantomData,
        }
    }

    /// Every value shown during the same duration, like the frames of a sprite sheet.
    pub fn from_values<I>(values: I, duration: Duration) -> Self
    where
        I: IntoIterator<Item = T>,
    {
        values.into_iter().map(|value| AnimationFrame::new(value, duration)).collect()
    }

    pub fn len(&self) -> usize {
        self.frames.len()
    }
    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    /// The duration of the whole animation.
    pub fn duration(&self) -> Duration {
        self.ends.last().copied().unwrap_or_default()
    }

    pub fn frames(&self) -> &[AnimationFrame<T>] {
        &self.frames
    }
    pub fn frame(&self, index: usize) -> Option<&AnimationFrame<T>> {
        self.frames.get(index)
    }

    pub fn values(&self) -> impl Iterator<Item = &T> {
        self.frames.iter().map(|f| &f.value)
    }
    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.frames.iter_mut().map(|f| &mut f.value)
    }
    pub fn value(&self, index: usize) -> Option<&T> {
        self.frames.get(index).map(|f| &f.value)
    }
    pub fn value_mut(&mut self, index: usize) -> Option<&mut T> {
        self.frames.get_mut(index).map(|f| &mut f.value)
    }

    /// When the frame starts, since the start of the animation.
    pub fn start_of(&self, index: usize) -> Option<Duration> {
        match index {
            0 => (!self.is_empty()).then(Duration::default),
            _ => self.ends.get(index - 1).copied(),
        }
    }

    pub fn push(&mut self, value: T, duration: Duration) -> &mut Self {
        self.push_frame(AnimationFrame::new(value, duration))
    }
    pub fn push_frame(&mut self, mut frame: AnimationFrame<T>) -> &mut Self {
        frame.duration = Self::valid_duration(frame.duration);
        self.ends.push(self.duration() + frame.duration);
        self.frames.push(frame);
        self
    }
    pub fn pop(&mut self) -> Option<AnimationFrame<T>> {
        self.ends.pop();
        self.frames.pop()
    }
    pub fn clear(&mut self) {
        self.frames.clear();
        self.ends.clear();
    }

    /// Returns `false` if there is no frame at this index.
    pub fn set_duration(&mut self, index: usize, duration: Duration) -> bool {
        let Some(frame) = self.frames.get_mut(index) else {
            return false;
        };
        frame.duration = Self::valid_duration(duration);
        self.update_ends_from(index);
        true
    }

    /// The index of the frame shown at this time since the start.
    ///
    /// Clamped: before the start it is the first frame, after the end the last one. `None` when empty.
    pub fn index_at(&self, time: Duration) -> Option<usize> {
        if self.is_empty() {
            return None;
        }
        // The first frame that ends after the time.
        Some(Ord::min(self.ends.partition_point(|end| *end <= time), self.len() - 1))
    }
    pub fn frame_at(&self, time: Duration) -> Option<&AnimationFrame<T>> {
        self.index_at(time).map(|index| &self.frames[index])
    }
    pub fn value_at(&self, time: Duration) -> Option<&T> {
        self.frame_at(time).map(|f| &f.value)
    }

    pub fn map<U, F>(self, mut f: F) -> AnimationOf<U, S>
    where
        F: FnMut(T) -> U,
    {
        AnimationOf {
            frames: self.frames.into_iter().map(|frame| frame.map(&mut f)).collect(),
            ends: self.ends,
            marker: PhantomData,
        }
    }
    /// Ex: `image_animation.map_ref(Texture::from)`.
    pub fn map_ref<U, F>(&self, mut f: F) -> AnimationOf<U, S>
    where
        F: FnMut(&T) -> U,
    {
        AnimationOf {
            frames: self.frames.iter().map(|frame| AnimationFrame::new(f(&frame.value), frame.duration)).collect(),
            ends: self.ends.clone(),
            marker: PhantomData,
        }
    }

    /// Same frames, serialized, saved and loaded with another policy.
    pub fn with_serde<S2>(self) -> AnimationOf<T, S2> {
        AnimationOf {
            frames: self.frames,
            ends: self.ends,
            marker: PhantomData,
        }
    }

    pub fn into_frames(self) -> Vec<AnimationFrame<T>> {
        self.frames
    }

    fn valid_duration(duration: Duration) -> Duration {
        // Also rejects NaN.
        if duration >= Duration::default() { duration } else { Duration::default() }
    }

    fn update_ends_from(&mut self, index: usize) {
        self.ends.truncate(index);
        let mut end = self.duration();
        for frame in &self.frames[index..] {
            end += frame.duration;
            self.ends.push(end);
        }
    }
}

impl<T, S> Default for AnimationOf<T, S> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, S> Clone for AnimationOf<T, S>
where
    T: Clone,
{
    fn clone(&self) -> Self {
        Self {
            frames: self.frames.clone(),
            ends: self.ends.clone(),
            marker: PhantomData,
        }
    }
}

impl<T, S> PartialEq for AnimationOf<T, S>
where
    T: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.frames == other.frames
    }
}

impl<T, S> Debug for AnimationOf<T, S>
where
    T: Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("Animation").field("duration", &self.duration()).field("frames", &self.frames).finish()
    }
}

impl<T, S> FromIterator<AnimationFrame<T>> for AnimationOf<T, S> {
    fn from_iter<I: IntoIterator<Item = AnimationFrame<T>>>(iter: I) -> Self {
        let mut animation = Self::new();
        for frame in iter {
            animation.push_frame(frame);
        }
        animation
    }
}
impl<T, S> From<Vec<AnimationFrame<T>>> for AnimationOf<T, S> {
    fn from(frames: Vec<AnimationFrame<T>>) -> Self {
        frames.into_iter().collect()
    }
}
impl<T, S> Extend<AnimationFrame<T>> for AnimationOf<T, S> {
    fn extend<I: IntoIterator<Item = AnimationFrame<T>>>(&mut self, iter: I) {
        for frame in iter {
            self.push_frame(frame);
        }
    }
}

impl<T, S> IntoIterator for AnimationOf<T, S> {
    type Item = AnimationFrame<T>;
    type IntoIter = std::vec::IntoIter<AnimationFrame<T>>;
    fn into_iter(self) -> Self::IntoIter {
        self.frames.into_iter()
    }
}
impl<'a, T, S> IntoIterator for &'a AnimationOf<T, S> {
    type Item = &'a AnimationFrame<T>;
    type IntoIter = std::slice::Iter<'a, AnimationFrame<T>>;
    fn into_iter(self) -> Self::IntoIter {
        self.frames.iter()
    }
}

/// The value of the frame.
impl<T, S> Index<usize> for AnimationOf<T, S> {
    type Output = T;
    fn index(&self, index: usize) -> &Self::Output {
        &self.frames[index].value
    }
}
/// The value of the frame.
impl<T, S> IndexMut<usize> for AnimationOf<T, S> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.frames[index].value
    }
}

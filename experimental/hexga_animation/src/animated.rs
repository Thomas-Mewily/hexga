use super::*;

/// An animation being played: its frames and its [`AnimationPlayer`] together.
///
/// Updated with [`Updatable`]. In the engine, it is also drawable when its frames are:
///
/// ```ignore
/// let mut walk = Animated::new(walk_frames);
/// walk.update(dt);
/// walk.draw(); // draws the current frame
/// ```
///
/// To play the same frames with many players, keep one [`AnimationOf`] and an [`AnimationPlayer`] per entity instead.
pub struct AnimatedOf<T, S = SerdeAnimation> {
    pub animation: AnimationOf<T, S>,
    pub player: AnimationPlayer,
}

/// An animation being played, see [`AnimatedOf`].
pub type Animated<T> = AnimatedOf<T>;

impl<T, S> AnimatedOf<T, S> {
    /// Played from the start, at the normal speed, in loop.
    pub fn new(animation: AnimationOf<T, S>) -> Self {
        Self::with_player(animation, AnimationPlayer::new())
    }
    pub fn with_player(animation: AnimationOf<T, S>, player: AnimationPlayer) -> Self {
        Self { animation, player }
    }

    /// The index of the current frame. `None` when the animation is empty.
    pub fn index(&self) -> Option<usize> {
        self.player.index(&self.animation)
    }
    pub fn frame(&self) -> Option<&AnimationFrame<T>> {
        self.player.frame(&self.animation)
    }
    /// The value of the current frame. `None` when the animation is empty.
    pub fn value(&self) -> Option<&T> {
        self.player.value(&self.animation)
    }
    pub fn value_mut(&mut self) -> Option<&mut T> {
        let index = self.index()?;
        self.animation.value_mut(index)
    }

    /// Played until the end, and doesn't repeat.
    pub fn is_finished(&self) -> bool {
        self.player.is_finished(&self.animation)
    }
    pub fn restart(&mut self) -> &mut Self {
        self.player.restart();
        self
    }
}

impl<T, S> Updatable for AnimatedOf<T, S> {
    fn update(&mut self, dt: Duration) {
        self.player.update(dt);
    }
}

impl<T, S> From<AnimationOf<T, S>> for AnimatedOf<T, S> {
    fn from(animation: AnimationOf<T, S>) -> Self {
        Self::new(animation)
    }
}

impl<T, S> Default for AnimatedOf<T, S> {
    fn default() -> Self {
        Self::new(AnimationOf::new())
    }
}

impl<T, S> Clone for AnimatedOf<T, S>
where
    T: Clone,
{
    fn clone(&self) -> Self {
        Self::with_player(self.animation.clone(), self.player)
    }
}

impl<T, S> PartialEq for AnimatedOf<T, S>
where
    T: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.animation == other.animation && self.player == other.player
    }
}

impl<T, S> Debug for AnimatedOf<T, S>
where
    T: Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("Animated").field("player", &self.player).field("animation", &self.animation).finish()
    }
}

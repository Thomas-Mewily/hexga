//! [`IAnimation`]: what is updated and displayed. [`Animation`] is a model and its player, [`Crossfade`] blends two of them.
use super::*;

pub use hexga_easing::IAnimation;

/// An animation being played: a model (the data, see [`IAnimationModel`]) and its player (the time, see
/// [`IAnimationPlayer`]).
///
/// ```
/// use hexga_animation_core::prelude::*;
/// use hexga_math::prelude::*;
///
/// let blink = AnimationModel::from_values(['a', 'b'], Duration::from_millis(100.));
/// let mut animation = Animation::new(blink);
/// animation.update(Duration::from_millis(150.));
/// assert_eq!(animation.value(), Some('b'));
/// ```
///
/// - To play the same model with many players, share the model: an `Rc`, an `Arc` or an [`Asset`] of it is a model.
/// - With a [`NonEmptyStack`](hexga_utils::non_empty_stack::NonEmptyStack) of players, an animation can be interrupted by another one, then continues.
///   With a [`NonEmptyVecDeque`](hexga_utils::non_empty_vec_deque::NonEmptyVecDeque) of players, the animations are queued.
/// - `hexga_animation` adds the packs of named animations, played by name.
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash, Debug)]
pub struct Animation<M, P = AnimationPlayer> {
    pub model: M,
    pub player: P,
}


impl<M> Animation<M>
where
    AnimationPlayer: IAnimationPlayer<M>,
{
    /// Played from the start, with an [`AnimationPlayer`] (see [`Self::with_player`] for the other players).
    pub fn new(model: M) -> Self {
        Self::with_player(model, AnimationPlayer::new())
    }
}

impl<M, P> Animation<M, P>
where
    P: IAnimationPlayer<M>,
{
    /// Played from the start, with this player.
    pub fn with_player(model: M, mut player: P) -> Self {
        player.restart(&model);
        Self { model, player }
    }
}

impl<M, P> Animation<Asset<M>, P>
where
    M: Load + Save + Async,
    P: IAnimationPlayer<Asset<M>> + Default,
{
    /// Loads the model as an [`Asset`] (shared with the other animations loading the same file), and plays it.
    pub fn load(path: impl AsRef<Path>) -> FileResult<Self> {
        Ok(Self::with_player(Asset::load(path)?, P::default()))
    }
}

impl<M, P> Update for Animation<M, P>
where
    P: IAnimationPlayer<M>,
{
    type Output = Duration;
    fn update(&mut self, dt: Duration) -> Duration {
        self.player.update(&self.model, dt)
    }
}
impl<M, P> Finishable for Animation<M, P>
where
    P: IAnimationPlayer<M>,
{
    fn is_finished(&self) -> bool {
        self.player.is_finished(&self.model)
    }
}

impl<M, P> Restart for Animation<M, P>
where
    P: IAnimationPlayer<M>,
{
    fn restart(&mut self) {
        self.player.restart(&self.model);
    }
}
impl<M, P> IAnimation for Animation<M, P>
where
    P: IAnimationPlayer<M>,
{
    type Value = P::Value;

    fn value(&self) -> Option<Self::Value> {
        self.player.value(&self.model)
    }
}

impl<M, P> From<M> for Animation<M, P>
where
    P: IAnimationPlayer<M> + Default,
{
    fn from(model: M) -> Self {
        Self::with_player(model, P::default())
    }
}

/// Deserialized from its model: played from the start, with the default player.
#[cfg(feature = "serde")]
impl<'de, M, P> Deserialize<'de> for Animation<M, P>
where
    M: Deserialize<'de>,
    P: IAnimationPlayer<M> + Default,
{
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        M::deserialize(deserializer).map(|model| Self::with_player(model, P::default()))
    }
}

/// Loaded like its model, and played from the start: `Animation::<AnimationModel<Color, Interpolation>>::load("fade.ron")`.
impl<M, P> LoadFrom for Animation<M, P>
where
    M: Load,
    P: IAnimationPlayer<M> + Default,
{
    type Source = M;
}

/// Changes of animation with a transition: the value blends from the previous animation to the new one, for the values
/// that can be interpolated ([`Lerp`]): a color, a position...
///
/// ```
/// use hexga_animation_core::prelude::*;
/// use hexga_math::prelude::*;
///
/// let still = |value: float| Animation::new(AnimationModel::from_values([value], Duration::from_secs(1.)));
/// let mut animation = Crossfade::new(still(0.));
/// animation.transition_to(still(10.), Duration::from_secs(2.));
/// animation.update(Duration::from_secs(1.));
/// assert_eq!(animation.value(), Some(5.));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Crossfade<A, E = Easing> {
    pub current: A,
    /// The animation it comes from, still playing.
    previous: Option<A>,
    elapsed: Duration,
    duration: Duration,
    /// Of the blend, from the previous animation to the current one.
    pub easing: E,
}

impl<A> Crossfade<A> {
    /// With the default [`Easing`] (see [`Self::with_easing`]).
    pub fn new(current: A) -> Self {
        Self { current, previous: None, elapsed: Duration::default(), duration: Duration::default(), easing: Easing::default() }
    }
}

impl<A, E> Crossfade<A, E> {
    pub fn with_easing<E2>(self, easing: E2) -> Crossfade<A, E2> {
        Crossfade { current: self.current, previous: self.previous, elapsed: self.elapsed, duration: self.duration, easing }
    }

    /// Changes of animation right away. Returns the previous one.
    pub fn set(&mut self, current: A) -> A {
        self.previous = None;
        std::mem::replace(&mut self.current, current)
    }

    /// Changes of animation: the value blends from the current one to this one during `duration`.
    pub fn transition_to(&mut self, current: A, duration: Duration) {
        let previous = std::mem::replace(&mut self.current, current);
        self.previous = Some(previous);
        self.elapsed = Duration::default();
        self.duration = duration;
    }

    /// Blending from a previous animation.
    pub fn is_transitioning(&self) -> bool {
        self.previous.is_some()
    }
}

impl<A, E> Update for Crossfade<A, E>
where
    A: IAnimation,
    A::Value: Lerp<float, Output = A::Value>,
    E: EvalWithCoef<float, Output = float> + Copy,
{
    type Output = Duration;

    fn update(&mut self, dt: Duration) -> Duration {
        if let Some(previous) = &mut self.previous {
            previous.update(dt);
            self.elapsed += dt;
            if self.elapsed >= self.duration {
                self.previous = None;
            }
        }
        self.current.update(dt)
    }
}
impl<A, E> Finishable for Crossfade<A, E>
where
    A: IAnimation,
    A::Value: Lerp<float, Output = A::Value>,
    E: EvalWithCoef<float, Output = float> + Copy,
{
    fn is_finished(&self) -> bool {
        self.previous.is_none() && self.current.is_finished()
    }
}

impl<A, E> Restart for Crossfade<A, E>
where
    A: IAnimation,
    A::Value: Lerp<float, Output = A::Value>,
    E: EvalWithCoef<float, Output = float> + Copy,
{
    fn restart(&mut self) {
        self.previous = None;
        self.current.restart();
    }
}
impl<A, E> IAnimation for Crossfade<A, E>
where
    A: IAnimation,
    A::Value: Lerp<float, Output = A::Value>,
    E: EvalWithCoef<float, Output = float> + Copy,
{
    type Value = A::Value;

    fn value(&self) -> Option<Self::Value> {
        let current = self.current.value();
        let Some(previous) = self.previous.as_ref().and_then(|previous| previous.value()) else {
            return current;
        };
        let Some(current) = current else {
            return Some(previous);
        };
        let duration = self.duration.secs();
        let coef = if duration > 0. { self.elapsed.secs() / duration } else { 1. };
        Some(previous.ease(current, coef, self.easing))
    }
}

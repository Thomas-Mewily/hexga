//! [`AnimationsPlayer`]: plays the named animations of a pack. [`PlayAnimation`]: changes the animation played, by name.
use super::*;
use hexga_core::random::{Random, RandomSeed};
use std::sync::atomic::{AtomicU64, Ordering};

/// The named animations of a pack being played ([`Animations`] played by an [`AnimationsPlayer`]): changed by name with
/// [`PlayAnimation`]. Made with [`From`], or loaded ([`Animation::load`], the path can be a folder).
pub type AnimationPack<M> = Animation<M, AnimationsPlayer>;

/// Changes the animation played, by its name in the pack (see [`Animations`]).
pub trait PlayAnimation {
    /// Plays this animation from its start, right away.
    fn play(&mut self, name: &str);

    /// Plays this animation, after the transition to it if the pack has one. Does nothing if it is the one played (or
    /// the one it goes to), so it can be called every frame with the state of the game.
    fn transition_to(&mut self, name: &str);

    /// The animation played, or the one it goes to during a transition.
    fn current_animation(&self) -> Option<&str>;
}

impl<A> PlayAnimation for Animation<A, AnimationsPlayer>
where
    A: IAnimationModels,
{
    fn play(&mut self, name: &str) {
        self.player.play(&self.model, name);
    }
    fn transition_to(&mut self, name: &str) {
        self.player.transition_to(&self.model, name);
    }
    fn current_animation(&self) -> Option<&str> {
        self.player.current()
    }
}

/// What is played: an animation of the pack, or a transition to one.
#[derive(Clone, PartialEq, Eq, Debug)]
enum Root {
    Name(String),
    /// The transition `index` of the pack, then the animation `to`.
    Transition { index: usize, to: String },
}

/// The deepest node played: a guard against the animations made of themselves.
const MAX_DEPTH: usize = 64;
/// The most models ending during one update: a guard against the models without duration.
const MAX_STEPS: usize = 256;

/// What follows the end of a model.
enum Next {
    /// The node at the cursor plays.
    Node,
    /// The model starts again.
    Again,
    /// The whole animation finished.
    Finished,
}

/// Plays the named animations of a pack ([`IAnimationModels`]): the one played is changed by name ([`PlayAnimation`]),
/// with a transition or not. It starts with the default animation of the pack.
///
/// Every model plays one cycle, then the next one: see [`AnimationNode`].
#[derive(Clone, PartialEq, Debug)]
pub struct AnimationsPlayer {
    root: Option<Root>,
    /// The node played, from the root: the index of the node chosen inside each node.
    cursor: Vec<usize>,
    /// Time played in the model, already scaled by the speed.
    time: Duration,
    /// `1.0` is the normal speed, `2.0` twice as fast. Can't play backward: a negative speed pauses.
    pub speed: float,
    pub paused: bool,
    finished: bool,
    /// For [`AnimationNode::Random`].
    rng: RngDummy64,
}

impl Default for AnimationsPlayer {
    fn default() -> Self {
        Self::new()
    }
}

impl AnimationsPlayer {
    /// Every player picks other random animations: they are seeded one after the other (see [`Self::with_seed`]).
    pub fn new() -> Self {
        static SEED: AtomicU64 = AtomicU64::new(0);
        Self::with_seed(SEED.fetch_add(1, Ordering::Relaxed))
    }
    /// With the same seed, the same random animations are picked.
    pub fn with_seed(seed: u64) -> Self {
        Self {
            root: None,
            cursor: Vec::new(),
            time: Duration::default(),
            speed: 1.,
            paused: false,
            finished: false,
            rng: RngDummy64::from_seed(seed),
        }
    }

    pub fn with_speed(self, speed: float) -> Self {
        Self { speed, ..self }
    }
    pub fn with_paused(self, paused: bool) -> Self {
        Self { paused, ..self }
    }

    /// The animation played, or the one it goes to during a transition.
    pub fn current(&self) -> Option<&str> {
        match self.root.as_ref()? {
            Root::Name(name) => Some(name),
            Root::Transition { to, .. } => Some(to),
        }
    }
    pub fn is_transitioning(&self) -> bool {
        matches!(self.root, Some(Root::Transition { .. }))
    }
    /// Time played in the current model.
    pub fn time(&self) -> Duration {
        self.time
    }

    /// Plays this animation from its start, right away (see [`PlayAnimation::play`]).
    pub fn play<A: IAnimationModels + ?Sized>(&mut self, models: &A, name: &str) {
        self.root = Some(Root::Name(name.to_owned()));
        models.with_animations(|pack| self.reset(pack));
    }

    /// Plays this animation after the transition to it (see [`PlayAnimation::transition_to`]).
    pub fn transition_to<A: IAnimationModels + ?Sized>(&mut self, models: &A, name: &str) {
        if self.current() == Some(name) {
            return;
        }
        models.with_animations(|pack| {
            self.root = Some(match pack.transition(self.current(), name) {
                Some(index) => Root::Transition { index, to: name.to_owned() },
                None => Root::Name(name.to_owned()),
            });
            self.reset(pack);
        });
    }

    /// From the start of the root (the default animation if there is none).
    fn reset<M: IAnimationModel>(&mut self, pack: &Animations<M>) {
        if self.root.is_none() {
            self.root = pack.default_name().map(|name| Root::Name(name.to_owned()));
        }
        self.cursor.clear();
        self.time = Duration::default();
        self.finished = false;
        self.settle(pack);
    }

    fn root_node<'a, M>(&self, pack: &'a Animations<M>) -> Option<&'a AnimationNode<M>> {
        match self.root.as_ref()? {
            Root::Name(name) => pack.animations.get(name.as_str()),
            Root::Transition { index, .. } => pack.transitions.get(*index).map(|t| &t.play),
        }
    }

    /// The nodes from the root to the cursor. `None` when the cursor is not valid anymore (the pack changed).
    fn path<'a, M>(&self, pack: &'a Animations<M>) -> Option<Vec<&'a AnimationNode<M>>> {
        let mut node = self.root_node(pack)?;
        let mut path = Vec::with_capacity(self.cursor.len() + 1);
        path.push(node);
        for &index in &self.cursor {
            node = node.child(pack, index)?;
            path.push(node);
        }
        Some(path)
    }

    fn node<'a, M>(&self, pack: &'a Animations<M>) -> Option<&'a AnimationNode<M>> {
        let mut node = self.root_node(pack)?;
        for &index in &self.cursor {
            node = node.child(pack, index)?;
        }
        Some(node)
    }

    /// The model played.
    fn model<'a, M>(&self, pack: &'a Animations<M>) -> Option<&'a M> {
        match self.node(pack)? {
            AnimationNode::Model(model) => Some(model),
            _ => None,
        }
    }

    /// Goes down from the node at the cursor to a model, making the choices. `false` when there is no model in it.
    fn descend<M>(&mut self, pack: &Animations<M>) -> bool {
        let Some(mut node) = self.node(pack) else {
            return false;
        };
        let mut now = None;
        loop {
            if self.cursor.len() > MAX_DEPTH {
                return false;
            }
            let index = match node {
                AnimationNode::Model(_) => return true,
                AnimationNode::Name(name) if pack.animations.contains_key(name) => Some(0),
                AnimationNode::Name(_) => None,
                AnimationNode::Sequence(nodes) => (!nodes.is_empty()).then_some(0),
                AnimationNode::Random(nodes) => pick(&mut self.rng, nodes),
                AnimationNode::Calendar(nodes) => {
                    let now = *now.get_or_insert_with(|| Calendar.now());
                    nodes.iter().position(|dated| Calendar.contains(&dated.period, now))
                }
            };
            let Some(index) = index else {
                return false;
            };
            self.cursor.push(index);
            node = node.child(pack, index).expect("the node was checked");
        }
    }

    /// Makes the cursor point to a model, skipping the nodes without one. `false` when it finished.
    fn settle<M>(&mut self, pack: &Animations<M>) -> bool {
        if self.finished {
            return false;
        }
        if self.node(pack).is_none() {
            // The pack changed (hot reload): from the start
            self.cursor.clear();
        }
        for _ in 0..MAX_STEPS {
            if self.descend(pack) {
                return true;
            }
            match self.next(pack, false) {
                Next::Node => continue,
                Next::Again | Next::Finished => break,
            }
        }
        self.finished = true;
        false
    }

    /// The node at the cursor ended: what follows. `repeat`: the node is a model that repeats.
    fn next<M>(&mut self, pack: &Animations<M>, repeat: bool) -> Next {
        let Some(path) = self.path(pack) else {
            return Next::Finished;
        };
        // The next one of a sequence
        for depth in (0..self.cursor.len()).rev() {
            if let AnimationNode::Sequence(nodes) = path[depth]
                && self.cursor[depth] + 1 < nodes.len()
            {
                self.cursor.truncate(depth + 1);
                self.cursor[depth] += 1;
                return Next::Node;
            }
        }
        // The end of the whole animation
        if let Some(Root::Transition { to, .. }) = &self.root {
            self.root = Some(Root::Name(to.clone()));
            self.cursor.clear();
            return Next::Node;
        }
        if !repeat {
            return Next::Finished;
        }
        // Again, with the choices made again
        for depth in (0..self.cursor.len()).rev() {
            if matches!(path[depth], AnimationNode::Random(_) | AnimationNode::Calendar(_)) {
                self.cursor.truncate(depth);
                return Next::Node;
            }
        }
        Next::Again
    }

    fn update_in<M: IAnimationModel>(&mut self, pack: &Animations<M>, dt: Duration) -> Duration {
        let zero = Duration::default();
        if self.paused || !(self.speed > 0.) {
            return zero;
        }
        if self.finished {
            return dt;
        }
        let mut time = self.time + dt * self.speed;
        for _ in 0..MAX_STEPS {
            if !self.settle(pack) {
                return time / self.speed;
            }
            let model = self.model(pack).expect("settled on a model");
            let duration = model.duration();
            if time < duration {
                self.time = time;
                return zero;
            }
            let rest = time - duration;
            match self.next(pack, model.repeat()) {
                Next::Node => {
                    time = rest;
                    self.time = zero;
                }
                Next::Again => {
                    self.time = if duration > zero { rest % duration } else { zero };
                    return zero;
                }
                Next::Finished => {
                    self.time = duration;
                    self.finished = true;
                    return rest / self.speed;
                }
            }
        }
        // Only models without duration: what is left is lost.
        zero
    }
}

/// Picks a node depending on its weight. `None` when no weight is positive.
fn pick<T>(rng: &mut RngDummy64, nodes: &[Weighted<T>]) -> Option<usize> {
    let weight = |node: &Weighted<T>| if node.weight > 0. { node.weight } else { 0. };
    let total: float = nodes.iter().map(weight).sum();
    if !(total > 0.) {
        return None;
    }
    let mut left = float::random(rng) * total;
    for (index, node) in nodes.iter().enumerate() {
        let weight = weight(node);
        if weight > 0. && left < weight {
            return Some(index);
        }
        left -= weight;
    }
    // Rounding errors: the last possible one
    nodes.iter().rposition(|node| weight(node) > 0.)
}

impl<A> IAnimationPlayer<A> for AnimationsPlayer
where
    A: IAnimationModels + ?Sized,
{
    type Value = <A::Model as IAnimationModel>::Value;

    fn update(&mut self, models: &A, dt: Duration) -> Duration {
        models.with_animations(|pack| self.update_in(pack, dt))
    }

    fn value(&self, models: &A) -> Option<Self::Value> {
        models.with_animations(|pack| {
            let model = self.model(pack)?;
            model.value_at(self.time.min_partial(model.duration()))
        })
    }

    fn is_finished(&self, _models: &A) -> bool {
        self.finished
    }

    /// Restarts the animation played (the default one if there is none), with the choices made again.
    fn restart(&mut self, models: &A) {
        models.with_animations(|pack| self.reset(pack));
    }
}

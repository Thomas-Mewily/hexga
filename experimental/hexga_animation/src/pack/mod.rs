//! [`Animations`]: a pack of named animations, made of models or of the other animations, with the transitions between
//! them. Played by an [`AnimationsPlayer`], loaded from a folder.
use super::*;
#[cfg(feature = "serde")]
use serde::ser::SerializeStruct;

mod node;
pub use node::*;

mod player;
pub use player::*;

mod folder;
pub use folder::*;

/// A pack of named animations (the animations of a character, of a button...): each one is a model, or made of the
/// other ones (see [`AnimationNode`]), with the transitions to play between them.
///
/// Usually loaded from a folder: see the crate documentation for its layout, and [`Self::load_folder`].
///
/// ```
/// use hexga_animation::prelude::*;
/// use hexga_math::prelude::*;
///
/// let still = |value: char| AnimationModel::from_values([value], Duration::from_secs(1.));
/// let pack = Animations::new()
///     .with("idle", still('i'))
///     .with("walk", still('w'))
///     .with("jump", AnimationNode::sequence(["idle", "walk"]));
///
/// let mut animation = AnimationPack::from(pack);
/// animation.play("jump");
/// assert_eq!(animation.value(), Some('i'));
/// animation.update(Duration::from_secs(1.5));
/// assert_eq!(animation.value(), Some('w'));
/// ```
// The defaults are given as functions: with a plain `serde(default)`, the derive would ask for `M: Default`.
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Debug)]
pub struct Animations<M> {
    /// Played first. `None`: the first one, by name.
    #[cfg_attr(feature = "serde", serde(default, deserialize_with = "optional_name"))]
    default: Option<String>,
    #[cfg_attr(feature = "serde", serde(default = "BTreeMap::new"))]
    animations: BTreeMap<String, AnimationNode<M>>,
    #[cfg_attr(feature = "serde", serde(default = "Vec::new"))]
    transitions: Vec<AnimationTransition<M>>,
    /// The file of the animations loaded from a folder, relative to it: they are saved back in the same file, so in the
    /// same format.
    #[cfg_attr(feature = "serde", serde(skip))]
    files: BTreeMap<String, PathBuf>,
}

#[cfg(feature = "serde")]
impl<M: Serialize> Serialize for Animations<M> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let Self { default, animations, transitions, files: _ } = self;
        let all = !serializer.is_human_readable();
        let has_transitions = all || !transitions.is_empty();
        let len = 1 + usize::from(all || default.is_some()) + usize::from(has_transitions);
        let mut pack = serializer.serialize_struct("Animations", len)?;
        serialize_name(&mut pack, "default", default, all)?;
        pack.serialize_field("animations", animations)?;
        serialize_field_if(&mut pack, "transitions", transitions, has_transitions)?;
        pack.end()
    }
}

impl<M> Default for Animations<M> {
    fn default() -> Self {
        Self::new()
    }
}

/// The files the animations were loaded from are not compared.
impl<M: PartialEq> PartialEq for Animations<M> {
    fn eq(&self, other: &Self) -> bool {
        self.default == other.default && self.animations == other.animations && self.transitions == other.transitions
    }
}

impl<M> Animations<M> {
    pub const fn new() -> Self {
        Self { default: None, animations: BTreeMap::new(), transitions: Vec::new(), files: BTreeMap::new() }
    }

    /// With this animation (replaced if there was one with this name).
    pub fn with(mut self, name: impl Into<String>, animation: impl IntoAnimationNode<M>) -> Self {
        self.insert(name, animation.into_animation_node());
        self
    }

    /// The name of the animation played first: the default one, else the first one by name.
    pub fn default_name(&self) -> Option<&str> {
        self.default.as_deref().or_else(|| self.animations.keys().next().map(String::as_str))
    }
    pub fn set_default(&mut self, name: Option<String>) -> &mut Self {
        self.default = name;
        self
    }
    pub fn with_default(mut self, name: impl Into<String>) -> Self {
        self.default = Some(name.into());
        self
    }

    pub fn transitions(&self) -> &[AnimationTransition<M>] {
        &self.transitions
    }
    pub fn transitions_mut(&mut self) -> &mut Vec<AnimationTransition<M>> {
        &mut self.transitions
    }
    /// With a transition played between two animations (`None`: any).
    pub fn with_transition(mut self, from: Option<&str>, to: Option<&str>, play: impl IntoAnimationNode<M>) -> Self {
        self.transitions.push(AnimationTransition { from: from.map(Into::into), to: to.map(Into::into), play: play.into_animation_node() });
        self
    }

    /// The transition to play from an animation to another one: the most specific one (a named `from` and `to` first),
    /// the first one if many are as specific.
    pub fn transition(&self, from: Option<&str>, to: &str) -> Option<usize> {
        let matches = |name: &Option<String>, value: Option<&str>| name.is_none() || name.as_deref() == value;
        self.transitions
            .iter()
            .enumerate()
            .filter(|(_, t)| matches(&t.from, from) && matches(&t.to, Some(to)))
            // `max_by_key` keeps the last of the maximums: reversed to keep the first one.
            .rev()
            .max_by_key(|(_, t)| t.from.is_some() as u8 + t.to.is_some() as u8)
            .map(|(index, _)| index)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &AnimationNode<M>)> {
        self.animations.iter().map(|(name, node)| (name.as_str(), node))
    }
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&str, &mut AnimationNode<M>)> {
        self.animations.iter_mut().map(|(name, node)| (name.as_str(), node))
    }
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.animations.keys().map(String::as_str)
    }

    /// The file the animation was loaded from, relative to the folder of the pack (see [`Self::load_folder`]).
    pub fn file_of(&self, name: &str) -> Option<&Path> {
        self.files.get(name).map(PathBuf::as_path)
    }

    /// The same pack, with other models (ex: the images of the frames turned into textures).
    pub fn map<M2>(self, mut f: impl FnMut(M) -> M2) -> Animations<M2> {
        Animations {
            default: self.default,
            animations: self.animations.into_iter().map(|(name, node)| (name, node.map(&mut f))).collect(),
            transitions: self
                .transitions
                .into_iter()
                .map(|t| AnimationTransition { from: t.from, to: t.to, play: t.play.map(&mut f) })
                .collect(),
            files: self.files,
        }
    }
}

/// Played between two animations, when it changes with a transition (see [`PlayAnimation::transition_to`]).
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, PartialEq, Debug)]
pub struct AnimationTransition<M> {
    /// From this animation. `None`: from any.
    #[cfg_attr(feature = "serde", serde(default, deserialize_with = "optional_name"))]
    pub from: Option<String>,
    /// To this animation. `None`: to any.
    #[cfg_attr(feature = "serde", serde(default, deserialize_with = "optional_name"))]
    pub to: Option<String>,
    /// Played once (it doesn't repeat), then the animation it goes to.
    pub play: AnimationNode<M>,
}

#[cfg(feature = "serde")]
impl<M: Serialize> Serialize for AnimationTransition<M> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let Self { from, to, play } = self;
        let all = !serializer.is_human_readable();
        let len = 1 + usize::from(all || from.is_some()) + usize::from(all || to.is_some());
        let mut transition = serializer.serialize_struct("AnimationTransition", len)?;
        serialize_name(&mut transition, "from", from, all)?;
        serialize_name(&mut transition, "to", to, all)?;
        transition.serialize_field("play", play)?;
        transition.end()
    }
}

impl<M> FromIterator<(String, AnimationNode<M>)> for Animations<M> {
    fn from_iter<I: IntoIterator<Item = (String, AnimationNode<M>)>>(iter: I) -> Self {
        Self { animations: iter.into_iter().collect(), ..Self::new() }
    }
}
impl<M> Extend<(String, AnimationNode<M>)> for Animations<M> {
    fn extend<I: IntoIterator<Item = (String, AnimationNode<M>)>>(&mut self, iter: I) {
        self.animations.extend(iter);
    }
}
impl<M> IntoIterator for Animations<M> {
    type Item = (String, AnimationNode<M>);
    type IntoIter = std::collections::btree_map::IntoIter<String, AnimationNode<M>>;
    fn into_iter(self) -> Self::IntoIter {
        self.animations.into_iter()
    }
}

impl<M> Length for Animations<M> {
    fn len(&self) -> usize {
        self.animations.len()
    }
}
/// Removes the animations and the transitions.
impl<M> Clear for Animations<M> {
    fn clear(&mut self) {
        self.animations.clear();
        self.transitions.clear();
        self.files.clear();
    }
}
impl<'k, M> CollectionIndex<&'k str> for Animations<M> {
    type Output = AnimationNode<M>;
    type Ref<'a>
        = &'a AnimationNode<M>
    where
        Self: 'a;
}
impl<'k, M> CollectionIndexMut<&'k str> for Animations<M> {
    type OutputMut = AnimationNode<M>;
    type RefMut<'a>
        = &'a mut AnimationNode<M>
    where
        Self: 'a;
}
impl<'k, M> Get<&'k str> for Animations<M> {
    fn get<'a>(&'a self, name: &'k str) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        self.animations.get(name)
    }
}
impl<'k, M> GetMut<&'k str> for Animations<M> {
    fn get_mut<'a>(&'a mut self, name: &'k str) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        self.animations.get_mut(name)
    }
}
impl<K: Into<String>, M> Insert<K, AnimationNode<M>> for Animations<M> {
    fn insert(&mut self, name: K, animation: AnimationNode<M>) -> Option<AnimationNode<M>> {
        self.animations.insert(name.into(), animation)
    }
}
impl<'k, M> Remove<&'k str> for Animations<M> {
    type Output = AnimationNode<M>;
    fn remove(&mut self, name: &'k str) -> Option<AnimationNode<M>> {
        self.files.remove(name);
        self.animations.remove(name)
    }
}

/// A pack of named animations ([`Animations`]), or what gives access to one: a reference, an `Rc`, an `Arc`, an
/// [`Asset`]... Played by an [`AnimationsPlayer`].
pub trait IAnimationModels {
    type Model: IAnimationModel;

    /// Calls `f` with the pack (an asset is read-locked during the call).
    fn with_animations<R>(&self, f: impl FnOnce(&Animations<Self::Model>) -> R) -> R;
}

impl<M> IAnimationModels for Animations<M>
where
    M: IAnimationModel,
{
    type Model = M;
    fn with_animations<R>(&self, f: impl FnOnce(&Animations<M>) -> R) -> R {
        f(self)
    }
}

macro_rules! impl_models_for_pointer {
    ($($pointer:ty),*) => {
        $(
            impl<A> IAnimationModels for $pointer
            where
                A: IAnimationModels + ?Sized,
            {
                type Model = A::Model;
                fn with_animations<R>(&self, f: impl FnOnce(&Animations<Self::Model>) -> R) -> R {
                    (**self).with_animations(f)
                }
            }
        )*
    };
}
impl_models_for_pointer!(&A, &mut A, Box<A>, Rc<A>, Arc<A>);

impl<A> IAnimationModels for Asset<A>
where
    A: IAnimationModels + Load + Save + Async,
{
    type Model = A::Model;
    fn with_animations<R>(&self, f: impl FnOnce(&Animations<Self::Model>) -> R) -> R {
        self.value().with_animations(f)
    }
}

impl<A> IAnimationModels for File<A>
where
    A: IAnimationModels + Load + Save,
{
    type Model = A::Model;
    fn with_animations<R>(&self, f: impl FnOnce(&Animations<Self::Model>) -> R) -> R {
        self.value().with_animations(f)
    }
}

//! [`AnimationNode`]: an animation of a pack, a model or made of the other ones.
use super::*;

/// An animation of a pack ([`Animations`]): a model, or made of the other animations.
///
/// Serialized (in `animations.ron`) as:
///
/// - `"idle"`: the animation of this name ([`Self::Name`]).
/// - `sequence(["jump_start", "jump_loop"])`: one after the other ([`Self::Sequence`]).
/// - `random([("blink_a", 3.0), "blink_b"])`: one of them, with a weight (`1` when omitted) ([`Self::Random`]).
/// - `calendar([("xmas", "xmas/idle"), "idle"])`: the first one whose period is now (always when omitted)
///   ([`Self::Calendar`]).
/// - `model(...)`: the model itself ([`Self::Model`]). Read without `model(...)` too, unless the model is serialized as
///   a text (like an [`Asset`], serialized as its path): a text is a name.
///
/// How it plays (see [`AnimationsPlayer`]): every model plays one cycle, then the next one plays. When the last one
/// (the one that ends the whole animation) repeats, it starts again: the choices are made again (the [`Self::Random`]
/// one is picked again, the [`Self::Calendar`] is checked again). When it doesn't repeat, the whole animation finishes.
#[derive(Clone, PartialEq, Debug)]
pub enum AnimationNode<M> {
    Model(M),
    /// The animation of this name, in the pack.
    Name(String),
    /// One after the other.
    Sequence(Vec<AnimationNode<M>>),
    /// One of them, picked at random depending on its weight.
    Random(Vec<Weighted<AnimationNode<M>>>),
    /// The first one whose period is now (see [`Calendar`]).
    Calendar(Vec<Dated<AnimationNode<M>>>),
}

impl<M> AnimationNode<M> {
    /// The animation of this name, in the pack.
    pub fn name(name: impl Into<String>) -> Self {
        Self::Name(name.into())
    }
    /// One after the other.
    pub fn sequence<N: IntoAnimationNode<M>>(nodes: impl IntoIterator<Item = N>) -> Self {
        Self::Sequence(nodes.into_iter().map(IntoAnimationNode::into_animation_node).collect())
    }
    /// One of them, picked at random depending on its weight.
    pub fn random<N: IntoAnimationNode<M>>(nodes: impl IntoIterator<Item = (N, float)>) -> Self {
        Self::Random(nodes.into_iter().map(|(node, weight)| Weighted::new(node.into_animation_node(), weight)).collect())
    }
    /// The first one whose period is now (see [`Calendar`]). A text is parsed as a period (it panics if it is not one).
    #[track_caller]
    pub fn calendar<P: ToPeriod, N: IntoAnimationNode<M>>(nodes: impl IntoIterator<Item = (P, N)>) -> Self {
        Self::Calendar(
            nodes
                .into_iter()
                .map(|(period, node)| Dated::new(period.to_period().into_owned(), node.into_animation_node()))
                .collect(),
        )
    }

    /// The same node, with other models.
    pub fn map<M2>(self, f: &mut impl FnMut(M) -> M2) -> AnimationNode<M2> {
        match self {
            Self::Model(model) => AnimationNode::Model(f(model)),
            Self::Name(name) => AnimationNode::Name(name),
            Self::Sequence(nodes) => AnimationNode::Sequence(nodes.into_iter().map(|node| node.map(f)).collect()),
            Self::Random(nodes) => {
                AnimationNode::Random(nodes.into_iter().map(|w| Weighted::new(w.value.map(f), w.weight)).collect())
            }
            Self::Calendar(nodes) => {
                AnimationNode::Calendar(nodes.into_iter().map(|d| Dated::new(d.period, d.value.map(f))).collect())
            }
        }
    }

    /// Calls `f` on every name it refers to (the names of the pack), recursively.
    pub fn for_each_name_mut(&mut self, f: &mut impl FnMut(&mut String)) {
        match self {
            Self::Model(_) => {}
            Self::Name(name) => f(name),
            Self::Sequence(nodes) => nodes.iter_mut().for_each(|node| node.for_each_name_mut(f)),
            Self::Random(nodes) => nodes.iter_mut().for_each(|w| w.value.for_each_name_mut(f)),
            Self::Calendar(nodes) => nodes.iter_mut().for_each(|d| d.value.for_each_name_mut(f)),
        }
    }

    /// The node `index` inside, as chosen while playing (see [`AnimationsPlayer`]).
    pub(crate) fn child<'a>(&'a self, pack: &'a Animations<M>, index: usize) -> Option<&'a AnimationNode<M>> {
        match self {
            Self::Model(_) => None,
            Self::Name(name) => (index == 0).then(|| pack.animations.get(name.as_str())).flatten(),
            Self::Sequence(nodes) => nodes.get(index),
            Self::Random(nodes) => nodes.get(index).map(|w| &w.value),
            Self::Calendar(nodes) => nodes.get(index).map(|d| &d.value),
        }
    }
}

/// A value and its weight, to be picked at random (see [`AnimationNode::Random`]).
///
/// Serialized as `(value, weight)`, or `value` for a weight of `1`.
#[derive(Clone, PartialEq, Debug)]
pub struct Weighted<T> {
    pub value: T,
    /// How likely it is: twice the weight, twice as likely. `0`: never.
    pub weight: float,
}
impl<T> Weighted<T> {
    pub const fn new(value: T, weight: float) -> Self {
        Self { value, weight }
    }
}
impl<T> From<T> for Weighted<T> {
    fn from(value: T) -> Self {
        Self::new(value, 1.)
    }
}

/// A value for a period (see [`AnimationNode::Calendar`]).
///
/// Serialized as `(period, value)`, or `value` for always.
#[derive(Clone, PartialEq, Debug)]
pub struct Dated<T> {
    pub period: Period,
    pub value: T,
}
impl<T> Dated<T> {
    pub const fn new(period: Period, value: T) -> Self {
        Self { period, value }
    }
}
impl<T> From<T> for Dated<T> {
    fn from(value: T) -> Self {
        Self::new(Period::Always, value)
    }
}

impl<M> From<&str> for Weighted<AnimationNode<M>> {
    fn from(name: &str) -> Self {
        AnimationNode::name(name).into()
    }
}
impl<M> From<&str> for Dated<AnimationNode<M>> {
    fn from(name: &str) -> Self {
        AnimationNode::name(name).into()
    }
}
/// What is an animation of a pack of models `M` ([`AnimationNode`]): a node, a model, or a text (the name of an
/// animation of the pack).
pub trait IntoAnimationNode<M> {
    fn into_animation_node(self) -> AnimationNode<M>;
}
impl<M> IntoNode<M, AnimationNode<M>> for AnimationNode<M> {
    fn into_node(self) -> AnimationNode<M> {
        self
    }
}
impl<M> FromModelOrName<M> for AnimationNode<M> {
    fn from_model(model: M) -> Self {
        Self::Model(model)
    }
    fn from_name(name: String) -> Self {
        Self::Name(name)
    }
}
/// The nodes, the models and the names: see [`IntoNode`].
impl<M, T> IntoAnimationNode<M> for T
where
    T: IntoNode<M, AnimationNode<M>>,
{
    fn into_animation_node(self) -> AnimationNode<M> {
        self.into_node()
    }
}

#[cfg(feature = "serde")]
mod serde_impl {
    use super::*;
    use serde::ser::SerializeTuple;

    impl<M: Serialize> Serialize for AnimationNode<M> {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Model(model) => serializer.serialize_newtype_variant("AnimationNode", 0, "model", model),
                Self::Name(name) if serializer.is_human_readable() => serializer.serialize_str(name),
                Self::Name(name) => serializer.serialize_newtype_variant("AnimationNode", 1, "name", name),
                Self::Sequence(nodes) => serializer.serialize_newtype_variant("AnimationNode", 2, "sequence", nodes),
                Self::Random(nodes) => serializer.serialize_newtype_variant("AnimationNode", 3, "random", nodes),
                Self::Calendar(nodes) => serializer.serialize_newtype_variant("AnimationNode", 4, "calendar", nodes),
            }
        }
    }

    /// The forms of a node in a format made to be read, tried in this order.
    #[derive(Deserialize)]
    #[serde(untagged, rename_all = "snake_case")]
    enum NodeDe<M> {
        Name(String),
        Composed(ComposedDe<M>),
        Model(M),
    }

    /// The variants of a node, in their order: how it is in a binary format.
    #[derive(Deserialize)]
    #[serde(rename_all = "snake_case")]
    enum ComposedDe<M> {
        Model(M),
        Name(String),
        Sequence(Vec<AnimationNode<M>>),
        Random(Vec<Weighted<AnimationNode<M>>>),
        Calendar(Vec<Dated<AnimationNode<M>>>),
    }

    impl<M> From<ComposedDe<M>> for AnimationNode<M> {
        fn from(node: ComposedDe<M>) -> Self {
            match node {
                ComposedDe::Model(model) => Self::Model(model),
                ComposedDe::Name(name) => Self::Name(name),
                ComposedDe::Sequence(nodes) => Self::Sequence(nodes),
                ComposedDe::Random(nodes) => Self::Random(nodes),
                ComposedDe::Calendar(nodes) => Self::Calendar(nodes),
            }
        }
    }

    impl<'de, M: Deserialize<'de>> Deserialize<'de> for AnimationNode<M> {
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            if !deserializer.is_human_readable() {
                return ComposedDe::deserialize(deserializer).map(Self::from);
            }
            Ok(match NodeDe::deserialize(deserializer)? {
                NodeDe::Name(name) => Self::Name(name),
                NodeDe::Composed(node) => Self::from(node),
                NodeDe::Model(model) => Self::Model(model),
            })
        }
    }

    impl<T: Serialize> Serialize for Weighted<T> {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            if self.weight == 1. && serializer.is_human_readable() {
                return self.value.serialize(serializer);
            }
            let mut tuple = serializer.serialize_tuple(2)?;
            tuple.serialize_element(&self.value)?;
            tuple.serialize_element(&self.weight)?;
            tuple.end()
        }
    }

    #[derive(Deserialize)]
    #[serde(untagged, rename_all = "snake_case")]
    enum WeightedDe<T> {
        Pair(T, float),
        Value(T),
    }

    impl<'de, T: Deserialize<'de>> Deserialize<'de> for Weighted<T> {
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            if !deserializer.is_human_readable() {
                return <(T, float)>::deserialize(deserializer).map(|(value, weight)| Self::new(value, weight));
            }
            Ok(match WeightedDe::deserialize(deserializer)? {
                WeightedDe::Pair(value, weight) => Self::new(value, weight),
                WeightedDe::Value(value) => Self::from(value),
            })
        }
    }

    impl<T: Serialize> Serialize for Dated<T> {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            if self.period == Period::Always && serializer.is_human_readable() {
                return self.value.serialize(serializer);
            }
            let mut tuple = serializer.serialize_tuple(2)?;
            tuple.serialize_element(&self.period)?;
            tuple.serialize_element(&self.value)?;
            tuple.end()
        }
    }

    #[derive(Deserialize)]
    #[serde(untagged, rename_all = "snake_case")]
    enum DatedDe<T> {
        Pair(Period, T),
        Value(T),
    }

    impl<'de, T: Deserialize<'de>> Deserialize<'de> for Dated<T> {
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            if !deserializer.is_human_readable() {
                return <(Period, T)>::deserialize(deserializer).map(|(period, value)| Self::new(period, value));
            }
            Ok(match DatedDe::deserialize(deserializer)? {
                DatedDe::Pair(period, value) => Self::new(period, value),
                DatedDe::Value(value) => Self::from(value),
            })
        }
    }
}

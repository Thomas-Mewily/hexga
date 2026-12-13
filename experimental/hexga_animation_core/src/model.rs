//! [`IAnimationModel`]: a single animation, stateless and shared.
use super::*;

/// A single animation: what is shown over time (an image, a color, a position...).
///
/// Stateless, so it can be shared by everything that plays it: the time is in an [`IAnimationPlayer`].
/// See [`AnimationModel`] for keyframes. `Rc`, `Arc`, `Box`, `&`, [`Asset`] and [`File`] of a model are models too.
///
/// The values are given by value: cloned, or computed when they are interpolated. Use cheap values, like the handles of
/// the textures, not the images.
pub trait IAnimationModel {
    type Value;

    /// The duration of one cycle.
    fn duration(&self) -> Duration;

    /// Starts again at the end, otherwise it stays on its last value and finishes.
    fn repeat(&self) -> bool;

    /// The value at this time since the start, clamped in `0..=duration`. `None` when it is empty.
    fn value_at(&self, time: Duration) -> Option<Self::Value>;
}

macro_rules! impl_model_for_pointer {
    ($($pointer:ty),*) => {
        $(
            impl<M> IAnimationModel for $pointer
            where
                M: IAnimationModel + ?Sized,
            {
                type Value = M::Value;
                fn duration(&self) -> Duration {
                    (**self).duration()
                }
                fn repeat(&self) -> bool {
                    (**self).repeat()
                }
                fn value_at(&self, time: Duration) -> Option<Self::Value> {
                    (**self).value_at(time)
                }
            }
        )*
    };
}
impl_model_for_pointer!(&M, &mut M, Box<M>, Rc<M>, Arc<M>);

/// The current value of the asset: it is read-locked during the call (a hot reload waits for it).
impl<M> IAnimationModel for Asset<M>
where
    M: IAnimationModel + Load + Save + Async,
{
    type Value = M::Value;
    fn duration(&self) -> Duration {
        self.value().duration()
    }
    fn repeat(&self) -> bool {
        self.value().repeat()
    }
    fn value_at(&self, time: Duration) -> Option<Self::Value> {
        self.value().value_at(time)
    }
}

impl<M> IAnimationModel for File<M>
where
    M: IAnimationModel + Load + Save,
{
    type Value = M::Value;
    fn duration(&self) -> Duration {
        self.value().duration()
    }
    fn repeat(&self) -> bool {
        self.value().repeat()
    }
    fn value_at(&self, time: Duration) -> Option<Self::Value> {
        self.value().value_at(time)
    }
}

/// What can be made from a model or from the name of an animation: the node of a pack of `hexga_animation`.
pub trait FromModelOrName<M> {
    fn from_model(model: M) -> Self;
    fn from_name(name: String) -> Self;
}

/// Makes a node `N` of models `M`: implemented for the models, and for the texts (names).
///
/// Here rather than with the packs: only the crate of [`IAnimationModel`] knows that a text is not a model.
pub trait IntoNode<M, N> {
    fn into_node(self) -> N;
}
impl<M: IAnimationModel, N: FromModelOrName<M>> IntoNode<M, N> for M {
    fn into_node(self) -> N {
        N::from_model(self)
    }
}
impl<M, N: FromModelOrName<M>> IntoNode<M, N> for &str {
    fn into_node(self) -> N {
        N::from_name(self.to_owned())
    }
}
impl<M, N: FromModelOrName<M>> IntoNode<M, N> for String {
    fn into_node(self) -> N {
        N::from_name(self)
    }
}
impl<M, N: FromModelOrName<M>> IntoNode<M, N> for &String {
    fn into_node(self) -> N {
        N::from_name(self.clone())
    }
}

//! Dyn compatible versions of some std traits (`Eq`, `Hash`, `Clone`), to use them with `dyn Trait`.
use core::{
    any::Any,
    hash::{Hash, Hasher},
};
use std::{rc::Rc, sync::Arc};

pub mod prelude {
    pub use super::traits::*;
}
pub mod traits {
    #[cfg(feature = "std")]
    pub use super::CloneIn;
    pub use super::{DynEq, DynHash};
}

/// [`Eq`], dyn compatible: values of different types are never equal.
pub trait DynEq: Any {
    #[doc(hidden)]
    fn dyn_eq(&self, other: &dyn Any) -> bool;
}
impl<T: Eq + Any> DynEq for T {
    fn dyn_eq(&self, other: &dyn Any) -> bool {
        other.downcast_ref::<T>().is_some_and(|other| self == other)
    }
}

/// [`Hash`], dyn compatible.
pub trait DynHash {
    #[doc(hidden)]
    fn dyn_hash(&self, state: &mut dyn Hasher);
}
impl<T: Hash + ?Sized> DynHash for T {
    fn dyn_hash(&self, mut state: &mut dyn Hasher) {
        self.hash(&mut state);
    }
}

/// [`Clone`] into a box / an arc / a rc of `D` (ex: a `dyn Trait`), dyn compatible.
///
/// To clone a `dyn Trait`: add methods returning `Box<dyn Trait>`... to the trait, and implement `CloneIn<dyn Trait>` for `dyn Trait` with them
/// (it can't be a supertrait of the trait: a trait can't use its own `dyn` in its supertraits).
#[cfg(feature = "std")]
pub trait CloneIn<D: ?Sized> {
    fn clone_in_box(&self) -> std::boxed::Box<D>;
    fn clone_in_arc(&self) -> std::sync::Arc<D>;
    fn clone_in_rc(&self) -> std::rc::Rc<D>;
}

impl<T> CloneIn<T> for T where T: Clone
{
    fn clone_in_box(&self) -> std::boxed::Box<T> {
        Box::new(self.clone())
    }

    fn clone_in_arc(&self) -> std::sync::Arc<T> {
        Arc::new(self.clone())
    }

    fn clone_in_rc(&self) -> std::rc::Rc<T> {
        Rc::new(self.clone())
    }
}
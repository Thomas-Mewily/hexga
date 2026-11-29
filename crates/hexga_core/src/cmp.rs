//! [`core::cmp`], and [`DynEq`]: a dyn compatible [`Eq`].
use core::any::Any;

re_export_items_from_std_or_core!(cmp);

pub mod prelude {
    pub use super::traits::*;
}
pub mod traits {
    pub use super::{Ord, PartialOrd, Eq, PartialEq, DynEq};
}

/// [`Eq`], dyn compatible (to use it with `dyn Trait`): values of different types are never equal.
pub trait DynEq: Any {
    fn dyn_eq(&self, other: &dyn Any) -> bool;
}
impl<T: Eq + Any> DynEq for T {
    fn dyn_eq(&self, other: &dyn Any) -> bool {
        other.downcast_ref::<T>().is_some_and(|other| self == other)
    }
}

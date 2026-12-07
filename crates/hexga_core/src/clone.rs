//! [`core::clone`], and [`CloneIn`]: a dyn compatible [`Clone`].

re_export_items_from_std_or_core!(clone);

pub mod prelude {
    #[allow(unused)]
    pub use super::traits::*;
}
pub mod traits {
    #[cfg(feature = "std")]
    pub use super::{Clone, CloneIn};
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

#[cfg(feature = "std")]
impl<T> CloneIn<T> for T
where
    T: Clone,
{
    fn clone_in_box(&self) -> std::boxed::Box<T> {
        std::boxed::Box::new(self.clone())
    }
    fn clone_in_arc(&self) -> std::sync::Arc<T> {
        std::sync::Arc::new(self.clone())
    }
    fn clone_in_rc(&self) -> std::rc::Rc<T> {
        std::rc::Rc::new(self.clone())
    }
}

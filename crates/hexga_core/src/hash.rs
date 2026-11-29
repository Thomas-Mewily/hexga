//! [`core::hash`], and [`DynHash`]: a dyn compatible [`Hash`].

re_export_items_from_std_or_core!(hash);

pub mod prelude {
    pub use super::traits::*;
}
pub mod traits {
    pub use super::{Hash, Hasher, DynHash};
}

/// [`Hash`], dyn compatible (to use it with `dyn Trait`).
pub trait DynHash {
    fn dyn_hash(&self, state: &mut dyn Hasher);
}
impl<T: Hash + ?Sized> DynHash for T {
    fn dyn_hash(&self, mut state: &mut dyn Hasher) {
        self.hash(&mut state);
    }
}

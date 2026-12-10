use super::*;

mod collect_to;
pub use collect_to::*;

mod try_from_iter;
pub use try_from_iter::*;

// Warning : std::iter define the `Empty` iterator, but we also define `Empty` as the Empty type ()
re_export_items_from_std_or_core!(iter);

pub mod prelude {
    pub use super::collect_to::*;
    // Keep the generic `iter`/`iter_mut` extensions explicit so collection-specific methods can define their order.
    pub use super::try_from_iter::{CapacityFullError, IterPredicate, Product, Sum, TryFromIterator, WrongLenError};
}

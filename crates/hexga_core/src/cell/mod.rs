re_export_items_from_std_or_core!(cell);

#[cfg(feature = "std")]
pub use hexga_singleton::{DifferentThreadError, SingleThreadCell, SingleThreadError, SingleThreadMutError};

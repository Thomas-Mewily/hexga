use super::*;

// The `Bijection<C, B>` container is not ported to the context based `BijectionFn` yet.
// Missing Crop trait, and see how to merge the experimental grid with grid using bijection
//mod bijection;
//pub use bijection::*;

mod bijection_fn;
pub use bijection_fn::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::bijection_fn::{BijectionIdentity, BijectionInverse, BijectionCombine, BijectionRev};
}

pub mod traits {
    pub use super::bijection_fn::BijectionFn;
}

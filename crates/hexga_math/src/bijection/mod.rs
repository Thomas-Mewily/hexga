use super::*;

mod bijection;
pub use bijection::*;

mod bijection_fn;
pub use bijection_fn::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::bijection::BijectiveCollection;
    pub use super::bijection_fn::{BijectionIdentity, BijectionInverse, BijectionCombine, BijectionRev};
}

pub mod traits {
    pub use super::bijection_fn::BijectionFn;
}

pub use traits::*;

pub use hexga_core::cfg::{CfgDeserialize, CfgSerialize};

pub(crate) mod prelude {
    pub use super::traits::*;
}

pub mod traits {
    pub use super::{CfgDeserialize, CfgSerialize};
}

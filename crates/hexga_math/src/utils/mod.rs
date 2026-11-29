use super::*;

pub use hexga_time as time;

pub mod default;
use default::*;

//mod tween;
//pub use tween::Tween;

pub(crate) mod prelude {
    pub use super::traits::*;
    pub use super::default::*;
    //pub use super::tween::Tween;
    pub use hexga_time::prelude::*;
}

pub(crate) mod traits {
    pub use super::default::*;
    pub use hexga_time::traits::*;
}

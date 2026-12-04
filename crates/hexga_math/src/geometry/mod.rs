use super::*;

pub mod vector;
use vector::*;

pub mod matrix;
use matrix::*;

pub mod circle;
pub mod line;

mod orientation;
pub use orientation::*;

pub mod rectangle;
use rectangle::*;

pub mod transform;
use transform::*;

pub mod angle;
use angle::*;

pub mod coefficient;
use coefficient::*;

pub(crate) mod _prelude {
    pub use super::{
        angle::prelude::*,
        circle::prelude::*,
        coefficient::prelude::*,
        line::prelude::*,
        matrix::prelude::*,
        orientation::prelude::*,
        rectangle::prelude::*,
        transform::prelude::*,
        vector::prelude::*,
    };
}

pub(crate) mod _traits {
    pub use super::{
        angle::traits::*,
        line::traits::*,
        matrix::traits::*,
        orientation::traits::*,
        rectangle::traits::*,
        transform::traits::*,
        vector::traits::*,
    };
}

use super::*;

pub mod vector;
use vector::*;

pub mod matrix;
use matrix::*;

pub mod circle;
pub mod line;

// Todo need to be review
//mod orientation;
//pub use orientation::*;

mod collision;
use collision::*;

pub mod rectangle;
use rectangle::*;

pub mod transform;
use transform::*;

pub mod angle;
use angle::*;

pub mod distance;
use distance::*;

pub mod shape;
use shape::*;

pub mod coefficient;
use coefficient::*;

pub mod tickness;
use tickness::*;

pub(crate) mod _prelude {
    pub use super::{
        angle::prelude::*,
        circle::prelude::*,
        coefficient::prelude::*,
        distance::prelude::*,
        line::prelude::*,
        matrix::prelude::*,
        //orientation::prelude::*,
        rectangle::prelude::*,
        transform::prelude::*,
        tickness::prelude::*,
        vector::prelude::*,
        shape::prelude::*,
    };
}

pub(crate) mod _traits {
    pub use super::{
        angle::traits::*,
        circle::traits::*,
        coefficient::traits::*,
        distance::traits::*,
        line::traits::*,
        matrix::traits::*,
        //orientation::traits::*,
        rectangle::traits::*,
        transform::traits::*,
        tickness::traits::*,
        vector::traits::*,
        shape::traits::*,
    };
}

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

pub mod collision;
use collision::*;

pub mod polygon;
use polygon::*;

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

pub mod direction;
use direction::*;

pub(crate) mod _prelude {
    pub use super::{
        collision::prelude::*,
        angle::prelude::*,
        circle::prelude::*,
        coefficient::prelude::*,
        distance::prelude::*,
        line::prelude::*,
        matrix::prelude::*,
        //orientation::prelude::*,
        rectangle::prelude::*,
        polygon::prelude::*,
        transform::prelude::*,
        tickness::prelude::*,
        direction::prelude::*,
        vector::prelude::*,
        shape::prelude::*,
    };
}

pub(crate) mod _traits {
    pub use super::{
        collision::traits::*,
        angle::traits::*,
        circle::traits::*,
        coefficient::traits::*,
        distance::traits::*,
        line::traits::*,
        matrix::traits::*,
        //orientation::traits::*,
        rectangle::traits::*,
        polygon::traits::*,
        transform::traits::*,
        tickness::traits::*,
        direction::traits::*,
        vector::traits::*,
        shape::traits::*,
    };
}

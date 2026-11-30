use super::*;

pub mod vector;
use vector::*;

pub mod matrix;
use matrix::*;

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
        angle::{Angle, AngleOf},
        coefficient::Coef,
        matrix::prelude::*,
        rectangle::prelude::*,
        vector::prelude::*,
    };
}

pub(crate) mod _traits {
    pub use super::{
        angle::{ToAngle, ToAngleComposite},
        matrix::traits::*,
        rectangle::prelude::*,
        transform::*,
        vector::traits::*,
    };
}

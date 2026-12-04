use super::*;

mod position;
pub use position::*;

mod rotation;
pub use rotation::*;

mod scale;
pub use scale::*;

mod matrix;
pub use matrix::*;

mod transform;
pub use transform::Transform;

pub mod prelude {
    pub use super::transform::Transform;
}

pub mod traits {
    pub use super::{
        matrix::{GetMatrix, GetMatrixMulExtension, SetMatrix},
        position::{GetPosition, SetPosition},
        rotation::{RotateX, RotateY, RotateZ},
        scale::{GetScale, SetScale},
    };
}

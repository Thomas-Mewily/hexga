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
pub use transform::*;

mod transform_kind;
pub use transform_kind::*;

pub mod prelude {
    pub use super::{transform::Transform, transform_kind::TransformKind};
}

pub mod traits {
    pub use super::{
        matrix::{GetMatrix, GetMatrixMulExtension, SetMatrix},
        position::{GetPosition, SetPosition},
        rotation::{RotateX, RotateY, RotateZ},
        scale::{GetScale, SetScale},
        transform_kind::TransformPoint,
    };
}

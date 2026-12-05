use super::*;

mod position;
pub use position::*;

mod rotation;
pub use rotation::*;

mod scale;
pub use scale::*;

mod matrix;
pub use matrix::*;

// Todo need to be review
//mod transform;
//pub use transform::*;

pub mod prelude {
    //pub use super::transform::Transform;
}

pub mod traits {
    pub use super::{
        matrix::{GetMatrix, GetMatrixMulExtension, SetMatrix},
        position::{GetPosition, SetPosition},
        rotation::{RotateX, RotateY, RotateZ},
        scale::{GetScale, SetScale},
    };
}

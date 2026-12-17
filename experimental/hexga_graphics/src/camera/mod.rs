use super::*;

mod camera;
pub use camera::*;

mod focus;
pub use focus::*;

pub mod prelude {
    pub use super::camera::{Camera, Camera3D};
    pub use super::focus::{FocusAspect, FocusRect, FocusedRect};
    pub use super::traits::*;
}

pub mod traits {
    pub use super::camera::{GetCamera, SetCamera};
}

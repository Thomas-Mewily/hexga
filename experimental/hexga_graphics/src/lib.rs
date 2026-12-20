#![doc = include_str!("../README.md")]
#![allow(dead_code)]
#![allow(unused)]
#![recursion_limit = "256"]
use hexga::prelude::*;

use gpu::experimental::prelude::*;
use gpu::prelude::*;
use hexga::range::Range;
use std::sync::Arc;

pub use hexga_wgpu as gpu;
pub use hexga_wgpu::wgpu;
pub use hexga_graphics_macro::{wgsl, wgsl_shader};

//#[cfg(feature = "gpu")]
//pub use hexga_wgpu::wgpu;
//#[cfg(feature = "gpu")]
//pub(crate) use hexga_wgpu::{GpuVec, prelude::*};
//#[cfg(feature = "gpu")]
//pub(crate) type GpuVertexBufferLayout<'a> = wgpu::VertexBufferLayout<'a>;

pub mod render;
pub(crate) use render::*;

pub mod camera;
pub(crate) use camera::*;

pub mod mesh;
pub(crate) use mesh::*;

pub use hexga_draw::vertex;
pub(crate) use vertex::*;

pub mod typedef;
pub(crate) use typedef::*;

pub use hexga_draw::scissor;
pub(crate) use scissor::*;

pub mod style;
pub(crate) use style::*;

pub use hexga_draw::viewport;
pub(crate) use viewport::*;

pub mod texture;
pub(crate) use texture::TextureSampled;

pub mod font;
pub(crate) use font::*;

pub mod shader;
pub(crate) use shader::*;

pub mod draw;
pub(crate) use draw::prelude::*;

pub mod prelude {
    pub use super::{wgsl, wgsl_shader};
    pub use super::typedef::*;

    pub use super::traits::*;
    pub use super::{camera::prelude::*, draw::prelude::*, font::prelude::*, mesh::prelude::*, render::prelude::*, scissor::prelude::*, style::prelude::*, texture::prelude::*, vertex::prelude::*, viewport::prelude::*};
}

pub mod traits {
    pub use super::{camera::traits::*, draw::traits::*, font::traits::*, mesh::traits::*, render::traits::*, scissor::traits::*, style::traits::*, texture::traits::*, viewport::traits::*};
}

//! The state of the immediate renderer, without the singleton `Draw` that uses it (that one is in `hexga_engine`).
use super::*;
use hexga_graphics::gpu::experimental::prelude::*;
use hexga::math;
use hexga_graphics::wgpu::RenderPipeline;

pub use hexga_graphics::draw::{self, *};
/// The units that depend on the screen: the same as `crate::ui`.
pub use hexga_graphics::draw::ui;

mod graphics_ctx;
#[cfg(test)]
pub(crate) use graphics_ctx::tests::init_gpu;
pub use graphics_ctx::*;

mod wgpu_convert;
pub(crate) use wgpu_convert::*;

mod gpu_render;
pub(crate) use gpu_render::*;

mod batch;
pub(crate) use batch::Batch;

pub mod prelude {
    pub use super::traits::*;
    pub use hexga_graphics::prelude::*;
}

pub mod traits {
    pub use hexga_graphics::traits::*;
}

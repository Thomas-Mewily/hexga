//! The state of the immediate renderer, without the singleton `Draw` that uses it (that one is in `hexga_engine`).
use super::*;
use hexga_graphics::gpu::experimental::prelude::*;
use hexga::math;
use hexga_graphics::{vertex, vertex::WgpuVertexDesc, wgpu::RenderPipeline};

pub mod draw;
pub use draw::*;

mod graphics_ctx;
pub use graphics_ctx::*;

mod gpu_render;
pub(crate) use gpu_render::*;

pub mod prelude {
    pub use super::draw::{DrawCircle, DrawEllipse, DrawLine, DrawQuad, DrawText, Font, InvalidFont, RasterizeText, TextCache, DrawTextExt};
    pub use super::traits::*;
    pub use hexga_graphics::prelude::*;
}

pub mod traits {
    pub use super::draw::{DrawCircleExt, DrawEllipseExt, DrawLineExt, DrawQuadExt, Drawable, Drawer};
    pub use hexga_graphics::traits::*;
}

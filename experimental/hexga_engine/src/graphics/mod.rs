use super::*;
use crate::event_loop::window::experimental::{WinitWindow, WinitWindowShared};
pub use hexga_graphics::*;

use hexga_graphics::gpu::experimental::prelude::*;
use hexga_graphics::{vertex::WgpuVertexDesc, wgpu::RenderPipeline};

mod pen;
pub use pen::*;

mod draw;
pub use draw::*;

pub mod prelude {
    pub(crate) use hexga_engine_core::graphics::Graphics;
    pub use super::draw::{DrawCircle, DrawEllipse, DrawLine, DrawQuad, DrawText, Font, InvalidFont, RasterizeText, TextCache, DrawTextExt};
    pub use super::pen::Draw;
    pub use super::traits::*;
    pub use hexga_graphics::prelude::*;
}

pub mod traits {
    pub use super::draw::{DrawCircleExt, DrawEllipseExt, DrawLineExt, DrawQuadExt, Drawable, DrawableExt, Drawer, UpdateAndDraw};
    pub use hexga_graphics::traits::*;
}
pub(crate) use prelude::*;

//! The state of the immediate renderer, without the singleton `Draw` that uses it (that one is in `hexga_engine`).
use super::*;
use hexga_graphics::gpu::experimental::prelude::*;
use hexga::math;
use hexga_graphics::{vertex, vertex::WgpuVertexDesc, wgpu::RenderPipeline};

pub mod draw;
pub use draw::*;

mod ui_number;
pub use ui_number::*;

mod graphics_ctx;
#[cfg(test)]
pub(crate) use graphics_ctx::tests::init_gpu;
pub use graphics_ctx::*;

mod wgpu_convert;
pub(crate) use wgpu_convert::*;

mod gpu_render;
pub(crate) use gpu_render::*;

pub mod prelude {
    pub use super::draw::{
        DashDirection, DashedLine, DrawCircle, DrawDup, DrawEllipse, DrawLine, DrawOutline, DrawPop, DrawPush, DrawQuad, Textured, DrawSet, DrawText, DrawTransformed, DrawTriangle,
        DrawWireframe, DrawWith, PowWarp,
    };
    pub use super::traits::*;
    pub use super::ui_number::{RectUi, RectUiOf, UiNumber, UiScale, VecUi, VecUiOf};
    pub use hexga_graphics::prelude::*;
}

pub mod traits {
    pub use super::draw::{DrawCircleExt, DrawEllipseExt, DrawLineExt, DrawOutlineExt, DrawQuadExt, DrawState, DrawTextExt, DrawTriangleExt, DrawWithExt, DrawShape, Outline, Drawable, DrawableInRect, Drawer};
    pub use super::ui_number::UiConvert;
    pub use hexga_graphics::traits::*;
}

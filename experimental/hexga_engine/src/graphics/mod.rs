use super::*;
use crate::event_loop::window::experimental::{WinitWindow, WinitWindowShared};
pub use hexga_graphics::*;

use hexga_graphics::gpu::experimental::prelude::*;
use hexga_graphics::{vertex::WgpuVertexDesc, wgpu::RenderPipeline};

mod draw;
pub use draw::*;

mod focus;
pub use focus::*;

mod shader_scope;
pub use shader_scope::*;

mod effect_stack;
pub use effect_stack::*;

mod ui_number;
pub use ui_number::*;
pub use hexga_engine_core::graphics::{RectUi, RectUiOf, UiConvert, UiNumber, UiScale, VecUi, VecUiOf};

mod draw_ext;
pub use draw_ext::*;

pub mod prelude {
    pub(crate) use hexga_engine_core::graphics::Graphics;
    pub use super::draw_ext::{
        DashDirection, DashedLine, DrawCircle, DrawDup, DrawEllipse, DrawLine, DrawOutline, DrawPop, DrawPush, DrawQuad, Textured, DrawSet, DrawText, DrawTransformed, DrawTriangle,
        DrawWireframe, DrawWith, PowWarp,
    };
    pub use super::draw::Draw;
    pub use super::focus::FocusScope;
    pub use super::shader_scope::ShaderScope;
    pub use super::effect_stack::EffectStack;
    pub use super::traits::*;
    pub use hexga_engine_core::graphics::{RectUi, RectUiOf, UiNumber, UiScale, VecUi, VecUiOf};
    pub use hexga_graphics::prelude::*;
}

pub mod traits {
    pub use super::draw_ext::{DrawCircleExt, DrawEllipseExt, DrawLineExt, DrawOutlineExt, DrawQuadExt, DrawState, DrawTextExt, DrawTriangleExt, DrawWithExt, DrawShape, Outline, Drawable, DrawableExt, DrawableInRect, DrawableInRectExt, Drawer, UpdateAndDraw};
    pub use super::ui_number::UiConvertExt;
    pub use hexga_engine_core::graphics::UiConvert;
    pub use hexga_graphics::traits::*;
}
pub(crate) use prelude::*;

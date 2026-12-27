use super::*;
use crate::event_loop::window::experimental::{WinitWindow, WinitWindowShared};
pub use hexga_graphics::*;

use hexga_graphics::gpu::experimental::prelude::*;
use hexga_graphics::wgpu::RenderPipeline;

mod draw_singleton;
pub use draw_singleton::*;

mod focus;
pub use focus::*;

mod effect_stack;
pub use effect_stack::*;

mod draw_ext;
pub use draw_ext::*;

pub use hexga_graphics::draw::drawable;

pub mod prelude {
    pub(crate) use hexga_engine_core::graphics::Graphics;
    pub use super::draw_singleton::Draw;
    pub use super::focus::FocusScope;
    pub use super::effect_stack::EffectStack;
    pub use super::traits::*;
    pub use hexga_graphics::prelude::*;
}

pub mod traits {
    pub use super::draw_ext::{DrawableExt, DrawableInRectExt, UpdateAndDraw};
    pub use hexga_graphics::traits::*;
}
pub(crate) use prelude::*;

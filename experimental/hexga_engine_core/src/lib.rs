#![doc = include_str!("../README.md")]
#![allow(unused)]
#![allow(dead_code)]
#![recursion_limit = "256"]
use hexga::prelude::*;
use hexga_event_loop::prelude::*;
use hexga::time::prelude::*;
use hexga_graphics::gpu::prelude::*;
use hexga_graphics::gpu::wgpu;
use std::fmt::Debug;

pub use hexga_event_loop as event_loop;

pub mod animation;
pub mod app;
pub mod graphics;
pub mod window;
pub use hexga_ui as ui;

use prelude::*;
pub mod prelude {
    pub use super::traits::*;
    pub use super::{animation::prelude::*, app::*, graphics::prelude::*, window::*, ui::prelude::*};
    pub use hexga::prelude::*;
    // The cursors loaded from a folder: `CursorPack`...
    pub use hexga_event_loop::window::{CurrentCursor, CursorAnimation, CursorAnimations, CursorImage, CursorPack};
}

pub mod traits {
    pub use super::app::traits::*;
    pub use super::{graphics::traits::*, ui::traits::*};
    pub use hexga::traits::*;
}

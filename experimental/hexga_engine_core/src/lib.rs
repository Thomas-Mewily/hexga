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

pub mod app;
pub mod graphics;
pub mod window;

use prelude::*;
pub mod prelude {
    pub use super::{app::*, graphics::prelude::*, window::*};
    pub use hexga::prelude::*;
}

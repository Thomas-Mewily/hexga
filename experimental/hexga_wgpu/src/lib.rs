#![doc = include_str!("../README.md")]
//#![feature(once_cell_try_insert)]
#![allow(unused)]
#![recursion_limit = "256"]
use hexga::bit;
use hexga::prelude::*;
use std::fmt::Debug;
use std::marker::PhantomData;
use std::ops::{Bound, Deref, DerefMut, RangeBounds};
use std::sync::OnceLock;
use std::sync::{Arc, Mutex};
use wgpu::util::DeviceExt;

pub use wgpu;

pub mod experimental;

mod buffer;
pub use buffer::*;

mod render;
pub use render::*;

mod result;
pub use result::*;

mod instance;
pub use instance::*;

mod gpu;
pub use gpu::*;

mod context;
pub use context::*;

mod stats;
pub use stats::*;

use prelude::*;

pub mod prelude {
    pub use super::buffer::{GBufferUsage, GBufferUsageFlags};
    pub use super::context::GpuContext;
    pub(crate) use super::experimental::*;
    pub use super::gpu::Gpu;
    pub use super::instance::{GpuBackend, GpuInstance, GpuParam, GpuPowerPreference};
    pub use super::result::{GpuError, GpuResult};
    pub use super::traits::*;
    pub use super::{buffer::prelude::*, render::prelude::*};
}

pub mod traits {
    pub use super::{buffer::prelude::*, render::prelude::*};
}

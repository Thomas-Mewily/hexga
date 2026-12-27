#![doc = include_str!("../README.md")]
#![allow(unused)]
#![allow(dead_code)]
#![recursion_limit = "256"]
use hexga::prelude::*;
use crate::event_loop::prelude::*;
use hexga_graphics::gpu::prelude::*;
use hexga_graphics::gpu::wgpu;
pub(crate) use crate::event_loop::log::prelude::*;
use std::any::Any;
use std::fmt::Debug;
use std::marker::PhantomData;
use std::ops::*;
use std::rc::Rc;
use std::sync::{Arc, LazyLock};

pub use hexga::*;
pub use hexga_engine_core::event_loop;
pub use hexga_engine_macro::main;
/// Open a file or a link in another app, the open / save as dialogs, the downloads: see [`Native`](native::Native).
pub use hexga_native as native;
/// The languages of the user, the translations, how the dates and the numbers are written: see [`Locale`](locale::Locale).
pub use hexga_locale as locale;
pub mod app;
pub mod experimental;
pub mod graphics;
pub mod input;
pub mod ui;
pub mod window;
pub mod quick;

use prelude::*;
pub mod prelude {
    pub(crate) use super::experimental::*;
    pub use super::traits::*;
    pub use super::{app::prelude::*, graphics::prelude::*, input::prelude::*, ui::prelude::*, window::prelude::*};
    pub use hexga::prelude::*;
    // The animations of textures: `SpriteAnimation`, `TextureAnimation`...
    pub use hexga_engine_core::animation::prelude::*;
    // The cursors loaded from a folder: `CursorPack`...
    pub use hexga_engine_core::event_loop::window::{CurrentCursor, CursorAnimation, CursorAnimations, CursorImage, CursorPack};
    // Open a file or a link in another app, the dialogs, the downloads: `Native`, `FileDialog`...
    pub use hexga_native::prelude::*;
    // The languages of the user and the translations: `Locale`.
    pub use hexga_locale::prelude::*;
}

pub mod traits {
    pub use super::app::traits::*;
    pub use super::input::traits::*;
    pub use super::ui::traits::*;
    pub use hexga::io::traits::Sources;
    pub use hexga::traits::*;
}

use super::*;

mod winit_convert;
pub use winit_convert::*;

mod app_window;
pub use app_window::*;

mod bundled_cursor;

mod current_cursor;
pub use current_cursor::*;

mod cursor_image;
pub use cursor_image::*;

mod cursor_pack;
pub use cursor_pack::*;

mod cursor_size;
mod system_cursor;

mod cursor;
pub use cursor::*;

#[cfg(target_arch = "wasm32")]
pub(crate) mod web_drop;
#[cfg(target_arch = "wasm32")]
pub(crate) mod web_keyboard;

pub use hexga_app_event::window::*;

pub mod prelude {
    pub use super::app_window::{Window, WindowParam, WindowResult};
    /*
    pub(crate) use super::{Window, WindowParam, WindowLevel, WinitWindowID, WinitWindowShared, ExternLibConvert};
    pub use super::{WindowAttribute, WindowEvent};
    */
    //pub use super::{WindowEvent};
    pub use hexga_app_event::window::prelude::*;
    pub use super::current_cursor::CurrentCursor;
    pub use super::cursor_image::CursorImage;
    pub use super::cursor_pack::{CursorAnimation, CursorAnimations, CursorPack};
    pub use hexga_io::traits::Sources;
    pub use super::traits::*;
    pub(crate) use super::winit_convert::ExternLibConvert;
}

pub mod traits {
    pub use hexga_app_event::window::traits::*;
    pub use super::app_window::{WindowAttribute, WindowManager, WindowableNative, WindowableSurface};
    pub use super::current_cursor::CursorTheme;
}

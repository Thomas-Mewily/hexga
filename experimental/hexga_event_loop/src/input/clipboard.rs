use super::*;
use hexga_native::Native;

pub mod prelude {
    pub use super::traits::*;
    pub use super::Clipboard;
}
pub mod traits {
    pub use super::Clipboardable;
}

pub trait Clipboardable {
    fn get_clipboard(&mut self) -> Option<String>;
    fn set_clipboard(&mut self, paste: String) -> Result<(), ()>;
}

/// The clipboard of the platform: the one of [`Native`] ([`Native::get_clipboard`], [`Native::set_clipboard`]).
#[derive(Clone, Copy, Debug, Default)]
pub struct Clipboard;

impl Clipboard {
    pub fn new() -> Self {
        Self
    }
}

impl Clipboardable for Clipboard {
    fn get_clipboard(&mut self) -> Option<String> {
        Native.get_clipboard()
    }

    fn set_clipboard(&mut self, paste: String) -> Result<(), ()> {
        Native.set_clipboard(paste).ok_or_void()
    }
}

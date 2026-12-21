//! The events of a window ([`WindowEvent`]).
use super::*;

mod event;
pub use event::*;

pub mod prelude {
    pub use super::event::WindowEvent;
}

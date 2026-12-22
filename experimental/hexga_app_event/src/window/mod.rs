//! The events of a window ([`WindowEvent`]), and what every window has ([`Windowable`]).
use super::*;

mod event;
pub use event::*;

mod windowable;
pub use windowable::*;

pub mod prelude {
    pub use super::event::WindowEvent;
    pub use super::windowable::WindowLevel;
    pub use super::traits::*;
}

pub mod traits {
    pub use super::windowable::Windowable;
}

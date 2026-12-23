//! The events of an app ([`AppEventAction`], [`AppEvent`]...), and its flow ([`AppFlow`]).
use super::*;

mod event;
pub use event::*;

mod theme;
pub use theme::*;

pub mod prelude {
    pub use super::event::{ActionEvent, AppEvent, AppEventAction, AppEventCustom, AppFlow, AppTime, ClipboardEvent, DroppedFile, FileEvent, ProfilerEvent};
    pub use super::theme::AppTheme;
}

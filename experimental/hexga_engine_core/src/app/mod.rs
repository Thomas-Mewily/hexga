use super::*;

mod diagnostics;
pub use diagnostics::*;

mod param;
pub use param::*;

mod main_loop;
pub use main_loop::*;

pub use hexga_event_loop::app::{WithAppParam, WithAppShortcut};

pub mod traits {
    pub use super::{main_loop::AppMainOutput, param::IntoAppParam};
    pub use hexga_event_loop::app::{WithAppParam, WithAppShortcut};
}

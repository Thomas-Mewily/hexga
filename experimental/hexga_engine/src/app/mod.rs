use super::*;

mod param;
pub use param::*;

mod runner;
pub use runner::*;

mod event;
pub use event::*;

mod main_loop;
pub use main_loop::*;

mod time;
pub use time::*;

pub use hexga_event_loop::app::{AppRunRaw, AppSendEvent, AsyncEvent, WithAppParam, WithAppShortcut};
pub use hexga_event_loop::app::{AppControlFlow, AppError, AppEvent, AppEventAction, AppFlow, AppEventCustom, AppProxy, AppResult, AppShortcut, EventLoop, EventLoopMessage, EventLoopParam, EventResult};

pub mod prelude {
    pub(crate) use super::event::{AppCustomEvent, AppInternalEventLoop, AppInternalEventLoopMessage, AppInternalMessage, AppInternalProxy};
    pub use super::main_loop::{AppEventHandle, AppFrame, AppLoop};
    pub use super::time::{AppTime, Tick};
    pub use super::param::AppParam;
    pub use super::{AppControlFlow, AppError, AppEvent, AppEventAction, AppFlow, AppEventCustom, AppResult, AppShortcut, EventLoop, EventResult};
    pub use super::traits::*;
}

pub mod traits {
    pub use super::runner::AppRun;
    pub use hexga_event_loop::app::traits::*;
}

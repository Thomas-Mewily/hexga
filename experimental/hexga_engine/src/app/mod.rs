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

pub use hexga_event_loop::app::{AppRunRaw, AppSendEvent, AsyncSpawn, IAppEvent, WithAppParam, WithAppShortcut};
pub use hexga_event_loop::app::{AppControlFlow, AppError, AppEvent, AppFlow, AppMessage, AppProxy, AppResult, AppShortcut, EventLoop, EventLoopMessage, EventLoopParam, EventResult};

pub mod prelude {
    pub(crate) use super::event::{AppCustomEvent, AppInternalEventLoop, AppInternalEventLoopMessage, AppInternalMessage, AppInternalProxy};
    pub use super::main_loop::{AppLoop, AppFrame};
    pub use super::time::{AppTime, Tick};
    pub use super::param::AppParam;
    pub use super::{AppControlFlow, AppError, AppEvent, AppFlow, AppMessage, AppResult, AppShortcut, EventLoop, EventResult};
    pub use super::traits::*;
}

pub mod traits {
    pub use super::runner::AppRun;
    pub use hexga_event_loop::app::traits::*;
}

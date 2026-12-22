use super::*;

mod app;
pub use app::*;

mod runner;
pub use runner::*;

pub use hexga_app_event::app::*;

/// An event that can be sent from any thread (see [`AppSendEvent`]).
pub trait AsyncEvent: Async {}
impl<E> AsyncEvent for E where E: Async {}

mod event_loop;
pub use event_loop::*;

pub use hexga_event::{EventHandler, EventResult};

pub mod experimental {
    use super::*;

    pub type WinitEventLoopProxy<CustomEvent> = ::winit::event_loop::EventLoopProxy<AppEventCustom<CustomEvent>>;

    pub(crate) type WinitEventLoopActive = ::winit::event_loop::ActiveEventLoop;
    pub(crate) type WinitEventLoop<User> = ::winit::event_loop::EventLoop<User>;
    pub(crate) type WinitWindowEvent = ::winit::event::WindowEvent;
    pub(crate) use ::winit::event as WinitEvent;
}

pub mod prelude {
    pub use super::app::{EventLoop, AppEventLoopPlatform};
    pub use super::EventResult;
    pub use hexga_app_event::app::prelude::*;
    pub use super::runner::{AppControlFlow, AppShortcut, EventLoopParam, UpdateRate};
    pub use super::{AppError, AppResult};
    //pub use super::{HasMutWindow,HasMutKeyboard,HasMutClipboard,HasMutGraphics};
    //pub(crate) use super::{AppDefaultUserEventInner};
    pub(crate) use super::experimental::*;
    pub use super::traits::*;
}

pub mod traits {
    pub use super::app::AppSendEvent;
    pub use hexga_event::traits::*;
    pub use super::AsyncEvent;
    pub use super::runner::{AppRunRaw, WithAppParam, WithAppShortcut};
}

pub type AppResult<T = ()> = Result<T, AppError>;
pub type AppError = ();

pub fn init_if_needed() {
    use crate::{crash::Crash, log::Log};

    Crash.init_if_needed();
    Log.init_if_needed_with(log::app_log_config);
}

pub use app::source_window;

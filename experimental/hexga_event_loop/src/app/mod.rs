use super::*;

mod app;
pub use app::*;

mod runner;
pub use runner::*;

mod event;
pub use event::*;

mod theme;
pub use theme::*;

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
    pub use super::event::{ActionEvent, AppEvent, AppEventAction, AppEventCustom, AppFlow, ClipboardEvent, FileEvent};
    pub use super::runner::{AppControlFlow, AppShortcut, EventLoopParam};
    pub use super::theme::AppTheme;
    pub use super::{AppError, AppResult};
    //pub use super::{HasMutWindow,HasMutKeyboard,HasMutClipboard,HasMutGraphics};
    //pub(crate) use super::{AppDefaultUserEventInner};
    pub(crate) use super::experimental::*;
    pub use super::traits::*;
}

pub mod traits {
    pub use super::app::AppSendEvent;
    pub use hexga_event::traits::*;
    pub use super::event::AsyncEvent;
    pub use super::runner::{AppRunRaw, WithAppParam, WithAppShortcut};
}

pub type AppResult<T = ()> = Result<T, AppError>;
pub type AppError = ();

pub fn init_if_needed() {
    use crate::{crash::Crash, log::Log};
    use hexga_diagnostics::Diagnostics;

    Crash.init_if_needed();
    Log.init_if_needed_with(log::app_log_config);
    Diagnostics.init_if_needed();
}

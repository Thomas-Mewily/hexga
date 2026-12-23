use super::*;

pub use hexga_engine_core::app::{AppFrame, AppMainOutput, AppParam, DebugMenuParam, DebugPanel, DebugPanelFlags, DiagnosticParam, FrameStats, IntoAppParam};

mod runner;
pub use runner::*;

pub(crate) mod diagnostics;
pub use diagnostics::*;

mod debug_menu;
pub use debug_menu::DebugMenu;

mod event;
pub use event::*;

mod main_loop;
pub use main_loop::*;

mod screenshot;
pub(crate) use screenshot::Screenshot;

mod software_cursor;
pub(crate) use software_cursor::SoftwareCursorDrawer;

pub(crate) mod native;

pub use crate::event_loop::app::{AppRunRaw, AppSendEvent, AsyncEvent, WithAppParam, WithAppShortcut};
pub use crate::event_loop::app::{AppControlFlow, AppError, AppEvent, AppEventAction, AppFlow, AppEventCustom, AppProxy, AppResult, AppShortcut, EventLoop, AppEventLoopPlatform, EventLoopParam, EventResult};

pub mod prelude {
    pub(crate) use super::event::{AppCustomEvent, AppInternalEventLoop, AppInternalEventLoopMessage, AppInternalMessage, AppInternalProxy};
    pub use super::main_loop::{AppEventHandle, AppLoop};
    pub use hexga_profiler::Profiler;
    pub use super::{AppFrame, AppParam, DebugMenu, DebugMenuParam, DebugPanel, DebugPanelFlags, DiagnosticParam, FrameStats};
    pub use hexga::time::{Tick,Dt};
    pub use super::{AppControlFlow, AppError, AppEvent, AppEventAction, AppFlow, AppEventCustom, AppResult, AppShortcut, EventLoop, EventResult};
    pub use super::traits::*;
}

pub mod traits {
    pub use super::diagnostics::ProfilerEngineExtension;
    pub use super::runner::AppRun;
    pub use crate::event_loop::app::traits::*;
}

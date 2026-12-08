use crate::event_loop::app::{AppFlow, AppProxy};
//use hexga_graphics::gpu::GpuContext;

use super::*;

pub(crate) type AppInternalEventLoop<'a> = EventLoop<'a, AppCustomEvent>;
pub(crate) type AppInternalProxy = AppProxy<AppCustomEvent>;
pub(crate) type AppInternalMessage = AppEventCustom<AppCustomEvent>;
pub(crate) type AppInternalEventLoopMessage<'a> = AppEventLoopPlatform<'a, AppCustomEvent>;

pub(crate) enum AppCustomEvent {
    SurfaceReady(GpuSurface<'static>),
    GpuReady(GpuContext),
    GpuError(GpuError),
}

/*
pub type AppEvent = PlatformEvent;
pub type AppFlow = PlatformFlow;


#[derive(Clone, PartialEq, Debug)]
pub enum AppMessage<Event=AppEvent>
{
    Event(Event),
    Flow(AppFlow),
}


*/

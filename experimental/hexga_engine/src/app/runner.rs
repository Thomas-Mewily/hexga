//use crate::window::WindowInitGpu;
use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

//pub type AppResult = AppResult;
//pub type AppError = AppError;

// Todo wrap app run for the engine

pub trait AppInit<A>: Fn() -> A + Async {}
impl<S, A> AppInit<A> for S where S: Fn() -> A + Async {}

/// Run an [`EventHandler`] of [`AppEvent`] with the engine (window, gpu, graphics...).
///
/// If the handler returns an error, it is logged and the app exits.
pub trait AppRun: EventHandler<AppEvent, Error: Debug> + Sized + 'static {
    fn run<F>(init: F) -> AppResult
    where
        F: AppInit<Self>,
    {
        Self::run_with_param(init, ___())
    }

    fn run_with_param<F>(init: F, param: AppParam) -> AppResult
    where
        F: AppInit<Self>,
    {
        let p = param.event_loop.clone();
        AppRunner::<F, Self>::run_raw_with_param(|proxy| AppRunner { init, app: None, param, proxy, last_resize: None }, p)
    }
}
impl<S> AppRun for S where S: EventHandler<AppEvent, Error: Debug> + Sized + 'static {}

//pub type AppCtx<'a> = ();

pub(crate) struct AppRunner<F, A>
where
    F: AppInit<A>,
    A: EventHandler<AppEvent, Error: Debug>,
{
    init: F,
    app: Option<A>,
    param: AppParam,
    proxy: AppInternalProxy,
    /// When the window was last resized, until the surface is reconfigured to its size.
    last_resize: Option<Time>,
}

/// The surface is reconfigured (slow) once the window didn't change its size for this long.
/// Until then the frames are drawn on a render target, see `Graphics`.
fn surface_settle_delay() -> Duration {
    Duration::from_millis(500.)
}

impl<F, A> AppRunner<F, A>
where
    F: AppInit<A>,
    A: EventHandler<AppEvent, Error: Debug>,
{
    /// Reconfigures the surface to the size of the window, once the window stopped resizing for [`surface_settle_delay`].
    fn settle_surface_if_idle(&mut self) {
        let Some(last_resize) = self.last_resize else {
            return;
        };
        if Time::since_launch() - last_resize < surface_settle_delay() {
            return;
        }
        self.last_resize = None;
        if let Ok(mut window) = WINDOW.try_get_mut()
            && window.configure_surface()
        {
            window.request_draw();
        }
    }

    fn exit(&mut self) {
        WINDOW.reset();
        self.app = None;
    }

    /// Send the message to the user app. Return the message if it was not consumed.
    ///
    /// If the app is not initialized yet, the message is dropped.
    fn send(&mut self, message: AppEvent) -> AppResult<Option<AppEvent>> {
        let Some(app) = &mut self.app else {
            return Ok(None);
        };
        app.handle_event(message).map_err(|err| {
            error!("app failed: {err:?}");
        })
    }

    fn init_stuff_if_needed(&mut self) -> AppResult {
        self.init_graphics_if_needed();
        self.init_app_if_needed()
    }

    fn init_graphics_if_needed(&mut self) {
        if CurrentWindow::is_not_init() || Gpu::is_not_init() {
            return;
        }

        if GRAPHICS.try_get_mut().is_err() {
            let mut w = WINDOW.get_mut();
            if let Some(surface) = w.surface() {
                GRAPHICS
                    .init_from_fn(|| Graphics::new(surface.surface(), w.size()))
                    .ok_or_void()
                    .expect("Can't init the graphics");
            }
        }
    }

    fn init_app_if_needed(&mut self) -> AppResult {
        if self.app.is_some() || Gpu::is_not_init() {
            return Ok(());
        }

        let has_surface = WINDOW.try_get_mut().is_ok_and(|w| w.surface().is_some());
        if !has_surface {
            return Ok(());
        }

        self.app = Some((self.init)());
        self.send(AppEvent::Event(AppEventAction::Window(WindowEvent::Open)))?;
        self.send(AppEvent::Flow(AppFlow::Resume(zero())))?;
        if let Ok(mut w) = WINDOW.try_get_mut() {
            w.request_draw();
        }
        Ok(())
    }

    fn custom(&mut self, custom: AppCustomEvent) -> AppResult {
        match custom {
            AppCustomEvent::SurfaceReady(surface) => {
                let Ok(mut window) = WINDOW.try_get_mut() else {
                    return Ok(());
                };
                let size = window.size();
                window.replace_surface(Some(GpuSurfaceConfigured::from_surface(surface, size)));
                window.resize_surface();
                window.request_draw();
                drop(window);
                self.init_stuff_if_needed()
            }
            AppCustomEvent::GpuReady(gpu) => {
                hexga_graphics::gpu::experimental::GPU.init(gpu).ok_or_void().expect("Can't init the gpu");
                assert!(Gpu::is_init());
                self.init_stuff_if_needed()
            }
            AppCustomEvent::GpuError(_) => panic!("Can't init the gpu"),
        }
    }

    fn flow(&mut self, flow: AppFlow, event_loop: &mut AppInternalEventLoop<'_>) -> AppResult {
        match flow {
            AppFlow::Update(dt) => self.update(dt),
            AppFlow::Draw(dt) => self.draw(dt),
            AppFlow::Resume(dt) => self.resume(dt, event_loop),
            AppFlow::Pause(dt) => self.pause(dt),
            AppFlow::Exit(dt) => self.on_exit(dt),
        }
    }

    fn event(&mut self, ev: AppEventAction) -> AppResult<Option<AppEventAction>> {
        if matches!(ev, AppEventAction::Window(WindowEvent::Resize(_)))
            && let Ok(mut window) = WINDOW.try_get_mut()
        {
            // Cheap: the surface is only reconfigured once the window stops resizing, see `settle_surface_if_idle`.
            window.resize_surface();
            self.last_resize = Some(Time::since_launch());
            // Redraw right away: while the window is dragged, the platform may not wake the loop for anything else.
            window.request_draw();
        }
        // Reload all the loaded assets. The event is still sent to the app.
        if matches!(ev, AppEventAction::Action(ActionEvent::HotReload)) {
            use hexga::asset::HotReload;
            if let Err(errors) = hexga::asset::Assets.try_hot_reload() {
                for error in errors {
                    warn!("Can't reload asset: {error:?}");
                }
            }
        }
        // Before the app, so `Input` already sees the event when the app receives it.
        let _ = INPUT.get_mut().handle_event(&ev);
        match self.send(AppEvent::Event(ev))? {
            Some(AppEvent::Event(event)) => Ok(Some(event)),
            _ => Ok(None),
        }
    }

    fn update(&mut self, dt: Duration) -> AppResult {
        self.settle_surface_if_idle();
        self.send(AppEvent::Flow(AppFlow::Update(dt)))?;
        Ok(())
    }

    fn draw(&mut self, dt: Duration) -> AppResult {
        if self.app.is_none() {
            return Ok(());
        }
        self.settle_surface_if_idle();
        if self.last_resize.is_some()
            && let Ok(mut window) = WINDOW.try_get_mut()
        {
            // Keep drawing until the surface is reconfigured, even if the event loop only wakes up on events.
            window.request_draw();
        }
        if !Self::begin_graphics_frame() {
            return Ok(());
        }
        let result = self.send(AppEvent::Flow(AppFlow::Draw(dt)));
        Self::end_graphics_frame();
        // The frame is over: the presses and releases of `Input` are reset.
        INPUT.get_mut().end_frame();
        result?;
        Ok(())
    }

    /// Begins the frame of [`GRAPHICS`] on the surface of [`WINDOW`]. `false` if there is no surface or no graphics yet.
    fn begin_graphics_frame() -> bool {
        let Ok(mut window) = WINDOW.try_get_mut() else {
            return false;
        };
        let Some(surface) = window.surface() else {
            return false;
        };
        let Ok(mut graphics) = GRAPHICS.try_get_mut() else {
            return false;
        };
        graphics.begin_draw(surface);
        true
    }

    /// Ends the frame of [`GRAPHICS`] on the surface of [`WINDOW`], and presents it.
    fn end_graphics_frame() {
        let Ok(mut window) = WINDOW.try_get_mut() else {
            return;
        };
        let Some(surface) = window.surface() else {
            return;
        };
        if let Ok(mut graphics) = GRAPHICS.try_get_mut() {
            graphics.end_draw(surface);
        }
    }

    fn resume(&mut self, dt: Duration, event_loop: &mut AppInternalEventLoop<'_>) -> AppResult {
        let mut created = false;
        let mut window = WINDOW
            .init_from_fn(|| {
                created = true;
                event_loop.create_window(self.param.window.clone()).expect("failed to create main window")
            })
            .ok_or_void()
            .expect("can't init the main window");

        if created || window.surface().is_none() {
            window.initialize_surface(&self.param.gpu, event_loop).expect("failed to init the surface");
        }
        drop(window);

        self.send(AppEvent::Flow(AppFlow::Resume(dt)))?;
        Ok(())
    }

    fn pause(&mut self, dt: Duration) -> AppResult {
        let result = self.send(AppEvent::Flow(AppFlow::Pause(dt)));
        if let Ok(mut window) = WINDOW.try_get_mut() {
            window.destroy_surface();
        }
        result?;
        Ok(())
    }

    fn on_exit(&mut self, dt: Duration) -> AppResult {
        let result = self.send(AppEvent::Flow(AppFlow::Exit(dt)));
        self.exit();
        result?;
        Ok(())
    }
}

impl<F, A> Drop for AppRunner<F, A>
where
    F: AppInit<A>,
    A: EventHandler<AppEvent, Error: Debug>,
{
    fn drop(&mut self) {
        self.exit();
    }
}

impl<'a, F, A> EventHandler<AppInternalEventLoopMessage<'a>> for AppRunner<F, A>
where
    F: AppInit<A>,
    A: EventHandler<AppEvent, Error: Debug>,
{
    type Error = AppError;

    fn handle_event(&mut self, message: AppInternalEventLoopMessage<'a>) -> EventResult<AppInternalEventLoopMessage<'a>, Self::Error> {
        let AppEventLoopPlatform { event: message, mut event_loop } = message;
        let unconsumed = match message {
            AppEventCustom::Custom(custom) => {
                self.custom(custom)?;
                None
            }
            AppEventCustom::Flow(flow) => {
                self.flow(flow, &mut event_loop)?;
                None
            }
            AppEventCustom::Event(event) => self.event(event)?,
        };
        if EXIT_REQUESTED.swap(false, Ordering::Relaxed) {
            event_loop.lib_winit_event_loop().exit();
        }
        Ok(unconsumed.map(|event| AppEventLoopPlatform::new(AppEventCustom::Event(event), event_loop)))
    }
}

/// Set when the engine must exit the event loop, e.g. when the main future of `#[hexga_engine::main]` returned.
static EXIT_REQUESTED: AtomicBool = AtomicBool::new(false);

/// Exit the event loop after the current message.
pub(crate) fn request_exit() {
    EXIT_REQUESTED.store(true, Ordering::Relaxed);
}

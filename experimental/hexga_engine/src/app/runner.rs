//use crate::window::WindowInitGpu;
use super::*;
use hexga_profiler::{traits::ScopeWith, Profiler, ZoneName};
use std::sync::atomic::{AtomicBool, Ordering};

pub(super) fn event_action_zone(action: &AppEventAction) -> (&'static str, Option<&'static str>) {
    match action {
        AppEventAction::Key(key) => ("key", Some(if key.is_down() { "down" } else { "up" })),
        AppEventAction::KeyModifiers(_) => ("key_modifiers", None),
        AppEventAction::Mouse(mouse) => ("mouse", Some(match mouse {
            MouseEvent::Move(_) => "move",
            MouseEvent::Focus(_) => "focus",
            MouseEvent::Wheel(_) => "wheel",
            MouseEvent::Click(_) => "click",
        })),
        AppEventAction::Touch(touch) => ("touch", Some(match touch.phase {
            TouchPhase::Begin => "begin",
            TouchPhase::Move => "move",
            TouchPhase::End => "end",
            TouchPhase::Cancel => "cancel",
        })),
        AppEventAction::Gesture(gesture) => ("gesture", Some(match gesture.kind {
            GestureKind::Scroll(_) => "scroll",
            GestureKind::Zoom(_) => "zoom",
            GestureKind::Rotate(_) => "rotate",
        })),
        #[cfg(feature = "gamepad")]
        AppEventAction::Gamepad(gamepad) => ("gamepad", Some(match gamepad.kind {
            GamepadEventKind::Connected => "connected",
            GamepadEventKind::Disconnected => "disconnected",
            GamepadEventKind::Button(_) => "button",
            GamepadEventKind::Axis(_) => "axis",
        })),
        AppEventAction::Theme(theme) => ("theme", Some(match theme {
            AppTheme::Light => "light",
            AppTheme::Dark => "dark",
            _ => "other",
        })),
        AppEventAction::Action(action) => ("action", Some(match action {
            ActionEvent::Undo => "undo",
            ActionEvent::Redo => "redo",
            ActionEvent::Print => "print",
            ActionEvent::New => "new",
            ActionEvent::Open => "open",
            ActionEvent::Save => "save",
            ActionEvent::SaveAs => "save_as",
            ActionEvent::Search => "search",
            ActionEvent::Reload => "reload",
            ActionEvent::HotReload => "hot_reload",
            ActionEvent::DebugMenu => "debug_menu",
            ActionEvent::DebugMenuStyle => "debug_menu_style",
            ActionEvent::Screenshot => "screenshot",
        })),
        AppEventAction::Profiler(profiler) => ("profiler", Some(match profiler {
            ProfilerEvent::Timeline { .. } => "timeline",
            ProfilerEvent::Allocations => "allocations",
            ProfilerEvent::FileSystem { .. } => "file_system",
            ProfilerEvent::TexturePacker { .. } => "texture_packer",
            _ => "other",
        })),
        AppEventAction::Clipboard(clipboard) => ("clipboard", Some(match clipboard {
            ClipboardEvent::Cut => "cut",
            ClipboardEvent::Paste(_) => "paste",
            ClipboardEvent::PasteImage(_) => "paste_image",
            ClipboardEvent::Copy => "copy",
        })),
        AppEventAction::File(file) => ("file", Some(match file {
            FileEvent::Drop(_) => "drop",
            FileEvent::Hover(_) => "hover",
            FileEvent::HoveredCancel => "hovered_cancel",
        })),
        AppEventAction::Window(window) => ("window", Some(match window {
            WindowEvent::Resize(_) => "resize",
            WindowEvent::Move(_) => "move",
            WindowEvent::Open => "open",
            WindowEvent::Close => "close",
            WindowEvent::Destroy => "destroy",
            WindowEvent::ToggleFullScreen => "toggle_full_screen",
            WindowEvent::Focus(_) => "focus",
        })),
        _ => ("other", None),
    }
}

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

    fn run_with_param<F>(init: F, mut param: AppParam) -> AppResult
    where
        F: AppInit<Self>,
    {
        diagnostics::init_profiler_if_needed();
        // The shortcuts remapped by the player in the debug menu, over the ones of the app.
        param.event_loop.shortcut = DebugMenu::init(param.debug_menu, param.event_loop.shortcut);
        // The design of the ui chosen in it too.
        #[cfg(feature = "serde")]
        UiDesign.load_default();
        let p = param.event_loop.clone();
        let screenshot = Screenshot::from_env();
        if let Some(screenshot) = &screenshot {
            screenshot.in_background(&mut param.window);
        }
        AppRunner::<F, Self>::run_raw_with_param(|proxy| {
            super::native::init(&proxy);
            AppRunner {
                init,
                app: None,
                param,
                proxy,
                last_resize: None,
                shown_stats: None,
                #[cfg(not(target_arch = "wasm32"))]
                frame_end: Time::default(),
                screenshot,
                software_cursor: SoftwareCursorDrawer::default(),
            }
        }, p)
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
    /// When the window was last resized, until it keeps its size for [`WINDOW_SETTLE_DELAY`].
    last_resize: Option<Time>,
    /// The statistics in the title of the window: see [`Self::show_diagnostic`].
    shown_stats: Option<FrameStats>,
    /// When the last frame ended on the schedule of [`Self::limit_frame_rate`].
    #[cfg(not(target_arch = "wasm32"))]
    frame_end: Time,
    /// Captures a frame then exits, when asked by the environment variables (see [`Screenshot`]).
    screenshot: Option<Screenshot>,
    /// The cursor, when the engine draws it (see [`CurrentCursor::set_software`]).
    software_cursor: SoftwareCursorDrawer,
}

/// The window is considered resized once it kept its size for this long: the surface then gets its exact size.
/// The frames follow the window in the meantime, see [`GpuSurfaceConfigured::fit`].
const WINDOW_SETTLE_DELAY: Duration = Duration::from_secs(0.5);

impl<F, A> AppRunner<F, A>
where
    F: AppInit<A>,
    A: EventHandler<AppEvent, Error: Debug>,
{
    /// Makes the surface fit the window, before drawing a frame.
    fn fit_surface(&mut self) {
        let Some(last_resize) = self.last_resize else {
            return;
        };
        let settled = last_resize.elapsed_since_launch() >= WINDOW_SETTLE_DELAY;
        if settled {
            self.last_resize = None;
        }
        if let Ok(mut window) = WINDOW.try_get_mut() {
            window.fit_surface(settled);
        }
    }

    fn exit(&mut self) {
        crate::ui::native::clear();
        super::native::window_destroyed();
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

        let (event_type, event_name, event_detail) = match &message {
            AppEvent::Flow(AppFlow::Update(_)) => ("AppFlow", "update", None),
            AppEvent::Flow(AppFlow::Draw(_)) => ("AppFlow", "draw", None),
            AppEvent::Flow(AppFlow::Wait(_)) => ("AppFlow", "wait", None),
            AppEvent::Flow(AppFlow::Resume(_)) => ("AppFlow", "resume", None),
            AppEvent::Flow(AppFlow::Pause(_)) => ("AppFlow", "pause", None),
            AppEvent::Flow(AppFlow::Exit(_)) => ("AppFlow", "exit", None),
            AppEvent::Event(action) => {
                let (category, detail) = event_action_zone(action);
                ("AppEventAction", category, detail)
            }
        };

        let result = Profiler.scope_fn_with(ZoneName::from("event"), |_| {
            Profiler.scope_fn_with(ZoneName::from(event_type), |_| {
                Profiler.scope_fn_with(ZoneName::from(event_name), |_| {
                    if let Some(detail) = event_detail {
                        Profiler.scope_fn_with(ZoneName::from(detail), |_| app.handle_event(message))
                    } else {
                        app.handle_event(message)
                    }
                })
            })
        });

        result.map_err(|err| {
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
                    .init_from_fn(|| Graphics::new())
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
        let _engine = diagnostics::FrameGuard::new(diagnostics::ENGINE);
        match custom {
            AppCustomEvent::SurfaceReady(surface) => {
                let Ok(mut window) = WINDOW.try_get_mut() else {
                    return Ok(());
                };
                let size = window.size();
                let mut surface = GpuSurfaceConfigured::from_surface(surface, size);
                surface.set_frame_latency(self.param.gpu.frame_latency);
                // The format chosen by the app, if any (see `CurrentWindow::set_surface_format`).
                if let Some(format) = *crate::window::SURFACE_FORMAT.lock().unwrap() {
                    surface.set_format(format);
                }
                if self.screenshot.is_some() && !surface.set_readable(true) {
                    warn!("can't take a screenshot: the surface can't be read back");
                }
                window.replace_surface(Some(surface));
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
            AppCustomEvent::Wake => {
                if let Ok(mut window) = WINDOW.try_get_mut() {
                    window.request_draw();
                }
                Ok(())
            }
        }
    }

    fn flow(&mut self, flow: AppFlow, event_loop: &mut AppInternalEventLoop<'_>) -> AppResult {
        match flow {
            AppFlow::Update(dt) => self.update(dt),
            AppFlow::Draw(dt) => {
                let result = self.draw(dt);
                crate::ui::native::finish_frame(event_loop);
                result
            },
            // To the app, as it is.
            AppFlow::Wait(dt) => {
                Self::redraw_if_lost();
                self.send(AppEvent::Flow(AppFlow::Wait(dt))).map(|_| ())
            }
            AppFlow::Resume(dt) => {
                let _event = diagnostics::FrameGuard::new(diagnostics::EVENT);
                self.resume(dt, event_loop)
            }
            AppFlow::Pause(dt) => {
                let _event = diagnostics::FrameGuard::new(diagnostics::EVENT);
                self.pause(dt)
            }
            AppFlow::Exit(dt) => {
                let _event = diagnostics::FrameGuard::new(diagnostics::EVENT);
                self.on_exit(dt)
            }
        }
    }

    fn event(&mut self, ev: AppEventAction) -> AppResult<Option<AppEventAction>> {
        let ev = if let Some(id) = crate::event_loop::app::source_window() {
            let Some(event) = crate::ui::native::event(id, ev) else { return Ok(None); };
            event
        } else { ev };
        if matches!(ev, AppEventAction::Window(WindowEvent::Close)) {
            request_exit();
        }
        let engine = diagnostics::FrameGuard::new(diagnostics::ENGINE);
        // Before the rest: a key remapped in the debug menu is only for it. Its shortcuts (open it, screenshot) are still sent to
        // the app.
        if DebugMenu::event(&ev) {
            if let Ok(mut window) = WINDOW.try_get_mut() {
                window.request_draw();
            }
            return Ok(None);
        }
        if matches!(ev, AppEventAction::Action(ActionEvent::DebugMenu | ActionEvent::DebugMenuStyle | ActionEvent::Screenshot))
            && let Ok(mut window) = WINDOW.try_get_mut()
        {
            window.request_draw();
        }
        if matches!(ev, AppEventAction::Window(WindowEvent::Resize(_)))
            && let Ok(mut window) = WINDOW.try_get_mut()
        {
            // Cheap: the surface only changes before the next frame, see `fit_surface`.
            window.resize_surface();
            self.last_resize = Some(Time::since_launch());
            // Redraw right away: while the window is dragged, the platform may not wake the loop for anything else.
            window.request_draw();
        }
        // Asked by the fullscreen shortcut (`F11`): the window is here. The event is still sent to the app.
        if matches!(ev, AppEventAction::Window(WindowEvent::ToggleFullScreen))
            && let Ok(mut window) = WINDOW.try_get_mut()
        {
            let fullscreen = window.is_fullscreen();
            window.set_fullscreen(!fullscreen);
        }
        // Reload all the loaded assets. The event is still sent to the app.
        if matches!(ev, AppEventAction::Action(ActionEvent::HotReload)) {
            use hexga::asset::HotReload;
            if let Err(errors) = hexga::asset::Assets.try_hot_reload() {
                for error in errors {
                    warn!("Can't reload asset: {error:?}");
                }
            }
            // The new files of translations, and how the locales write the dates. Its errors are the ones of its assets.
            let _ = hexga_locale::prelude::Locale.try_hot_reload();
        }
        // A file dragged over the window, or dropped on it: drawn right away. The platform may not wake the loop for it (on
        // Windows, the drag and drop of the shell is driven by the app the file comes from).
        if matches!(ev, AppEventAction::File(_))
            && let Ok(mut window) = WINDOW.try_get_mut()
        {
            window.request_draw();
        }
        // The cursor drawn by the engine follows the mouse, even if the app only draws on its own events.
        if matches!(ev, AppEventAction::Mouse(MouseEvent::Move(_) | MouseEvent::Focus(_)))
            && CurrentCursor.is_software()
            && let Ok(mut window) = WINDOW.try_get_mut()
        {
            window.request_draw();
        }
        // Before the app, so `Input` already sees the event when the app receives it.
        let _ = INPUT.get_mut().handle_event(&ev);
        // Before the app: done even if the app fails.
        if let AppEventAction::Profiler(export) = &ev {
            match diagnostics::export_profiler(export) {
                Ok(path) => info!("{export:?} exported to {}", path.display()),
                Err(error) => error!("failed to export {export:?}: {error}"),
            }
        }
        // The ui takes the mouse and the touches over what it drew: a click on a button isn't for the game behind it. Unless the
        // app passes the events to the ui itself.
        let ev = if self.param.event_loop.manual_ui_events {
            ev
        } else {
            let Ok(Some(ev)) = Draw.handle_event(ev) else {
                return Ok(None);
            };
            ev
        };
        drop(engine);
        let _event = diagnostics::FrameGuard::new(diagnostics::EVENT);
        let returned = self.send(AppEvent::Event(ev));
        match returned? {
            Some(AppEvent::Event(event)) => Ok(Some(event)),
            _ => Ok(None),
        }
    }

    fn update(&mut self, dt: Duration) -> AppResult {
        let _frame = diagnostics::FrameGuard::new(diagnostics::UPDATE);
        self.send(AppEvent::Flow(AppFlow::Update(dt)))?;
        Ok(())
    }

    fn draw(&mut self, dt: Duration) -> AppResult {
        if self.app.is_none() {
            return Ok(());
        }
        Profiler.separator("frame");
        let frame_begin = Time::since_launch();
        diagnostics::draw_begins();
        let engine = diagnostics::FrameGuard::new(diagnostics::ENGINE);
        self.fit_surface();
        if (self.last_resize.is_some() || self.screenshot.is_some())
            && let Ok(mut window) = WINDOW.try_get_mut()
        {
            // Keep drawing until the window is settled (or the screenshot is taken), even if the event loop only wakes up on events.
            window.request_draw();
        }
        if !Profiler.scope_fn_with(ZoneName::Borrowed("graphics/begin_frame"), |_| Self::begin_graphics_frame()) {
            return Ok(());
        }
        let capture = self.screenshot.as_mut().is_some_and(Screenshot::next_frame_is_captured);
        // A screenshot of the debug menu: after the one of the environment, which exits.
        let user_capture = !capture && DebugMenu::capture_frame();
        if (capture || user_capture) && let Ok(mut graphics) = GRAPHICS.try_get_mut() {
            graphics.capture_next_frame();
        }
        drop(engine);
        let lock_draw = self.param.gpu.lock_draw;
        let lock_window = self.param.window.lock_window;
        let result = {
            let _frame = diagnostics::FrameGuard::new(diagnostics::DRAW);
            crate::ui::begin_ui_frame();
            let event = AppEvent::Flow(AppFlow::Draw(dt));
            let send = || if lock_draw { Draw.batch(|_| self.send(event)) } else { self.send(event) };
            let result = if lock_window { CurrentWindow.batch(|_| send()) } else { send() };
            // The wireframe of the frame of the app, and the debug menu over it. Its button isn't on the screenshots of the
            // environment (the pictures of the examples).
            DebugMenu::draw(self.screenshot.is_none());
            // The popups, the tooltip, the toasts: over the frame of the app.
            crate::ui::end_ui_frame();
            result
        };
        // Over everything, at the mouse of this frame.
        if self.software_cursor.draw()
            && let Ok(mut window) = WINDOW.try_get_mut()
        {
            window.request_draw();
        }
        diagnostics::record_draw_stats(Draw.draw_stats());
        // The draw calls are sent to the gpu, and the frame is presented (it can wait for the screen).
        let end_begin = Time::since_launch();
        let screen_wait = Profiler.scope_fn_with(ZoneName::Borrowed("graphics/end_frame"), |_| Self::end_graphics_frame());
        diagnostics::record_frame_time(diagnostics::ENGINE, Time::since_launch() - end_begin - screen_wait);
        diagnostics::draw_ends();
        // The curves of the next frames: fewer segments while the frames are too long.
        if let Ok(mut graphics) = GRAPHICS.try_get_mut() {
            graphics.adapt_detail(Time::since_launch() - frame_begin - screen_wait, diagnostics::frame_budget());
        }
        if capture && let Some(screenshot) = self.screenshot.take() {
            let frame = GRAPHICS.try_get_mut().ok().and_then(|mut graphics| graphics.take_captured_frame());
            screenshot.save(frame.unwrap_or_else(|| Err(EncodeError::custom("the frame was not presented"))));
            request_exit();
        }
        let frame = if user_capture { GRAPHICS.try_get_mut().ok().and_then(|mut graphics| graphics.take_captured_frame()) } else { None };
        DebugMenu::end_frame(frame);
        // The frame is over: the presses and releases of `Input` are reset.
        INPUT.get_mut().end_frame();
        self.show_diagnostic();
        result?;
        #[cfg(not(target_arch = "wasm32"))]
        self.limit_frame_rate();
        Ok(())
    }

    /// Asks again for the frame the app is waiting for when it doesn't come: the platform can lose a request (seen on Windows,
    /// after a drop of a file, until the window was resized). Checked each time the event loop waits.
    fn redraw_if_lost() {
        let Some(since) = diagnostics::draw_requested_since() else {
            return;
        };
        let lost_after = Time::from_secs((diagnostics::frame_budget().secs() * 4.).max(0.1));
        if Time::since_launch() - since > lost_after
            && let Ok(mut window) = WINDOW.try_get_mut()
        {
            window.request_draw();
        }
    }

    /// Shows the statistics asked by the [`DiagnosticParam`] after the title of the window, when they change: once per second.
    fn show_diagnostic(&mut self) {
        if !self.param.diagnostic.is_any() {
            return;
        }
        let stats = diagnostics::last_second_stats();
        if stats == self.shown_stats {
            return;
        }
        if let (Some(stats), Ok(mut window)) = (&stats, WINDOW.try_get_mut()) {
            let mut suffix = String::new();
            let _ = self.param.diagnostic.write_stats(&mut suffix, stats);
            window.set_title_suffix(&suffix);
        }
        self.shown_stats = stats;
    }

    /// Some surface backends do not block at presentation: waits, to not draw (much) more often than the screen of the window.
    ///
    /// The frames end on a schedule, so a sleep that is too long is caught up by the next one. The schedule is slightly faster
    /// than the screen: when the presentation does block, the frames are late on it, and only the screen sets the pace.
    #[cfg(not(target_arch = "wasm32"))]
    fn limit_frame_rate(&mut self) {
        const SCHEDULE: float = 0.98;
        let now = Time::since_launch();
        let end = self.frame_end + Time::from_secs(diagnostics::frame_budget().secs() * SCHEDULE);
        if now < end {
            std::thread::sleep(std::time::Duration::from_secs_f64((end - now).secs() as f64));
            self.frame_end = end;
        } else {
            // Late: no burst of frames to catch up.
            self.frame_end = now;
        }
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
    /// Returns the time spent waiting for the screen.
    fn end_graphics_frame() -> Time {
        let Ok(mut window) = WINDOW.try_get_mut() else {
            return Time::default();
        };
        let Some(surface) = window.surface() else {
            return Time::default();
        };
        match GRAPHICS.try_get_mut() {
            Ok(mut graphics) => graphics.end_draw(surface),
            Err(_) => Time::default(),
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

        if created && let Some(size) = self.screenshot.as_ref().and_then(Screenshot::window_size) {
            window.set_size(size);
        }
        if created {
            super::native::window_created(&window);
        }
        if created || window.surface().is_none() {
            window.initialize_surface(&self.param.gpu, event_loop).expect("failed to init the surface");
        }
        drop(window);

        self.send(AppEvent::Flow(AppFlow::Resume(dt)))?;
        Ok(())
    }

    fn pause(&mut self, dt: Duration) -> AppResult {
        crate::ui::native::clear();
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

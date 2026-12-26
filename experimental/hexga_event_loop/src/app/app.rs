thread_local! {
    static SOURCE_WINDOW: std::cell::Cell<Option<crate::window::experimental::WinitWindowID>> = const { std::cell::Cell::new(None) };
}

thread_local! {
    /// The scale factor of the screen: `3` on many phones.
    static SCALE_FACTOR: std::cell::Cell<float> = const { std::cell::Cell::new(1.) };
}

pub(crate) fn scale_factor() -> float {
    SCALE_FACTOR.get()
}
pub(crate) fn set_scale_factor(scale: float) {
    SCALE_FACTOR.set(scale);
}

/// The platform window whose event is currently being dispatched.
pub fn source_window() -> Option<crate::window::experimental::WinitWindowID> {
    SOURCE_WINDOW.get()
}

pub(crate) fn with_source_window<R>(id: crate::window::experimental::WinitWindowID, f: impl FnOnce() -> R) -> R {
    struct Restore(Option<crate::window::experimental::WinitWindowID>);
    impl Drop for Restore {
        fn drop(&mut self) { SOURCE_WINDOW.set(self.0); }
    }
    let _restore = Restore(SOURCE_WINDOW.replace(Some(id)));
    f()
}

use super::*;

pub struct EventLoop<'a, Ev>
where
    Ev: AsyncEvent,
{
    lib_winit: &'a WinitEventLoopActive,
    //state: &'a mut AppState,
    //pub time : &'a mut TimeManager,
    proxy: &'a AppProxy<Ev>,
}

impl<'a, Ev> Debug for EventLoop<'a, Ev>
where
    Ev: AsyncEvent,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("EventLoop")
            .field("winit", &self.lib_winit)
            //.field("state", &self.state)
            .field("proxy", &self.proxy)
            .finish()
    }
}

impl<'a, Ev, Surface> WindowManager<Surface> for EventLoop<'a, Ev>
where
    Ev: AsyncEvent,
{
    fn create_window(&mut self, mut param: WindowParam) -> WindowResult<Window<Surface>> {
        match self.lib_winit.create_window(param.clone().into()) {
            Ok(window) => {
                let size = window.inner_size().convert();
                let pos = window.inner_position().map(|w| w.convert()).unwrap_or_default();
                // The files dropped on it: winit only sees them on desktop.
                #[cfg(target_arch = "wasm32")]
                {
                    crate::window::web_drop::listen(&window, self.proxy);
                    crate::window::web_keyboard::listen(&window, self.proxy);
                }
                set_scale_factor(window.scale_factor() as float);
                let window = Arc::new(window);
                crate::window::CurrentCursor.attach(&window);
                Ok(Window {
                    param,
                    window,
                    surface: None,
                    size,
                    pos,
                    title_suffix: String::new(),
                })
            }
            Err(_) => Err(()),
        }
    }
}

impl<'a, Ev> EventLoop<'a, Ev>
where
    Ev: AsyncEvent,
{
    /*
    pub fn dt(&self) -> Duration {
        self.state.dt
    }
    pub fn time(&self) -> Time {
        self.state.time
    }
    */
    pub fn proxy(&self) -> &'a AppProxy<Ev> {
        self.proxy
    }

    pub(crate) fn new(lib_winit: &'a WinitEventLoopActive /*, state: &'a mut AppState*/, proxy: &'a AppProxy<Ev>) -> Self {
        Self { lib_winit, /*state*/ proxy }
    }

    pub fn lib_winit_event_loop(&self) -> &'a WinitEventLoopActive {
        self.lib_winit
    }
}

/*
impl<'a, Ev> Clipboardable for EventLoop<'a, Ev>
where
    Ev: AsyncEvent,
{
    fn get_clipboard(&mut self) -> Option<String> {
        self.state.get_clipboard()
    }

    fn set_clipboard(&mut self, paste: String) -> Result<(), ()> {
        self.state.set_clipboard(paste)
    }
}
*/

impl<'a, Ev> AppSendEvent<AppEventCustom<Ev>> for EventLoop<'a, Ev>
where
    Ev: AsyncEvent,
{
    fn send_event(&self, ev: AppEventCustom<Ev>) -> ProxyResult {
        self.proxy().send_event(ev)
    }
}

#[derive(Debug)]
pub(crate) struct AppState {
    pub(crate) dt: Duration,
    /// The last update.
    pub(crate) time: Time,
    /// How late the last update was: the next one comes sooner, so that a fixed rate is kept on average.
    pub(crate) late: Duration,
    /// The last time the event loop was about to wait.
    pub(crate) waited: Time,
    /// The last event sent was [`AppFlow::Wait`]: the next one is not sent.
    pub(crate) waiting: bool,
    pub(crate) clipboard: Clipboard,
    pub(crate) key_modifiers: KeyModifiersFlags,
}

impl Clipboardable for AppState {
    fn get_clipboard(&mut self) -> Option<String> {
        self.clipboard.get_clipboard()
    }
    fn set_clipboard(&mut self, paste: String) -> Result<(), ()> {
        self.clipboard.set_clipboard(paste)
    }
}

/// The event received by a raw [`EventHandler`] run with [`AppRunRaw`].
///
/// It carries the [`EventLoop`] because some operations (like creating a window)
/// are only possible while the winit event loop is active.
///
/// `E` is the carried event, `Ev` the custom event of the [`EventLoop`] (the one its proxy can send).
#[derive(Debug)]
pub struct AppEventLoop<'a, E, Ev = ()>
where
    Ev: AsyncEvent,
{
    pub event: E,
    pub event_loop: EventLoop<'a, Ev>,
}

/// The [`AppEventLoop`] of [`AppRunRaw`](super::AppRunRaw): a platform event, with an event loop of the same custom event.
pub type AppEventLoopPlatform<'a, Ev = ()> = AppEventLoop<'a, AppEventCustom<Ev>, Ev>;

impl<'a, E, Ev> AppEventLoop<'a, E, Ev>
where
    Ev: AsyncEvent,
{
    pub fn new(event: E, event_loop: EventLoop<'a, Ev>) -> Self {
        Self { event, event_loop }
    }
}

/*
pub trait App<CustomEvent, Ctx>
where
    CustomEvent: IAppEvent,
{
    fn message(&mut self, ev: AppMessage<CustomEvent>, ctx: &mut Ctx) -> Option<AppMessage<CustomEvent>> {
        self.dispatch_message(ev, ctx)
    }
    fn dispatch_message(&mut self, ev: AppMessage<CustomEvent>, ctx: &mut Ctx) -> Option<AppMessage<CustomEvent>> {
        match ev {
            AppMessage::Event(ev) => self.event(ev, ctx).map(AppMessage::Event),
            AppMessage::Flow(flow) => {
                self.flow(flow, ctx);
                None
            }
            AppMessage::Custom(ev) => self.custom(ev, ctx).map(AppMessage::Custom),
        }
    }

    fn flow(&mut self, flow: AppFlow, ctx: &mut Ctx) {
        self.dispatch_flow(flow, ctx)
    }
    fn dispatch_flow(&mut self, flow: AppFlow, ctx: &mut Ctx) {
        match flow {
            AppFlow::Update(dt) => self.update(dt, ctx),
            AppFlow::Draw => self.draw(ctx),
            AppFlow::Resume => self.resume(ctx),
            AppFlow::Pause => self.pause(ctx),
            AppFlow::Exit => self.exit(ctx),
        }
    }

    fn event(&mut self, ev: AppEvent, ctx: &mut Ctx) -> Option<AppEvent> {
        let _ = ctx;
        Some(ev)
    }
    fn custom(&mut self, ev: CustomEvent, ctx: &mut Ctx) -> Option<CustomEvent> {
        let _ = ctx;
        Some(ev)
    }

    fn update(&mut self, dt: Duration, ctx: &mut Ctx) {
        let _ = (dt, ctx);
    }
    fn draw(&mut self, ctx: &mut Ctx) {
        let _ = ctx;
    }

    fn resume(&mut self, ctx: &mut Ctx) {
        let _ = ctx;
    }
    fn pause(&mut self, ctx: &mut Ctx) {
        let _ = ctx;
    }
    fn exit(&mut self, ctx: &mut Ctx) {
        let _ = ctx;
    }
}
*/


/*
pub struct Update
{
    dt: DeltaTime,
}
pub struct Draw
{
    coef: coef,
}

*/

/*
pub struct AppCtx<'a,'b,User=AppDefaultUserEvent, Ctx=AppDefaultCtx>
    where User: AppUserEvent
{
    ctx: &'a mut Ctx,
    event_loop: &'a mut AppLoop<'b, User>,
    app_param: &'a AppParam,
}
impl<'a,'b,User,Ctx> Deref for AppCtx<'a,'b,User,Ctx>
    where User: AppUserEvent
{
    type Target=Ctx;

    fn deref(&self) -> &Self::Target {
        self.ctx
    }
}
impl<'a,'b,User,Ctx> DerefMut for AppCtx<'a,'b,User,Ctx>
    where User: AppUserEvent
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.ctx
    }
}
*/

/*
impl<'a,'b,User,Ctx,T> HasRef<T> for AppCtx<'a,'b,User,Ctx>
    where User: AppUserEvent, Ctx: HasRef<T>
{
    fn retrive_ref(&self) -> &T {
        self.ctx.retrive_ref()
    }
}
*/
/*
impl<'a,'b,User,Ctx> AppCtx<'a,'b,User,Ctx>
    where User: AppUserEvent
{
    pub(crate) fn new(ctx: &'a mut Ctx, event_loop: &'a mut AppLoop<'b,User>, app_param: &'a AppParam) -> Self
    {
        Self { ctx, event_loop, app_param }
    }
    pub fn event_loop(&mut self) -> &mut AppLoop<'b, User> { self.event_loop }
    pub fn context(&mut self) -> &mut Ctx { self.ctx }
    pub fn app_param(&mut self) -> &AppParam { self.app_param }

    #[doc(hidden)]
    pub fn change_ctx<'c,C>(&'c mut self, new_ctx: &'c mut C) -> (AppCtx<'c,'b,User,C>, &'c mut Ctx) where 'a: 'c
    {
        (AppCtx { ctx: new_ctx, event_loop: self.event_loop, app_param: self.app_param }, self.ctx)
    }
    #[doc(hidden)]
    pub fn with_ctx<'c,C>(&'c mut self, new_ctx: &'c mut C) -> AppCtx<'c,'b,User,C> where 'a: 'c
    {
        self.change_ctx(new_ctx).0
    }
}
*/

/// Proxy to send event to the App.
pub struct AppProxy<CustomEvent>
where
    CustomEvent: AsyncEvent,
{
    lib_winit: WinitEventLoopProxy<CustomEvent>,
}
impl<CustomEvent> Debug for AppProxy<CustomEvent>
where
    CustomEvent: AsyncEvent,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "EventLoopProxy")
    }
}
impl<CustomEvent> Clone for AppProxy<CustomEvent>
where
    CustomEvent: AsyncEvent,
{
    fn clone(&self) -> Self {
        Self {
            lib_winit: self.lib_winit.clone(),
        }
    }
}

pub type ProxyResult<T = ()> = Result<T, ()>;

impl<CustomEvent> AppSendEvent<AppEventCustom<CustomEvent>> for AppProxy<CustomEvent>
where
    CustomEvent: AsyncEvent,
{
    fn send_event(&self, ev: AppEventCustom<CustomEvent>) -> ProxyResult {
        match self.lib_winit.send_event(ev) {
            Ok(_) => Ok(()),
            Err(e) => Err(()),
        }
    }
}
pub trait AppSendEvent<E> {
    fn send_event(&self, ev: E) -> ProxyResult;
}

impl<CustomEvent> AppProxy<CustomEvent>
where
    CustomEvent: AsyncEvent,
{
    pub(crate) fn new(lib_winit: WinitEventLoopProxy<CustomEvent>) -> Self {
        Self { lib_winit }
    }
    pub fn lib_winit(&self) -> &WinitEventLoopProxy<CustomEvent> {
        &self.lib_winit
    }
}

#[cfg(test)]
mod source_window_tests {
    use super::*;

    #[test]
    fn window_context_is_scoped_even_on_unwind() {
        let id = crate::window::experimental::WinitWindowID::dummy();
        assert_eq!(source_window(), None);
        with_source_window(id, || {
            assert_eq!(source_window(), Some(id));
            let result = std::panic::catch_unwind(|| {
                with_source_window(id, || panic!("test unwind"));
            });
            assert!(result.is_err());
            assert_eq!(source_window(), Some(id));
        });
        assert_eq!(source_window(), None);
    }
}

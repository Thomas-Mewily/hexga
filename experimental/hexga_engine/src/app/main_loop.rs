//! Macroquad style main loop: an `async fn` polled once per frame (see `#[hexga_engine::main]`).
use super::*;
use hexga::singleton::{SingletonOptionCell, SingletonOptionable};
use std::convert::Infallible;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

/// A frame, returned by [`AppLoop::next_frame`].
#[derive(Clone, Debug, PartialEq)]
pub struct AppFrame {
    pub dt: Dt,
    /// Events received since the previous frame.
    pub events: Vec<AppEventAction>,
}

/// The main loop of `#[hexga_engine::main]`.
///
/// Only usable inside the main future, while it is running.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct AppLoop;

impl AppLoop {
    /// Waits for the next frame. Draw calls made after it returns go to that frame.
    ///
    /// The events received while waiting are in [`AppFrame::events`].
    pub fn next_frame(&self) -> AppNextFrame {
        AppNextFrame { after: None }
    }

    /// Waits for the next event: an [`AppEvent::Event`], or an [`AppEvent::Flow`] (update, draw, resume, pause, exit).
    ///
    /// The main future runs as soon as the event is received. Only draw for an [`AppFlow::Draw`]:
    /// the other events are received outside of a frame.
    ///
    /// An [`AppEvent::Event`] is not handled by default: the engine then applies its default behavior (like the exit shortcut).
    /// Call [`AppEventHandle::mark_handled`] before the next `.await` to prevent it.
    /// The engine always applies its behavior for an [`AppEvent::Flow`].
    ///
    /// ```ignore
    /// // Waits until space is pressed.
    /// loop {
    ///     let event = AppLoop.next_event().await;
    ///     if let AppEvent::Event(AppEventAction::Key(key)) = &*event && key.code == KeyCode::Space && key.is_down() {
    ///         event.mark_handled();
    ///         break;
    ///     }
    /// }
    /// ```
    pub fn next_event(&self) -> AppNextEvent {
        AppNextEvent { _private: () }
    }
}

/// An event, returned by [`AppLoop::next_event`].
#[derive(Clone, Debug, PartialEq)]
pub struct AppEventHandle {
    event: AppEvent,
    /// Identifies the event in [`AppLoopState`], to detect a late [`AppEventHandle::set_unhandled`].
    id: u64,
}

impl AppEventHandle {
    pub fn event(&self) -> &AppEvent {
        &self.event
    }
    pub fn into_event(self) -> AppEvent {
        self.event
    }

    /// The event the engine gets back, to apply its default behavior on (like the exit shortcut).
    /// `None` if the event was handled.
    ///
    /// By default, it is the received event, unchanged. It can be replaced by another one (to transform the event).
    ///
    /// The engine always applies its behavior for an [`AppEvent::Flow`], regardless of the unhandled event.
    ///
    /// Must be called before the next `.await` of the main loop: after it, the engine already applied (or skipped) its default behavior.
    #[track_caller]
    pub fn set_unhandled(&self, unhandled: Option<AppEvent>) {
        let mut state = APP_LOOP_STATE
            .try_get_mut()
            .expect("`AppEventHandle::set_unhandled` can only be called inside the main future of `#[hexga_engine::main]`");
        assert_eq!(
            state.event_id, self.id,
            "`AppEventHandle::set_unhandled` must be called before the next `.await` of the main loop"
        );
        state.unhandled_event = unhandled;
    }
    /// Same as `.set_unhandled(None)`.
    #[track_caller]
    pub fn mark_handled(&self) {
        self.set_unhandled(None);
    }
}

impl std::ops::Deref for AppEventHandle {
    type Target = AppEvent;
    fn deref(&self) -> &Self::Target {
        &self.event
    }
}

/// Future returned by [`AppLoop::next_event`].
#[must_use = "futures do nothing unless you `.await` or poll them"]
#[derive(Debug)]
pub struct AppNextEvent {
    _private: (),
}

impl Future for AppNextEvent {
    type Output = AppEventHandle;

    fn poll(self: Pin<&mut Self>, _ctx: &mut Context<'_>) -> Poll<AppEventHandle> {
        let mut state = APP_LOOP_STATE
            .try_get_mut()
            .expect("`AppLoop.next_event()` can only be awaited inside the main future of `#[hexga_engine::main]`");
        match state.current_event.take() {
            Some(event) => Poll::Ready(AppEventHandle { event, id: state.event_id }),
            None => {
                state.waiting = AppWaiting::Event;
                Poll::Pending
            }
        }
    }
}

/// Future returned by [`AppLoop::next_frame`].
#[must_use = "futures do nothing unless you `.await` or poll them"]
#[derive(Debug)]
pub struct AppNextFrame {
    /// The draw tick when this future was first polled.
    after: Option<Tick>,
}

impl Future for AppNextFrame {
    type Output = AppFrame;

    fn poll(mut self: Pin<&mut Self>, _ctx: &mut Context<'_>) -> Poll<AppFrame> {
        let mut state = APP_LOOP_STATE
            .try_get_mut()
            .expect("`AppLoop.next_frame()` can only be awaited inside the main future of `#[hexga_engine::main]`");
        match self.after {
            None => {
                self.after = Some(state.tick_draw);
                state.waiting = AppWaiting::Frame;
                Poll::Pending
            }
            Some(after) if state.tick_draw > after => Poll::Ready(AppFrame {
                dt: state.dt,
                events: std::mem::take(&mut state.events),
            }),
            Some(_) => {
                state.waiting = AppWaiting::Frame;
                Poll::Pending
            }
        }
    }
}

/// What the main future is waiting for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum AppWaiting {
    /// Not started yet, or running.
    #[default]
    Nothing,
    Frame,
    Event,
}

#[derive(Debug, Default)]
struct AppLoopState {
    /// Time elapsed between the last two draws.
    dt: Dt,
    /// Time of the last draw, since launch.
    time_draw: Time,
    /// The global [`Tick`] of the last draw (each draw advances it). Wakes up [`AppNextFrame`] when it grows.
    tick_draw: Tick,
    /// Events for the next [`AppFrame`].
    events: Vec<AppEventAction>,

    waiting: AppWaiting,
    /// The event for [`AppNextEvent`], until it takes it.
    current_event: Option<AppEvent>,
    /// Incremented for each event given to [`AppNextEvent`].
    event_id: u64,
    /// What the engine gets back from the current event of [`AppNextEvent`] (see [`AppEventHandle::set_unhandled`]).
    unhandled_event: Option<AppEvent>,
}

/// Lent by [`AsyncApp`] to [`AppLoop`], only while the main future is polled.
///
/// Owned by the first thread that uses it (the event loop thread).
static APP_LOOP_STATE: SingletonOptionCell<AppLoopState> = SingletonOptionCell::uninit();

/// What the main future of `#[hexga_engine::main]` can return: `()` or `Result<(), E>`.
pub trait AppMainOutput {
    type Error: Debug;
    fn into_main_result(self) -> Result<(), Self::Error>;
}
impl AppMainOutput for () {
    type Error = Infallible;
    fn into_main_result(self) -> Result<(), Self::Error> {
        Ok(())
    }
}
impl<E> AppMainOutput for Result<(), E>
where
    E: Debug,
{
    type Error = E;
    fn into_main_result(self) -> Result<(), Self::Error> {
        self
    }
}

/// Runs a main future as an [`EventHandler`].
///
/// The future is polled once per frame, during the draw.
/// When it returns, the app exits.
pub struct AsyncApp<F> {
    main: Option<Pin<Box<F>>>,
    state: AppLoopState,
}

impl<F> AsyncApp<F>
where
    F: Future,
    F::Output: AppMainOutput,
{
    pub fn new(main: F) -> Self {
        Self {
            main: Some(Box::pin(main)),
            state: AppLoopState {
                time_draw: Time::since_launch(),
                tick_draw: Tick::since_launch(),
                ..Default::default()
            },
        }
    }

    /// Polls the main future, with the state lent to [`AppLoop`]. Exits when it returns.
    ///
    /// Returns whether the main future is still running.
    fn poll_main(&mut self) -> Result<bool, <F::Output as AppMainOutput>::Error> {
        let Some(main) = &mut self.main else {
            return Ok(false);
        };

        self.state.waiting = AppWaiting::Nothing;
        APP_LOOP_STATE
            .replace(Some(std::mem::take(&mut self.state)))
            .expect("the app loop state must be accessed from the event loop thread");
        let poll = main.as_mut().poll(&mut Context::from_waker(Waker::noop()));
        self.state = APP_LOOP_STATE
            .take()
            .expect("the app loop state must be accessed from the event loop thread")
            .expect("the app loop state is lent during the poll");

        match poll {
            Poll::Pending => Ok(true),
            Poll::Ready(output) => {
                self.main = None;
                request_exit();
                output.into_main_result().map(|()| false)
            }
        }
    }

    /// Gives the event to the main future, which waits for one (see [`AppLoop::next_event`]).
    ///
    /// Returns the unhandled event (see [`AppEventHandle::set_unhandled`]).
    fn give_event(&mut self, event: AppEvent) -> Result<Option<AppEvent>, <F::Output as AppMainOutput>::Error> {
        self.state.event_id += 1;
        self.state.unhandled_event = Some(event.clone());
        self.state.current_event = Some(event);
        self.poll_main()?;

        let unhandled = self.state.unhandled_event.take();
        match self.state.current_event.take() {
            // Not taken (the main future returned without awaiting it): keep it for the next frame.
            Some(AppEvent::Event(action)) => {
                self.state.events.push(action);
                Ok(None)
            }
            Some(event) => Ok(Some(event)),
            None => Ok(unhandled),
        }
    }
}

impl<F> EventHandler<AppEventCustom> for AsyncApp<F>
where
    F: Future,
    F::Output: AppMainOutput,
{
    type Error = <F::Output as AppMainOutput>::Error;

    fn handle_event(&mut self, event: AppEventCustom) -> EventResult<AppEventCustom, Self::Error> {
        if self.main.is_none() {
            return Ok(Some(event));
        }

        let is_draw = matches!(event, AppEventCustom::Flow(AppFlow::Draw(_)));
        if is_draw {
            let now = Time::since_launch();
            self.state.dt = now - self.state.time_draw;
            self.state.time_draw = now;
            self.state.tick_draw = Tick::advance();
        }

        let waiting_event = self.state.waiting == AppWaiting::Event;
        let unhandled = match event {
            AppEventCustom::Event(action) if waiting_event => self.give_event(AppEvent::Event(action))?,
            AppEventCustom::Flow(flow) if waiting_event => self.give_event(AppEvent::Flow(flow))?,
            // Kept for the next frame.
            AppEventCustom::Event(action) => {
                self.state.events.push(action);
                None
            }
            // Wakes up `AppLoop::next_frame`.
            AppEventCustom::Flow(AppFlow::Draw(_)) => {
                self.poll_main()?;
                None
            }
            event => return Ok(Some(event)),
        };

        if is_draw && self.main.is_some() {
            CurrentWindow.request_draw();
        }
        Ok(unhandled.map(|event| match event {
            AppEvent::Event(action) => AppEventCustom::Event(action),
            AppEvent::Flow(flow) => AppEventCustom::Flow(flow),
        }))
    }
}

/// Runs `main` as the app. Used by `#[hexga_engine::main]`.
///
/// `main` is called once the window and the GPU are ready.
#[doc(hidden)]
pub fn run_main<M, F>(main: M, param: impl IntoAppParam) -> AppResult
where
    M: Fn() -> F + Async,
    F: Future + 'static,
    F::Output: AppMainOutput,
{
    AsyncApp::run_with_param(move || AsyncApp::new(main()), param.into_app_param())
}

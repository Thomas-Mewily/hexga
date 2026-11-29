//! Macroquad style main loop: an `async fn` polled once per frame (see `#[hexga_engine::main]`).
use super::*;
use std::cell::RefCell;
use std::convert::Infallible;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

/// A frame, returned by [`AppLoop::next_frame`].
#[derive(Clone, Debug, PartialEq)]
pub struct AppFrame {
    pub time: AppTime,
    /// Events received since the previous frame.
    pub events: Vec<AppEvent>,
}

/// The main loop of `#[hexga_engine::main]`.
///
/// Only usable inside the main future, while it is running.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct AppLoop;

impl AppLoop {
    /// Waits for the next frame. Draw calls made after it returns go to that frame.
    pub fn next_frame(&self) -> AppNextFrame {
        AppNextFrame { after: None }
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
        APP_LOOP_STATE.with_borrow_mut(|state| {
            let state = state
                .as_mut()
                .expect("`AppLoop.next_frame()` can only be awaited inside the main future of `#[hexga_engine::main]`");
            match self.after {
                None => {
                    self.after = Some(state.time.tick_draw);
                    Poll::Pending
                }
                Some(after) if state.time.tick_draw > after => Poll::Ready(AppFrame {
                    time: state.time,
                    events: std::mem::take(&mut state.events),
                }),
                Some(_) => Poll::Pending,
            }
        })
    }
}

#[derive(Debug, Default)]
struct AppLoopState {
    time: AppTime,
    events: Vec<AppEvent>,
}

thread_local! {
    /// Lent by [`AsyncApp`] to [`AppLoop`], only while the main future is polled.
    static APP_LOOP_STATE: RefCell<Option<AppLoopState>> = const { RefCell::new(None) };
}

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
        let now = Time::since_launch();
        Self {
            main: Some(Box::pin(main)),
            state: AppLoopState {
                time: AppTime {
                    time_update: now,
                    time_draw: now,
                    ..Default::default()
                },
                events: Vec::new(),
            },
        }
    }

    fn draw(&mut self) -> Result<(), <F::Output as AppMainOutput>::Error> {
        let Some(main) = &mut self.main else {
            return Ok(());
        };

        let now = Time::since_launch();
        let time = &mut self.state.time;
        time.dt = now - time.time_draw;
        time.time_draw = now;
        time.tick_draw += 1;

        APP_LOOP_STATE.set(Some(std::mem::take(&mut self.state)));
        let poll = main.as_mut().poll(&mut Context::from_waker(Waker::noop()));
        self.state = APP_LOOP_STATE.take().expect("the app loop state is lent during the poll");

        match poll {
            Poll::Pending => {
                CurrentWindow.request_draw();
                Ok(())
            }
            Poll::Ready(output) => {
                self.main = None;
                request_exit();
                output.into_main_result()
            }
        }
    }
}

impl<F> EventHandler<AppMessage> for AsyncApp<F>
where
    F: Future,
    F::Output: AppMainOutput,
{
    type Error = <F::Output as AppMainOutput>::Error;

    fn handle_event(&mut self, message: AppMessage) -> EventResult<AppMessage, Self::Error> {
        match message {
            AppMessage::Event(event) => {
                if self.main.is_some() {
                    self.state.events.push(event);
                }
                Ok(None)
            }
            AppMessage::Flow(AppFlow::Update(_dt)) => {
                self.state.time.time_update = Time::since_launch();
                self.state.time.tick_update += 1;
                Ok(None)
            }
            AppMessage::Flow(AppFlow::Draw) => {
                self.draw()?;
                Ok(None)
            }
            message => Ok(Some(message)),
        }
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

//! The data of the main loop: a frame, and what the main future can return. The loop itself is in `hexga_engine`.
use super::*;
use hexga::time::Dt;
use hexga_event_loop::app::AppEventAction;

/// A frame, returned by `AppLoop::next_frame` in `hexga_engine`.
#[derive(Clone, Debug, PartialEq)]
pub struct AppFrame {
    pub dt: Dt,
    /// Events received since the previous frame.
    pub events: Vec<AppEventAction>,
}

/// What the main future of `#[hexga_engine::main]` can return: `()` or `Result<(), E>`.
pub trait AppMainOutput {
    type Error: Debug;
    fn into_main_result(self) -> Result<(), Self::Error>;
}
impl AppMainOutput for () {
    type Error = Never;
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

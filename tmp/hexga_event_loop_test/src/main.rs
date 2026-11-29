#![allow(unused)]
use hexga_event_loop::prelude::*;

pub struct MyApp;

impl<'a> EventHandler<EventLoopMessage<'a, AppEvent>> for MyApp {
    type Error = AppError;

    fn handle_event(&mut self, ev: EventLoopMessage<'a, AppEvent>) -> EventResult<EventLoopMessage<'a, AppEvent>, Self::Error> {
        if let AppMessage::Event(ev) = &ev.message {
            println!("{:?}", ev);
        }
        Ok(None)
    }
}

fn main() {
    MyApp::run_raw_with_param(|proxy| MyApp, Default::default());
}

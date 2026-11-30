#![allow(unused)]
use hexga_event_loop::prelude::*;

pub struct MyApp;

impl<'a> EventHandler<AppEventLoopPlatform<'a, AppEventAction>> for MyApp {
    type Error = AppError;

    fn handle_event(&mut self, ev: AppEventLoopPlatform<'a, AppEventAction>) -> EventResult<AppEventLoopPlatform<'a, AppEventAction>, Self::Error> {
        if let AppEventCustom::Event(ev) = &ev.event {
            println!("{:?}", ev);
        }
        Ok(None)
    }
}

fn main() {
    MyApp::run_raw_with_param(|proxy| MyApp, Default::default());
}

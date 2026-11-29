#![recursion_limit = "256"]
use hexga_engine::prelude::*;

pub struct MyApp;

impl MyApp {
    fn draw(&mut self) {
        //Pen.set_background_color(rgb(0.025, 0.035, 0.08));

        // RGB vertices blend into a smooth gradient across the triangle.
        let triangle = [
            Vertex::new().with_position(vec3(0.0, 0.75, 0.0)).with_color(Color::RED),
            Vertex::new().with_position(vec3(-0.9, -0.75, 0.0)).with_color(Color::GREEN),
            Vertex::new().with_position(vec3(0.9, -0.75, 0.0)).with_color(Color::BLUE),
        ];
        Pen.geometry(&triangle, &[0, 1, 2]);

        /*
        // HSL colors convert to the same render color type as RGB values.
        let mut purple = Circle::new(vec3(-0.48, -0.55, 0.0), 0.28, ToColor::to_rgba(&hsl(0.82, 0.85, 0.58))).with_segments(48);
        let mut cyan = Circle::new(vec3(0.0, -0.55, 0.0), 0.28, ToColor::to_rgba(&hsl(0.48, 0.85, 0.55))).with_segments(48);
        let mut orange = Circle::new(vec3(0.48, -0.55, 0.0), 0.28, ToColor::to_rgba(&hsl(0.12, 0.9, 0.58))).with_segments(48);
        let _ = purple.draw();
        let _ = cyan.draw();
        let _ = orange.draw();
        */
    }
}

impl EventHandler<AppMessage> for MyApp {
    type Error = AppError;

    fn handle_event(&mut self, message: AppMessage) -> EventResult<AppMessage, Self::Error> {
        match message {
            AppMessage::Event(ev) => println!("{:?}", ev),
            AppMessage::Flow(AppFlow::Draw) => self.draw(),
            _ => {}
        }
        Ok(None)
    }
}

fn main() {
    MyApp::run_with_param(|| MyApp, AppParam::default()).expect("failed to run triangle example");
}

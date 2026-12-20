use hexga_engine::event_loop::window::traits::Windowable;
use hexga_engine::prelude::*;

/// A checkerboard, with a gradient on the light squares to see the orientation of the texture.
fn checkerboard() -> Image {
    Image::from_fn([8, 8], |p: [int; 2]| {
        let [x, y] = p;
        if (x + y) % 2 == 0 {
            rgb(x as float / 7.0, y as float / 7.0, 1.0).to_rgba_u8()
        } else {
            ColorU8::BLACK
        }
    })
}

/// 8 frames of a bar scanning from left to right, like a gif.
fn scanner() -> AnimationModel<Image> {
    let frames = (0..8).map(|i: int| {
        Image::from_fn([8, 8], move |p: [int; 2]| {
            let [x, y] = p;
            if x == i { rgb(1.0, y as float / 7.0, 0.2).to_rgba_u8() } else { ColorU8::BLACK }
        })
    });
    AnimationModel::from_values(frames, Duration::from_millis(100.0))
}

/// An animation of points: the current frame is where the path is at.
fn path() -> AnimationModel<Vec2> {
    let points = [vec2(-0.9, -0.8), vec2(-0.5, -0.2), vec2(-0.1, -0.7), vec2(0.3, -0.25), vec2(0.6, -0.8), vec2(0.9, -0.3)];
    AnimationModel::from_values(points, Duration::from_millis(600.0))
}

/// A round dot: an ellipse that compensates the stretching of the viewport (`aspect` is its width / height).
fn dot(center: Vec2, radius: float, aspect: float, color: Color) -> DrawEllipse {
    DrawEllipse::new(center, vec2(radius, radius * aspect), color).with_segments(24)
}

pub struct MyApp {
    checkerboard: DrawQuad,
    /// Each frame is a textured quad: drawing the animation draws its current frame.
    scanner: Animation<AnimationModel<DrawQuad>>,
    path: Animation<AnimationModel<Vec2>>,
    split_screen: bool,
}

impl MyApp {
    /// Called once the gpu is ready, so the textures can be created here.
    fn new() -> Self {
        println!("Space: split screen, P: pause the animations, Escape: exit");
        let pixel_art = |image: &Image| TextureSampled::new(Texture::from(image), Sampler::NEAREST);
        let checkerboard_rect = Rect2::new(vec2(-0.3, 0.1), vec2(0.5, 0.8));
        let scanner_rect = Rect2::new(vec2(0.35, 0.1), vec2(0.55, 0.8));
        Self {
            checkerboard: DrawQuad::new(checkerboard_rect, Color::WHITE).with_texture(pixel_art(&checkerboard())),
            scanner: Animation::new(scanner().map_ref(|image| DrawQuad::new(scanner_rect, Color::WHITE).with_texture(pixel_art(image)))),
            path: Animation::new(path()),
            split_screen: false,
        }
    }

    fn update(&mut self, dt: Duration) {
        self.scanner.update(dt);
        self.path.update(dt);
    }

    fn draw(&mut self) {
        if Input.is_pressed(KeyCode::Space) {
            self.split_screen = !self.split_screen;
        }
        if Input.is_pressed(KeyCode::P) {
            self.scanner.player.paused = !self.scanner.player.paused;
            self.path.player.paused = !self.path.player.paused;
        }

        // Split screen: the same scene is drawn in each viewport.
        let screen = Draw.viewport();
        let viewports: Vec<Viewport> = if self.split_screen { screen.split_x(2.).collect() } else { vec![screen] };
        for viewport in viewports {
            Draw.set_viewport(viewport);
            self.draw_scene(viewport.rect.size.x / viewport.rect.size.y);
        }
        Draw.set_viewport(screen);

        self.draw_cursor(screen);

        // Keep drawing: the engine only draws when requested.
        CurrentWindow.request_draw();
    }

    fn draw_scene(&mut self, aspect: float) {
        // RGB vertices blend into a smooth gradient across the triangle.
        let triangle = [
            Vertex::new().with_position(vec3(-0.65, 0.9, 0.0)).with_color(Color::RED),
            Vertex::new().with_position(vec3(-0.95, 0.1, 0.0)).with_color(Color::GREEN),
            Vertex::new().with_position(vec3(-0.35, 0.1, 0.0)).with_color(Color::BLUE),
        ];
        Draw.geometry_indexed(&triangle, &[0, 1, 2]);

        self.checkerboard.draw();
        self.scanner.draw();

        // The path: a line between each point of the animation, and the point it is at now.
        let points: Vec<Vec2> = self.path.model.values().copied().collect();
        for pair in points.windows(2) {
            DrawLine::new(pair[0], pair[1], Color::WHITE).draw();
        }
        for &point in &points {
            dot(point, 0.015, aspect, rgb(0.6, 0.6, 0.6)).draw();
        }
        if let Some(current) = self.path.value() {
            dot(current, 0.04, aspect, Color::RED).draw();
        }
    }

    /// A dot under the mouse cursor, red while the left button is down.
    fn draw_cursor(&self, screen: Viewport) {
        if !Input.is_mouse_inside() {
            return;
        }
        let size = screen.rect.size;
        let pos = Input.mouse_pos();
        // From pixels (y down) to normalized device coordinates (y up).
        let center = vec2(pos.x / size.x * 2.0 - 1.0, 1.0 - pos.y / size.y * 2.0);
        let color = if Input.is_down(MouseButton::Left) { Color::RED } else { Color::WHITE };
        dot(center, 0.015, size.x / size.y, color).draw();
    }
}

impl EventHandler<AppEvent> for MyApp {
    type Error = AppError;

    fn handle_event(&mut self, message: AppEvent) -> EventResult<AppEvent, Self::Error> {
        match message {
            AppEvent::Flow(AppFlow::Update(dt)) => {
                self.update(dt);
                Ok(None)
            }
            AppEvent::Flow(AppFlow::Draw(_dt)) => {
                self.draw();
                Ok(None)
            }
            // Not handled: the engine applies its default behavior (like Escape to exit).
            message => Ok(Some(message)),
        }
    }
}

fn main() {
    /*
    for i in (10.degree()..=20.degree()).into_iter_step(1.degree())
    {
        println!("{}", i);
    }
    */
    MyApp::run_with_param(MyApp::new, AppParam::default()).expect("failed to run triangle example");
}

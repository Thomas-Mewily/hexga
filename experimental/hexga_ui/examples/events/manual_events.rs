//! The app passes the events to the ui itself (`AppParam::with_manual_ui_events`), instead of the engine: it chooses which
//! events the ui sees, and what to do with the ones the ui doesn't take.
//!
//! - Click outside of the ui: the click is for the game, it leaves a dot. A click on the ui is taken by it: no dot.
//! - "The ui receives the events" off: the ui doesn't react anymore, every click is for the game.
//! - "Keyboard cursor": the arrow keys move a cursor of the app, and Space clicks with it. The app makes the mouse events of
//!   the ui from the keyboard (the mouse of the system is not given to the ui then).
//!
//! Run with `cargo run -p hexga_ui --example manual_events`
use hexga_engine::event_loop::window::traits::WindowableNative;
use hexga_engine::prelude::*;
use std::convert::Infallible;

/// The dots kept: the oldest one goes away.
const MAX_DOTS: usize = 64;

struct App {
    /// The events are passed to the ui.
    ui_input: bool,
    /// The arrow keys move [`Self::cursor`], and Space clicks with it.
    keyboard_cursor: bool,
    /// The cursor moved with the keyboard, in pixels (`y` going down).
    cursor: Vec2,
    /// Where the clicks for the game were, in pixels.
    dots: Vec<Vec2>,
    /// The events taken by the ui.
    taken: usize,
    /// The events left for the game.
    left: usize,
    clicks: usize,
    sound: bool,
    window_open: bool,
}

impl App {
    fn new() -> Self {
        Self {
            ui_input: true,
            keyboard_cursor: false,
            cursor: vec2(200., 200.),
            dots: Vec::with_capacity(MAX_DOTS),
            taken: 0,
            left: 0,
            clicks: 0,
            sound: true,
            window_open: true,
        }
    }

    /// Gives an event to the ui: `None` if it took it, else the event, for the game.
    fn to_ui(&mut self, event: AppEventAction) -> Option<AppEventAction> {
        let left = if self.ui_input { Draw.handle_event(event).ok().flatten() } else { Some(event) };
        match left {
            Some(_) => self.left += 1,
            None => self.taken += 1,
        }
        left
    }

    /// A click for the game, at `pixel`.
    fn dot(&mut self, pixel: Vec2) {
        if self.dots.len() == MAX_DOTS {
            self.dots.remove(0);
        }
        self.dots.push(pixel);
    }

    /// The keyboard makes the mouse events of the ui: the arrow keys move the cursor, Space clicks.
    fn keyboard_events(&mut self) {
        let viewport = Draw.viewport().rect;
        let direction = vec2(
            Input.is_down(KeyCode::Right) as int as float - Input.is_down(KeyCode::Left) as int as float,
            Input.is_down(KeyCode::Down) as int as float - Input.is_down(KeyCode::Up) as int as float,
        );
        if direction != Vec2::ZERO {
            let speed = viewport.size.y * 0.6;
            let moved = self.cursor + direction.normalized() * speed * Draw.ui_dt();
            let max = viewport.pos + viewport.size;
            self.cursor = vec2(moved.x.clamp(viewport.pos.x, max.x), moved.y.clamp(viewport.pos.y, max.y));
            self.to_ui(AppEventAction::Mouse(MouseEvent::Move(self.cursor)));
        }
        let click = |state| AppEventAction::Mouse(MouseEvent::Click(MouseClick { button: MouseButton::Left, state, repeat: ButtonRepeat::NotRepeated }));
        if Input.is_pressed(KeyCode::Space) && self.to_ui(click(ButtonState::Down)).is_some() {
            self.dot(self.cursor);
        }
        if Input.is_released(KeyCode::Space) {
            self.to_ui(click(ButtonState::Up));
        }
    }

    fn draw(&mut self) {
        if self.keyboard_cursor {
            self.keyboard_events();
        }
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        // The game: a dot where each click for it was.
        for (i, &pixel) in self.dots.iter().enumerate() {
            let age = (self.dots.len() - i) as float / MAX_DOTS as float;
            Draw.circle().center(ui.ui_pixel_to_world(pixel)).radius(0.12).color(hsla(0.08, 1., 0.55, 1. - age).to_rgba());
        }

        {
            let mut panel = ui.ui_panel(UiVec::new(UiFloat::monitor_min(0.46), UiFloat::ZERO), UiSeparatorAxis::Y);
            panel.ui_title("The app gives the events");
            panel.ui_add(UiText::caption("Click outside of the ui: the game gets the click."));
            panel.ui_switch(&mut self.ui_input, "The ui receives the events");
            panel.ui_switch(&mut self.keyboard_cursor, "Keyboard cursor (arrows, Space)");
            panel.ui_separator();
            panel.ui_text(ui_format!("Taken by the ui: {}", self.taken));
            panel.ui_text(ui_format!("Left for the game: {}", self.left));
            panel.ui_text(ui_format!("Dots: {}", self.dots.len()));
            if panel.ui_button("Clear the dots").is_clicked() {
                self.dots.clear();
            }
            if panel.ui_button(ui_format!("Clicked {} times", self.clicks)).is_clicked() {
                self.clicks += 1;
            }
            panel.ui_checkbox(&mut self.sound, "Sound");
            if panel.ui_button(if self.window_open { "Close the window" } else { "Open the window" }).is_clicked() {
                self.window_open = !self.window_open;
            }
        }

        // Over the game: drawn last.
        let window = UiWindow::new(UiText::title("A window")).with_align(UiAlign::BOTTOM_RIGHT);
        if let Some(mut window) = ui.ui_window(&window, &mut self.window_open) {
            window.ui_text("The clicks on me are not for the game.");
            window.ui_switch(&mut self.sound, "Sound");
        }

        if self.keyboard_cursor {
            let pos = ui.ui_pixel_to_world(self.cursor);
            Draw.circle().center(pos).radius(0.1).color(Color::WHITE);
            Draw.circle().center(pos).radius(0.06).color(Color::BLACK);
        }
    }
}

impl EventHandler<AppEvent> for App {
    type Error = Infallible;

    fn handle_event(&mut self, event: AppEvent) -> EventResult<AppEvent, Self::Error> {
        match event {
            AppEvent::Flow(AppFlow::Draw(_)) => {
                self.draw();
                // Keep drawing: the engine only draws when requested.
                CurrentWindow.request_draw();
                Ok(None)
            }
            AppEvent::Event(event) => {
                // The mouse of the system is not for the ui while the keyboard moves the cursor.
                let for_ui = !(self.keyboard_cursor && matches!(event, AppEventAction::Mouse(_)));
                let event = if for_ui { self.to_ui(event) } else { Some(event) };
                // Taken by the ui: a click on a button isn't for the game.
                let Some(event) = event else {
                    return Ok(None);
                };
                if let AppEventAction::Mouse(MouseEvent::Click(click)) = &event
                    && click.button == MouseButton::Left
                    && click.state.is_down()
                    && !self.keyboard_cursor
                {
                    self.dot(Input.mouse_pos());
                }
                // Not handled: the engine applies its default behavior (like the exit shortcut).
                Ok(Some(AppEvent::Event(event)))
            }
            event => Ok(Some(event)),
        }
    }
}

fn main() -> AppResult {
    App::run_with_param(App::new, AppParam::default().with_title("hexga_ui: the app gives the events to the ui".to_string()).with_manual_ui_events(true))
}

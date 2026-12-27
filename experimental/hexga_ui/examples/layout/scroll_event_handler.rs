//! The same as the `scroll` example (a scrolled list of a million elements), but the app is a struct implementing
//! [`EventHandler`], run with [`AppRun::run_with_param`], instead of a `#[hexga_engine::main]`.
//!
//! The state of the ui (the checkboxes, the selected element...) lives in the struct, and the ui is drawn at each
//! [`AppFlow::Draw`]. The app forwards events to `Draw.handle_event`: the ui consumes input over its interactive regions,
//! and returns unhandled events for the app to process.
//!
//! - Scroll with the mouse wheel over the list, or drag its scroll bar.
//! - Click an element to select it.
//!
//! Run with `cargo run -p hexga_ui --example scroll_event_handler`
use hexga_engine::event_loop::window::traits::WindowableNative;
use hexga_engine::prelude::*;

const LEN: usize = 1_000_000;

struct ScrollApp {
    selected: Option<usize>,
    grid: bool,
    discrete: bool,
    hidden: bool,
    /// How the scroll follows its target.
    lerp: float,
    list_id: Option<UiID>,
    /// The number of elements made in the last frame.
    made: usize,
}

impl ScrollApp {
    fn new() -> Self {
        Self { selected: None, grid: false, discrete: false, hidden: false, lerp: 0.25, list_id: None, made: 0 }
    }

    fn draw(&mut self) {
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
        self.draw_settings(&mut columns);
        self.made = 0;
        if !self.hidden {
            self.draw_list(&mut columns);
        }
    }

    fn draw_settings(&mut self, ui: &mut Draw) {
        let mut scroll = self.list_id.and_then(|id| ui.ui_scroll(id)).unwrap_or_default();
        // Where the buttons want the list to go, in rows from its start.
        let mut go_to: Option<UiScrollPos> = None;

        let mut panel = ui.ui_panel(UiVec::new(UiFloat::monitor_min(0.4), UiFloat::ZERO), UiSeparatorAxis::Y);
        panel.ui_title("A million elements");
        panel.ui_add(UiText::caption(ui_format!("{} made in this frame, the others are skipped.", self.made)));
        match self.selected {
            Some(index) => panel.ui_text(ui_format!("Selected: {index}")),
            None => panel.ui_text("Click an element."),
        };
        panel.ui_add(UiText::caption(ui_format!("Scroll: element {} (+{:.2} line), going to {}", scroll.value.index, scroll.value.fract, scroll.target.index)));
        panel.ui_separator();
        panel.ui_checkbox(&mut self.grid, "Grid");
        panel.ui_checkbox(&mut self.discrete, "Discrete");
        panel.ui_checkbox(&mut self.hidden, "Hide the list");
        panel.ui_text("Smoothness");
        {
            let mut row = panel.ui_container(UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.045)), UiSeparatorAxis::X);
            for (value, name) in [(0.05, "Slow"), (0.25, "Smooth"), (1., "Instant")] {
                row.ui_radio(&mut self.lerp, value, name);
            }
        }
        panel.ui_separator();
        if panel.ui_button("To the start").is_clicked() {
            go_to = Some(UiScrollPos::ZERO);
        }
        if panel.ui_button("1000 elements forward").is_clicked() {
            go_to = Some(UiScrollPos::at(scroll.target.index.saturating_add(1000)));
        }
        if panel.ui_button("To the end").is_clicked() {
            // Past the end: the last line.
            go_to = Some(UiScrollPos::at(usize::MAX));
        }

        // The scroll of the list is kept by the drawer: set it before drawing the list.
        if let (Some(id), Some(go_to)) = (self.list_id, go_to) {
            panel.ui_set_scroll(id, *scroll.scroll_to(go_to));
        }
    }

    fn draw_list(&mut self, ui: &mut Draw) {
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        let continuity = if self.discrete { Continuity::Discrete } else { Continuity::Continuous };
        let list = if self.grid {
            UiScrollList::new(0..LEN, UiVec::new(UiFloat::monitor_min(0.13), UiFloat::monitor_min(0.07))).grid()
        } else {
            UiScrollList::new(0..LEN, UiVec::new(UiFloat::ZERO, UiFloat::monitor_min(0.05)))
        }
        .with_param(UiScrollParam::DEFAULT.with_lerp(self.lerp).with_continuity(continuity))
        // Kept in view when the window is resized, or when the list becomes a grid. Else: the element in the middle.
        .with_focus(self.selected);

        // Called only for the visible elements.
        let output = panel.ui_scroll_list(&list, |ui, index, _| {
            if self.selected == Some(index) { ui.ui_button(ui_format!("> {index} <")) } else { ui.ui_button(ui_format!("Element {index}")) }
        });
        self.made = output.value.len();
        for (index, button) in &output.value {
            if button.is_clicked() {
                self.selected = Some(*index);
            }
        }
        self.list_id = Some(output.id);
    }
}

impl EventHandler<AppEvent> for ScrollApp {
    type Error = ();

    fn handle_event(&mut self, event: AppEvent) -> EventResult<AppEvent, Self::Error> {
        let Some(event) = Draw.handle_event(event)? else {
            return Ok(None);
        };
        match event {
            AppEvent::Flow(AppFlow::Draw(_)) => {
                self.draw();
                // Keep drawing: the engine only draws when requested.
                CurrentWindow.request_draw();
                Ok(None)
            }
            // Not handled: the engine applies its default behavior (like the exit shortcut).
            event => Ok(Some(event)),
        }
    }
}

fn main() -> AppResult {
    ScrollApp::run_with_param(ScrollApp::new, AppParam::default().with_title(format!("hexga_ui: {LEN} elements, with an event handler")).with_manual_ui_events(true))
}

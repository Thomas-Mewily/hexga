//! The widgets of the ui, and a viewport.
use hexga_engine::event_loop::window::traits::*;
use hexga_engine::prelude::*;

pub struct WidgetPage {
    camera: Option<UiCamera>,
    size: float,
    name: String,
}
impl Default for WidgetPage {
    fn default() -> Self {
        Self { camera: None, size: 0.8, name: String::from("Hexga") }
    }
}

impl WidgetPage {
    /// Draws it in the space left in `ui`.
    pub fn show(&mut self, ui: &mut Draw, dt: Duration) {
        let camera = self.camera.get_or_insert(UiCamera::new().with_zoom(ui.ui_root().size.y / 12.).with_rotation(Angle::ZERO));

        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title(self.name.as_str());
        panel.ui_text(ui_format!("{:.0} FPS, {:?}", 1. / dt.secs().max(0.001), CurrentWindow.size()));
        if panel.ui_button("Fullscreen").is_clicked() {
            let fullscreen = CurrentWindow.is_fullscreen();
            CurrentWindow.set_fullscreen(!fullscreen);
        }
        panel.ui_slider(&mut self.size, 0.2..=2.);
        panel.ui_text_input(&mut self.name);

        // One finger moves it, two fingers zoom and rotate it.
        let mut world = panel.ui_viewport(UiVec::ZERO, camera);
        for (x, y) in (-6..6).flat_map(|x| (-6..6).map(move |y| (x, y))) {
            let color = if (x + y) % 2 == 0 { Color::rgba(0.012, 0.016, 0.024, 1.) } else { Color::rgba(0.02, 0.026, 0.038, 1.) };
            world.ui_fill(&Rect2::new(vec2(x as float, y as float), Vec2::ONE), color);
        }
        world.ui_fill(&Rect2::new_centered(Vec2::ZERO, Vec2::splat(self.size)), Color::ORANGE);
    }
}

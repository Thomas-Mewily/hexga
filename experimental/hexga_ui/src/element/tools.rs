//! The elements of the tools and the editors: an inspector ([`UiInspect`]), a console ([`UiConsole`]), a viewport with a
//! camera ([`UiDrawer::ui_viewport`]).
use super::*;

/// Something that draws its own editor, made of the other inputs: a checkbox for a `bool`, a number input for a number, a text
/// input for a `String`, a color button for a [`Color`]... Implement it for a struct by inspecting its fields in a
/// [`UiDrawer::ui_collapsing`] (see [`UiPalette`]).
///
/// ```ignore
/// impl UiInspect for Player {
///     fn ui_inspect<D: UiDrawer>(&mut self, ui: &mut D, name: &str) -> bool {
///         let mut open = true;
///         let Some(mut fields) = ui.ui_collapsing(name, &mut open) else { return false };
///         self.name.ui_inspect(&mut *fields, "Name") | self.life.ui_inspect(&mut *fields, "Life")
///     }
/// }
/// ui.ui_inspect(&mut player, "Player");
/// ```
pub trait UiInspect {
    /// Draws its editor, named `name`. Gives `true` when it changed.
    fn ui_inspect<D: UiDrawer>(&mut self, ui: &mut D, name: &str) -> bool;
}

impl UiInspect for bool {
    fn ui_inspect<D: UiDrawer>(&mut self, ui: &mut D, name: &str) -> bool {
        let mut row = ui.ui_property(name);
        row.ui_checkbox(self, "").value
    }
}
macro_rules! inspect_number {
    ($($t:ty: $continuity:expr),*) => {
        $(
            impl UiInspect for $t {
                fn ui_inspect<D: UiDrawer>(&mut self, ui: &mut D, name: &str) -> bool {
                    let mut row = ui.ui_property(name);
                    row.ui_set_next_size(UiVec::ZERO);
                    let input = UiNumberInput::new(*self as float).with_range(<$t>::MIN as float, <$t>::MAX as float).with_continuity($continuity);
                    let output = input.show(&mut *row).value;
                    if output.changed {
                        *self = output.value as $t;
                    }
                    output.changed
                }
            }
        )*
    };
}
inspect_number!(f32: Continuity::Continuous, f64: Continuity::Continuous, i8: Continuity::Discrete, i16: Continuity::Discrete, i32: Continuity::Discrete, i64: Continuity::Discrete, u8: Continuity::Discrete, u16: Continuity::Discrete, u32: Continuity::Discrete, u64: Continuity::Discrete, usize: Continuity::Discrete, isize: Continuity::Discrete);
impl UiInspect for String {
    fn ui_inspect<D: UiDrawer>(&mut self, ui: &mut D, name: &str) -> bool {
        let mut row = ui.ui_property(name);
        row.ui_set_next_size(UiVec::ZERO);
        UiTextInput::new().show(&mut *row, self).value.changed
    }
}
impl UiInspect for Color {
    fn ui_inspect<D: UiDrawer>(&mut self, ui: &mut D, name: &str) -> bool {
        let mut row = ui.ui_property(name);
        let output = row.ui_add(UiColorButton::new(*self).with_alpha(true));
        let changed = output.value != *self;
        *self = output.value;
        changed
    }
}
impl UiInspect for Vec2 {
    fn ui_inspect<D: UiDrawer>(&mut self, ui: &mut D, name: &str) -> bool {
        let mut row = ui.ui_property(name);
        let style = row.ui_style();
        // Half of the row, with the margins on each side of each number.
        let margin = row.ui_world(&style.margin.x) * style.margin_coef;
        let half = UiVec::new(UiFloat::value((row.ui_remaining().size.x / 2. - margin * 2.).max(0.)), UiFloat::ZERO);
        let mut changed = false;
        let mut xy = [self.x, self.y];
        for (i, value) in xy.iter_mut().enumerate() {
            row.ui_id(i).ui_set_next_size(half);
            changed |= row.ui_number(value, float::MIN..=float::MAX).value;
        }
        *self = vec2(xy[0], xy[1]);
        changed
    }
}
impl UiInspect for Date {
    fn ui_inspect<D: UiDrawer>(&mut self, ui: &mut D, name: &str) -> bool {
        let mut row = ui.ui_property(name);
        row.ui_date(self).value
    }
}
impl<T: UiInspect> UiInspect for Vec<T> {
    fn ui_inspect<D: UiDrawer>(&mut self, ui: &mut D, name: &str) -> bool {
        let open_id = ui.ui_next_id();
        let mut open = ui.with_ui(|ui| ui.memory.numbers.get(&open_id).copied()).unwrap_or(0.) > 0.5;
        let label = ui.ui_str(ui_format!("{name} ({})", self.len()));
        let mut changed = false;
        if let Some(mut items) = UiCollapsing::new(UiText::new(label)).show(ui, &mut open) {
            for (i, item) in self.iter_mut().enumerate() {
                items.ui_id(i);
                let name = items.ui_str(i);
                let name = items.with_ui(|ui| ui.get_ui_str(&name).to_string());
                changed |= item.ui_inspect(&mut *items, &name);
            }
        }
        ui.with_ui(|ui| ui.memory.numbers.insert(open_id, if open { 1. } else { 0. }));
        changed
    }
}
impl UiInspect for UiPalette {
    fn ui_inspect<D: UiDrawer>(&mut self, ui: &mut D, name: &str) -> bool {
        let open_id = ui.ui_next_id();
        let mut open = ui.with_ui(|ui| ui.memory.numbers.get(&open_id).copied()).unwrap_or(1.) > 0.5;
        let mut changed = false;
        if let Some(mut fields) = ui.ui_collapsing(name, &mut open) {
            let fields = &mut *fields;
            changed |= self.background.ui_inspect(fields, "Background");
            changed |= self.surface.ui_inspect(fields, "Surface");
            changed |= self.hot.ui_inspect(fields, "Hot");
            changed |= self.active.ui_inspect(fields, "Active");
            changed |= self.accent.ui_inspect(fields, "Accent");
            changed |= self.text.ui_inspect(fields, "Text");
            changed |= self.text_dim.ui_inspect(fields, "Text dim");
            changed |= self.border.ui_inspect(fields, "Border");
            changed |= self.on_accent.ui_inspect(fields, "On accent");
            changed |= self.danger.ui_inspect(fields, "Danger");
            changed |= self.warning.ui_inspect(fields, "Warning");
            changed |= self.success.ui_inspect(fields, "Success");
            changed |= self.info.ui_inspect(fields, "Info");
        }
        ui.with_ui(|ui| ui.memory.numbers.insert(open_id, if open { 1. } else { 0. }));
        changed
    }
}

/// A scrolling log with a filter, and a text input to type commands: the arrows up and down go through the history, and the
/// known commands starting with what is typed are suggested. Keep it from one frame to the next.
///
/// ```ignore
/// console.log("Ready");
/// if let Some(command) = console.show(ui, UiVec::ZERO) {
///     console.log(run(&command));
/// }
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiConsole {
    pub lines: Vec<String>,
    /// What is typed.
    pub input: String,
    /// The commands typed before, the last one at the end.
    pub history: Vec<String>,
    /// Only the lines with it are shown.
    pub filter: String,
    /// The known commands: suggested when they start with what is typed.
    pub commands: Vec<String>,
    /// Where it is in the history.
    history_at: Option<usize>,
    /// A line was added: scrolled to the end at the next frame.
    scroll_to_end: bool,
}
impl UiConsole {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn with_commands(self, commands: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self { commands: commands.into_iter().map(Into::into).collect(), ..self }
    }
    /// Adds a line at the end.
    pub fn log(&mut self, line: impl Into<String>) {
        self.lines.push(line.into());
        self.scroll_to_end = true;
    }

    /// Draws it in the next space of this size: gives the command typed (with `Enter`), in the frame it was.
    pub fn show<D: UiDrawer>(&mut self, ui: &mut D, size: UiVec) -> Option<String> {
        let mut panel = ui.ui_panel(size, UiSeparatorAxis::Y);
        UiTextInput::search().with_placeholder("Filter").show(&mut *panel, &mut self.filter);
        // The input at the bottom, the suggestions over it.
        panel.ui_id("input").ui_at_end();
        let input_id = panel.ui_next_id();
        if panel.ui_focus() == Some(input_id) && !self.history.is_empty() {
            let keys = panel.with_ui(|ui| std::mem::take(&mut ui.memory.keys));
            let mut kept = Vec::with_capacity(keys.len());
            for key in keys {
                // A letter is typed.
                match key.direction.filter(|_| key.text.is_none()) {
                    Some(UiDirection::Up) => {
                        let at = self.history_at.map_or(self.history.len() - 1, |at| at.saturating_sub(1));
                        self.history_at = Some(at);
                        self.input = self.history[at].clone();
                    }
                    Some(UiDirection::Down) => {
                        self.history_at = self.history_at.map(|at| at + 1).filter(|at| *at < self.history.len());
                        self.input = self.history_at.map_or_else(String::new, |at| self.history[at].clone());
                    }
                    _ => kept.push(key),
                }
            }
            panel.with_ui(|ui| ui.memory.keys = kept);
        }
        panel.ui_id("input").ui_at_end();
        let edited = UiTextInput::new().with_placeholder("Type a command").show(&mut *panel, &mut self.input).value;
        let mut typed = None;
        if edited.submitted && !self.input.trim().is_empty() {
            let command = std::mem::take(&mut self.input);
            self.history.push(command.clone());
            self.history_at = None;
            self.log(format!("> {command}"));
            typed = Some(command);
        }
        if !self.input.is_empty() {
            let suggestions: Vec<&String> = self.commands.iter().filter(|command| command.starts_with(self.input.as_str()) && **command != self.input).take(4).collect();
            if !suggestions.is_empty() {
                let height = panel.ui_style().button.size.y;
                panel.ui_at_end();
                let mut row = panel.ui_container(UiVec::new(UiFloat::ZERO, height), UiSeparatorAxis::X);
                let mut chosen = None;
                for (i, suggestion) in suggestions.iter().enumerate() {
                    row.ui_id(i);
                    if row.ui_add(UiCheckbox::new(false).with_text(suggestion.as_str()).with_look(UiToggleLook::Chip)).value.changed {
                        chosen = Some((*suggestion).clone());
                    }
                }
                drop(row);
                if let Some(chosen) = chosen {
                    self.input = chosen;
                    panel.ui_set_focus(Some(input_id));
                }
            }
        }
        // The lines, scrolled to the end when one is added.
        let area_id = panel.ui_next_id();
        if std::mem::take(&mut self.scroll_to_end) {
            panel.with_ui(|ui| ui.memory.positions.insert(area_id, vec2(0., float::MAX)));
        }
        let mut lines = panel.ui_scroll_area(UiVec::ZERO);
        let filter = self.filter.to_lowercase();
        for line in self.lines.iter().filter(|line| filter.is_empty() || str::contains(&line.to_lowercase(), filter.as_str())) {
            lines.ui_set_margin_coef(0.3).ui_text(line.as_str());
        }
        typed
    }
}

/// Where a [`UiDrawer::ui_viewport`] looks: the point of its world in its center, and how much it is zoomed in.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiCamera {
    pub pos: Vec2,
    /// `2`: twice bigger.
    pub zoom: float,
    /// How much it is turned: its world is seen turned the other way. Two fingers rotate it. `None` (by default): never rotated.
    #[cfg_attr(feature = "serde", serde(default))]
    pub rotation: Option<Angle>,
}
impl Default for UiCamera {
    fn default() -> Self {
        Self::new()
    }
}
impl UiCamera {
    pub const fn new() -> Self {
        Self { pos: Vec2::ZERO, zoom: 1., rotation: None }
    }
    pub const fn with_pos(self, pos: Vec2) -> Self {
        Self { pos, ..self }
    }
    pub const fn with_zoom(self, zoom: float) -> Self {
        Self { zoom, ..self }
    }
    /// Turned by `rotation`: two fingers can then rotate it.
    pub const fn with_rotation(self, rotation: Angle) -> Self {
        Self { rotation: Some(rotation), ..self }
    }

    /// From a vector around the camera to one of its world.
    fn to_world(self, around: Vec2) -> Vec2 {
        rotated(around, self.rotation.unwrap_or(Angle::ZERO)) / self.zoom
    }
}

/// `vector` turned by `angle`, from `x` to `y`.
fn rotated(vector: Vec2, angle: Angle) -> Vec2 {
    let (cos, sin) = angle.cos_sin();
    vec2(vector.x * cos - vector.y * sin, vector.x * sin + vector.y * cos)
}

/// See [`UiDrawer::ui_viewport`].
pub(crate) fn viewport<'a, D: UiDrawer>(ui: &'a mut D, size: UiVec, camera: &mut UiCamera) -> UiScope<'a, D> {
    let alloc = ui.ui_alloc(size);
    viewport_in(ui, &alloc, camera).1
}

/// The same in `alloc`, with what the view did with the input.
pub(crate) fn viewport_in<'a, D: UiDrawer>(ui: &'a mut D, alloc: &UiAlloc, camera: &mut UiCamera) -> (UiInteraction, UiScope<'a, D>) {
    let (id, rect) = (alloc.id, alloc.rect);
    let y_up = ui.ui_current().y_up;
    let interaction = ui.ui_interact(alloc, UiSense { zoom: true, ..UiSense::COVER.with_pan(UiFingerAxes::Both) });
    ui.ui_cursor_drag(&interaction);
    let input = ui.ui_input();
    let to_world = |ui: &D, pixel: Vec2| ui.ui_pixel_to_world(pixel);
    camera.zoom = camera.zoom.max(0.0001);
    // Dragged: the world follows the cursor.
    if interaction.is_down() && input.delta != Vec2::ZERO {
        let delta = to_world(ui, input.delta) - to_world(ui, Vec2::ZERO);
        camera.pos -= camera.to_world(delta);
    }
    // The wheel zooms at the cursor.
    if ui.with_ui(|ui| ui.memory.scroll_hot == Some(id))
        && input.wheel.y != 0.
        && let Some(cursor) = input.cursor
    {
        let cursor = to_world(ui, cursor) - rect.center();
        let under = camera.pos + camera.to_world(cursor);
        camera.zoom = (camera.zoom * (1.15 as float).powf(input.wheel.y)).clamp(0.01, 100.);
        camera.pos = under - camera.to_world(cursor);
    }
    // What is under the fingers stays under them.
    if let Some(gesture) = ui.ui_gesture(id) {
        let at = gesture.pos - rect.center();
        let under = camera.pos + camera.to_world(at - gesture.scroll);
        camera.zoom = (camera.zoom * gesture.zoom.y).clamp(0.01, 100.);
        if let Some(rotation) = &mut camera.rotation {
            // The camera turns the other way. The gesture is the one seen on the screen.
            *rotation += if y_up { -gesture.rotate } else { gesture.rotate };
        }
        camera.pos = under - camera.to_world(at);
    }
    if alloc.is_visible() {
        let mut clip = ui.ui_clip(alloc.clip);
        clip.ui_paint(|theme, ui, style| theme.panel(ui, style, rect));
    }
    // A point `p` of its world is at `center + (p - camera) * zoom` in the world around it, turned the other way than the camera.
    let center = rect.center();
    let mut transform = Mat4::IDENTITY;
    let turn = -camera.rotation.unwrap_or(Angle::ZERO);
    let (x, y, pos) = (rotated(vec2(camera.zoom, 0.), turn), rotated(vec2(0., camera.zoom), turn), center - rotated(camera.pos * camera.zoom, turn));
    (transform[0][0], transform[0][1]) = (x.x, x.y);
    (transform[1][0], transform[1][1]) = (y.x, y.y);
    (transform[3][0], transform[3][1]) = (pos.x, pos.y);
    let matrix = ui.matrix() * transform;
    ui.push_matrix(matrix);
    let inner = Rect2::new(camera.pos - rect.size / camera.zoom / 2., rect.size / camera.zoom);
    let container = UiContainer::new(id.child_hint(UiID::hash_hint("world")), inner, UiAxis::Y, y_up, alloc.clip);
    let scope = ui.ui_push_container(container).with_on_end(|ui: &mut D| {
        ui.pop_matrix();
    });
    (interaction, scope)
}

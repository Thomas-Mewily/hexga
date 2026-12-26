use super::*;

/// The line of the name of an icon, for its height: a capital letter about half of it.
const ICON_TEXT: float = 0.85;

/// A button of any device: a key of the keyboard (where it is, or what it types), a button of the mouse, or of a gamepad.
/// Shown by a [`UiInputIcon`], changed by a [`UiKeyBinding`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum UiInputButton {
    /// A key, where it is on the keyboard ([`KeyCode`]).
    Key(KeyCode),
    /// A key, as what the layout of the keyboard types ([`Key`]).
    Logical(Key),
    Mouse(MouseButton),
    #[cfg(feature = "gamepad")]
    Gamepad(GamepadButton),
}
impl From<KeyCode> for UiInputButton {
    fn from(code: KeyCode) -> Self {
        Self::Key(code)
    }
}
impl From<Key> for UiInputButton {
    fn from(key: Key) -> Self {
        Self::Logical(key)
    }
}
impl From<MouseButton> for UiInputButton {
    fn from(button: MouseButton) -> Self {
        Self::Mouse(button)
    }
}
#[cfg(feature = "gamepad")]
impl From<GamepadButton> for UiInputButton {
    fn from(button: GamepadButton) -> Self {
        Self::Gamepad(button)
    }
}
impl UiInputButton {
    /// Its short name, written on its icon: `Esc`, `Ctrl`, `A`, `LMB`, `RT`...
    pub fn name(&self) -> std::borrow::Cow<'static, str> {
        use std::borrow::Cow;
        match self {
            Self::Key(code) => Cow::Borrowed(match code {
                KeyCode::Escape => "Esc",
                KeyCode::ControlLeft | KeyCode::ControlRight => "Ctrl",
                KeyCode::ShiftLeft | KeyCode::ShiftRight => "Shift",
                KeyCode::AltLeft | KeyCode::AltRight => "Alt",
                KeyCode::SuperLeft | KeyCode::SuperRight => "Super",
                KeyCode::Enter | KeyCode::NumpadEnter => "Enter",
                KeyCode::Backspace => "Back",
                KeyCode::Space => "Space",
                KeyCode::Tab => "Tab",
                KeyCode::Up => "Up",
                KeyCode::Down => "Down",
                KeyCode::Left => "Left",
                KeyCode::Right => "Right",
                code => return Cow::Owned(Self::short(format!("{code:?}"))),
            }),
            Self::Logical(Key::Text(text)) => Cow::Owned(text.to_uppercase()),
            Self::Logical(Key::Named(named)) => Cow::Owned(Self::short(format!("{named:?}"))),
            Self::Logical(key) => Cow::Owned(format!("{key:?}")),
            Self::Mouse(button) => Cow::Borrowed(match button {
                MouseButton::Left => "LMB",
                MouseButton::Right => "RMB",
                MouseButton::Middle => "MMB",
                MouseButton::Back => "M4",
                MouseButton::Forward => "M5",
                MouseButton::Other(_) => "Mouse",
            }),
            #[cfg(feature = "gamepad")]
            Self::Gamepad(button) => Cow::Borrowed(match button {
                GamepadButton::South => "A",
                GamepadButton::East => "B",
                GamepadButton::North => "Y",
                GamepadButton::West => "X",
                GamepadButton::C => "C",
                GamepadButton::Z => "Z",
                GamepadButton::LeftTrigger => "LB",
                GamepadButton::LeftTrigger2 => "LT",
                GamepadButton::RightTrigger => "RB",
                GamepadButton::RightTrigger2 => "RT",
                GamepadButton::Select => "Select",
                GamepadButton::Start => "Start",
                GamepadButton::Mode => "Home",
                GamepadButton::LeftThumb => "LS",
                GamepadButton::RightThumb => "RS",
                GamepadButton::DPadUp => "^",
                GamepadButton::DPadDown => "v",
                GamepadButton::DPadLeft => "<",
                GamepadButton::DPadRight => ">",
                _ => "?",
            }),
        }
    }
    /// `KeyA` is `A`, `Digit1` is `1`, `NumpadAdd` is `Num Add`.
    fn short(name: String) -> String {
        if let Some(rest) = name.strip_prefix("Key").or(name.strip_prefix("Digit")) {
            return rest.to_string();
        }
        if let Some(rest) = name.strip_prefix("Numpad") {
            return format!("Num {rest}");
        }
        name
    }
    /// Its own color: the face buttons of a gamepad (green A, red B, blue X, yellow Y).
    pub fn color(&self) -> Option<Color> {
        match self {
            #[cfg(feature = "gamepad")]
            Self::Gamepad(GamepadButton::South) => Some(Color::rgba(0.25, 0.65, 0.3, 1.)),
            #[cfg(feature = "gamepad")]
            Self::Gamepad(GamepadButton::East) => Some(Color::rgba(0.8, 0.25, 0.25, 1.)),
            #[cfg(feature = "gamepad")]
            Self::Gamepad(GamepadButton::West) => Some(Color::rgba(0.25, 0.45, 0.85, 1.)),
            #[cfg(feature = "gamepad")]
            Self::Gamepad(GamepadButton::North) => Some(Color::rgba(0.85, 0.7, 0.2, 1.)),
            _ => None,
        }
    }
    /// Drawn round: the buttons of a gamepad (but its triggers).
    pub fn is_round(&self) -> bool {
        match self {
            #[cfg(feature = "gamepad")]
            Self::Gamepad(button) => !matches!(button, GamepadButton::LeftTrigger | GamepadButton::LeftTrigger2 | GamepadButton::RightTrigger | GamepadButton::RightTrigger2 | GamepadButton::Select | GamepadButton::Start),
            _ => false,
        }
    }
}

/// The icon of a button to press ([`UiInputButton`]): a key with its name, a button of a mouse, or of a gamepad in its color.
/// With a text after it ([`Self::with_text`]): an input prompt (`[E] Open`). [`Self::prompt`] chooses the button of the device
/// used last.
///
/// ```ignore
/// ui.ui_add(UiInputIcon::new(KeyCode::Escape).with_text("Back"));
/// // The key on a keyboard, the button on a gamepad.
/// let device = ui.ui_device();
/// ui.ui_add(UiInputIcon::prompt(device, KeyCode::E, GamepadButton::West).with_text("Open"));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct UiInputIcon {
    pub button: UiInputButton,
    /// Shown pressed.
    pub pressed: bool,
    /// After the icon: what it does.
    pub text: UiStrID,
}
impl UiInputIcon {
    pub fn new(button: impl Into<UiInputButton>) -> Self {
        Self { button: button.into(), pressed: false, text: UiStrID::EMPTY }
    }
    /// The button of the device used last: `gamepad` after a gamepad, else `keyboard` (a key or a button of the mouse).
    #[cfg(feature = "gamepad")]
    pub fn prompt(device: UiDevice, keyboard: impl Into<UiInputButton>, gamepad: GamepadButton) -> Self {
        if device == UiDevice::Gamepad { Self::new(gamepad) } else { Self::new(keyboard) }
    }
    pub fn with_pressed(self, pressed: bool) -> Self {
        Self { pressed, ..self }
    }
    pub fn with_text(self, text: impl Into<UiStrID>) -> Self {
        Self { text: text.into(), ..self }
    }
}
impl<D: UiDrawer> Drawable<D> for UiInputIcon {
    type Output = UiOutput<UiInteraction>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let size = self.ui_size(ui);
        let alloc = ui.ui_alloc(size);
        let interaction = ui.ui_interact(&alloc, UiSense::BLOCK);
        if alloc.is_visible() {
            let style = ui.ui_style();
            let y_up = ui.ui_current().y_up;
            let height = alloc.rect.size.y;
            let name = self.button.name();
            let width = (ui.text_size(&name, height * ICON_TEXT).x + height * 0.5).max(height);
            let icon = Rect2::new(alloc.rect.pos, vec2(width, height));
            let mut look = interaction.look;
            look.active |= self.pressed;
            let mut clip = ui.ui_clip(alloc.clip);
            paint_input_icon(&mut *clip, &look, &self.button, icon, y_up);
            if self.text != UiStrID::EMPTY {
                let body = clip.ui_world(&style.text.body);
                let gap = clip.ui_world(&style.toggle.gap);
                let text = clip.ui_str(&self.text);
                clip.with_ui_str(text, |clip, text| {
                    let pos = vec2(icon.pos.x + width + gap, text_top(&*clip, icon.center().y, body, y_up));
                    clip.ui_paint(|theme, ui, style| theme.text(ui, style, &look, UiTextKind::Body, text, pos, body));
                });
            }
        }
        UiOutput::new(interaction, alloc.id, alloc.rect)
    }
}
impl<D: UiDrawer> UiElement<D> for UiInputIcon {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        let style = ui.ui_style();
        let height = ui.ui_world(&style.button.size.y);
        let name = self.button.name();
        let mut width = (ui.text_size(&name, height * ICON_TEXT).x + height * 0.5).max(height);
        if self.text != UiStrID::EMPTY {
            let text = ui.ui_str(&self.text);
            let body = ui.ui_world(&style.text.body);
            width += ui.ui_world(&style.toggle.gap) + ui.with_ui_str(text, |ui, text| ui.text_size(text, body).x);
        }
        UiFloat::value_vec(vec2(width, height))
    }
}

/// Paints the icon of `button` in `rect`: its shape ([`UiTheme::input_icon`]) and its name.
pub(crate) fn paint_input_icon<D: UiDrawer>(ui: &mut D, look: &UiLook, button: &UiInputButton, rect: Rect2, y_up: bool) {
    let name = button.name();
    let round = button.is_round();
    let rect = if round { Rect2::new(rect.pos, Vec2::splat(rect.size.y)) } else { rect };
    // Smaller when the name is wider than the icon (`Select` on a small button).
    let size = rect.size.y * ICON_TEXT;
    let width = ui.text_size(&name, size).x;
    let size = if width > rect.size.x * 0.9 { size * rect.size.x * 0.9 / width } else { size };
    let width = ui.text_size(&name, size).x;
    let pos = vec2(rect.center().x - width / 2., text_top(&*ui, rect.center().y, size, y_up));
    // A pixel font can't be smaller than its pixels: without its name when it still doesn't fit.
    let fits = width <= rect.size.x * 1.1;
    let color = button.color();
    ui.ui_paint(|theme, ui, style| {
        let mut shown = *look;
        shown.hover = shown.hover.max(if look.active { 1. } else { 0. });
        theme.input_icon(ui, style, &shown, rect, round, color);
        let text = if color.is_some() { style.color.on_accent } else { style.color.text };
        if fits {
            DrawWith::new(text, DrawTextUpright::new(&name, pos, size)).draw_in(ui);
        }
    });
}

/// `N` points of an arc of an ellipse, from the angle `start` to `end` in turns (`0` is the right, `0.25` the bottom).
fn arc<const N: usize>(center: Vec2, radius: Vec2, start: float, end: float) -> [Vec2; N] {
    std::array::from_fn(|i| center + (start + (end - start) * i as float / (N - 1) as float).turn().to_vec2(1.) * radius)
}

/// A drawing of a device ([`UiGamepad`], [`UiMouse`]), in its widths from its top left corner, `y` going down.
#[derive(Clone, Copy)]
struct DeviceFrame {
    body: Rect2,
    /// What is left on each side of it, for its labels.
    side: float,
    /// Its height, for its width.
    ratio: float,
    y_up: bool,
}
impl DeviceFrame {
    /// In the middle of `rect`, `ratio` times as high as wide, at most `max_width` wide.
    fn new(rect: Rect2, ratio: float, max_width: float, y_up: bool) -> Self {
        let width = max_width.min(rect.size.y / ratio).max(0.0001);
        let size = vec2(width, width * ratio);
        Self { body: Rect2::new(rect.center() - size / 2., size), side: (rect.size.x - width) / 2., ratio, y_up }
    }
    fn at(&self, p: Vec2) -> Vec2 {
        to_corner(self.body, self.y_up, vec2(p.x, p.y / self.ratio))
    }
    fn shape(&self, center: Vec2, radius: Vec2) -> Rect2 {
        Rect2::from_corners(self.at(center - radius), self.at(center + radius))
    }
    /// The name of a button in its middle, smaller if it is too wide.
    fn name<D: UiDrawer>(&self, ui: &mut D, button: impl Into<UiInputButton>, center: Vec2, radius: Vec2, color: Color) {
        let name = button.into().name();
        let size = radius.y * 1.5 * self.body.size.x;
        let width = ui.text_size(&name, size).x;
        let size = size * (radius.x * 1.7 * self.body.size.x / width.max(0.0001)).min(1.);
        let width = ui.text_size(&name, size).x;
        let middle = self.at(center);
        let pos = vec2(middle.x - width / 2., text_top(&*ui, middle.y, size, self.y_up));
        DrawWith::new(color, DrawTextUpright::new(&name, pos, size)).draw_in(ui);
    }
    /// A horizontal, a vertical or a 45° line, on the grid of the pixels: else it is one or two pixels thick, from where it falls.
    fn line<D: UiDrawer>(&self, ui: &mut D, from: Vec2, to: Vec2, thickness: float, color: Color) {
        let (from, to) = (ui.ui_world_to_pixel(self.at(from)), ui.ui_world_to_pixel(self.at(to)));
        let thickness = (ui.ui_world_to_pixel(vec2(thickness, 0.)).x - ui.ui_world_to_pixel(Vec2::ZERO).x).abs().round().max(1.);
        let snap = |x: float| (x - thickness / 2.).round();
        if (from.x - to.x).abs() > 0.5 && (from.y - to.y).abs() > 0.5 {
            // As thick on each row of pixels, its sides between two pixels at the middle of the row.
            let (from, to) = (vec2(snap(from.x), snap(from.y)), vec2(snap(to.x), snap(to.y)));
            let shift = vec2((to.x - from.x) / (to.y - from.y) / 2., 0.);
            let side = vec2(thickness, 0.);
            let points = [from - shift, from - shift + side, to - shift + side, to - shift].map(|p| ui.ui_pixel_to_world(p));
            ui.fill_polygon(&points, color);
            return;
        }
        let min = vec2(snap(from.x.min(to.x)), snap(from.y.min(to.y)));
        let max = vec2(snap(from.x.max(to.x)) + thickness, snap(from.y.max(to.y)) + thickness);
        let (a, b) = (ui.ui_pixel_to_world(min), ui.ui_pixel_to_world(max));
        let rect = Rect2::from_corners(vec2(a.x.min(b.x), a.y.min(b.y)), vec2(a.x.max(b.x), a.y.max(b.y)));
        DrawWith::new(color, rect).draw_in(ui);
    }
    /// The labels of the buttons in a column on each side, each with a line to its button. `anchors`: where the line starts, where
    /// it turns to go straight to the label, and the label. The labels are smaller when they are too close to each other or too long:
    /// gives the size of their text.
    fn labels<D: UiDrawer, const N: usize>(&self, ui: &mut D, look: &UiLook, anchors: [(Vec2, Vec2, Option<&str>); N]) -> float {
        let caption = ui.ui_style().text.caption;
        let width = self.body.size.x;
        let is_right = |from: Vec2| from.x > 0.5;
        let mut text_size = ui.ui_world(&caption);
        for (i, (from, turn, label)) in anchors.iter().enumerate() {
            if let Some(label) = label {
                // After the line, and the gap between it and the text.
                let room = (self.side - width * 0.1 - text_size * 0.3).max(0.);
                let long = ui.text_size(label, text_size).x;
                if long > room {
                    text_size *= room / long;
                }
            }
            for (other_from, other_turn, other_label) in &anchors[..i] {
                if label.is_some() && other_label.is_some() && is_right(*from) == is_right(*other_from) {
                    text_size = text_size.min((turn.y - other_turn.y).abs() * width / 1.1);
                }
            }
        }
        for (from, turn, label) in anchors {
            let Some(label) = label else { continue };
            let right = is_right(from);
            let side = vec2(if right { 1.1 } else { -0.1 }, turn.y);
            let end = self.at(side);
            let gap = text_size * 0.3;
            let x = if right { end.x + gap } else { end.x - gap - ui.text_size(label, text_size).x };
            let pos = vec2(x, text_top(&*ui, end.y, text_size, self.y_up));
            ui.ui_paint(|theme, ui, style| {
                let thickness = ui.ui_world(&style.line) * 0.5;
                if from.y != turn.y {
                    self.line(ui, from, turn, thickness, style.color.text_dim);
                }
                self.line(ui, turn, side, thickness, style.color.text_dim);
                theme.text(ui, style, look, UiTextKind::Caption, label, pos, text_size);
            });
        }
        text_size
    }
    /// The labels of 3 buttons side by side, above the device, each with a vertical line to its button: the one in the middle over
    /// the two others, which stay on their side of its line.
    fn labels_above<D: UiDrawer>(&self, ui: &mut D, look: &UiLook, text_size: float, anchors: [(Vec2, Option<&str>); 3]) {
        let unit = text_size / self.body.size.x;
        let middle = self.at(anchors[1].0).x;
        for (i, (from, label)) in anchors.into_iter().enumerate() {
            let Some(label) = label else { continue };
            let line = vec2(from.x, if i == 1 { -1.35 * unit } else { -0.15 * unit });
            let center = self.at(line - vec2(0., 0.55 * unit));
            let width = ui.text_size(label, text_size).x;
            let gap = text_size * 0.3;
            let x = center.x - width / 2.;
            let x = match i {
                0 => x.min(middle - gap - width),
                1 => x,
                _ => x.max(middle + gap),
            };
            let pos = vec2(x, text_top(&*ui, center.y, text_size, self.y_up));
            ui.ui_paint(|theme, ui, style| {
                let thickness = ui.ui_world(&style.line) * 0.5;
                self.line(ui, from, line, thickness, style.color.text_dim);
                theme.text(ui, style, look, UiTextKind::Caption, label, pos, text_size);
            });
        }
    }
}

/// The body of a drawn device, seen on a panel.
fn device_color(style: &UiStyle) -> Color {
    style.color.surface.lerp(style.color.text_dim, 0.2)
}

/// A field that waits for the next key or button of the mouse pressed, to change a control in the settings. Clicked, it waits;
/// `Escape` cancels. Gives the new button.
///
/// ```ignore
/// if let Some(button) = ui.ui_add(UiKeyBinding::new(jump.clone())).value {
///     jump = button;
/// }
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct UiKeyBinding {
    pub button: UiInputButton,
}
impl UiKeyBinding {
    pub fn new(button: impl Into<UiInputButton>) -> Self {
        Self { button: button.into() }
    }
}
impl<D: UiDrawer> Drawable<D> for UiKeyBinding {
    /// The new button, in the frame it was pressed.
    type Output = UiOutput<Option<UiInputButton>>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let size = self.ui_size(ui);
        let alloc = ui.ui_alloc(size);
        let (id, rect) = (alloc.id, alloc.rect);
        let interaction = ui.ui_interact(&alloc, UiSense::FIELD);
        // Waiting since the click that focused it.
        let waiting_id = id.child_hint(UiID::hash_hint("waiting"));
        let was_waiting = ui.with_ui(|ui| ui.memory.numbers.get(&waiting_id).copied()).is_some();
        let input = ui.ui_input();
        let mut chosen = None;
        if interaction.focused && was_waiting {
            let keys = ui.with_ui(|ui| std::mem::take(&mut ui.memory.keys));
            if let Some(key) = keys.into_iter().find(|key| !matches!(key.code, KeyCode::Unknow(_))) {
                chosen = Some(UiInputButton::Key(key.code));
            } else if input.pressed && !interaction.pressed {
                chosen = Some(UiInputButton::Mouse(MouseButton::Left));
            } else if input.secondary_pressed {
                chosen = Some(UiInputButton::Mouse(MouseButton::Right));
            }
        }
        let waiting = interaction.focused && chosen.is_none() && (was_waiting || interaction.clicked);
        ui.with_ui(|ui| {
            if waiting {
                ui.memory.numbers.insert(waiting_id, 1.);
            } else {
                ui.memory.numbers.remove(&waiting_id);
                if chosen.is_some() {
                    ui.memory.unfocus();
                }
            }
        });
        if alloc.is_visible() {
            let look = interaction.look;
            let y_up = ui.ui_current().y_up;
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|theme, ui, style| theme.field(ui, style, &look, rect, waiting));
            let field_style = clip.ui_style();
            let padding = clip.ui_world(&field_style.field.padding);
            if waiting {
                let size = clip.ui_world(&field_style.text.body);
                let pos = vec2(rect.pos.x + padding.x, text_top(&*clip, rect.center().y, size, y_up));
                clip.ui_paint(|theme, ui, style| theme.hint_text(ui, style, &look, "Press a key...", pos, size));
            } else {
                let shown = chosen.as_ref().unwrap_or(&self.button);
                let height = rect.size.y - padding.y * 2.;
                let name = shown.name();
                let width = (clip.text_size(&name, height * ICON_TEXT).x + height * 0.5).max(height);
                paint_input_icon(&mut *clip, &look, shown, Rect2::new(vec2(rect.pos.x + padding.x, rect.pos.y + padding.y), vec2(width, height)), y_up);
            }
        }
        UiOutput::new(chosen, id, rect)
    }
}
impl<D: UiDrawer> UiElement<D> for UiKeyBinding {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        let style = ui.ui_style();
        UiVec::new(UiFloat::value(ui.ui_world(&style.popup.width)), style.field.size.y)
    }
}

/// A gamepad, drawn with its buttons pressed and its sticks: to show the controls, or to choose a button (it gives the button
/// clicked). A text can be written next to each button, and its battery shown.
///
/// The ui doesn't read the gamepads: give their state (ex: from the `Input` of `hexga_engine`).
///
/// ```ignore
/// let pad = UiGamepad::new().with_pressed(&[GamepadButton::South]).with_sticks(left, right).with_battery(Some(0.8));
/// let pad = pad.with_labels(&[(GamepadButton::South, "Jump"), (GamepadButton::West, "Attack")]);
/// if let Some(button) = ui.ui_add(pad).value {
///     rebind(button);
/// }
/// ```
#[cfg(feature = "gamepad")]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiGamepad<'a> {
    pub pressed: &'a [GamepadButton],
    pub left_stick: Vec2,
    pub right_stick: Vec2,
    /// What each button does, written next to it.
    pub labels: &'a [(GamepadButton, &'a str)],
    /// From `0` (empty) to `1` (full).
    pub battery: Option<float>,
    /// `None`: as wide as the container, at the ratio of a gamepad.
    pub size: Option<UiVec>,
}
#[cfg(feature = "gamepad")]
impl<'a> UiGamepad<'a> {
    pub const fn new() -> Self {
        Self { pressed: &[], left_stick: Vec2::ZERO, right_stick: Vec2::ZERO, labels: &[], battery: None, size: None }
    }
    pub const fn with_pressed(self, pressed: &'a [GamepadButton]) -> Self {
        Self { pressed, ..self }
    }
    /// The sticks, from `-1` to `1` on each axis (`y` going up).
    pub const fn with_sticks(self, left: Vec2, right: Vec2) -> Self {
        Self { left_stick: left, right_stick: right, ..self }
    }
    pub const fn with_labels(self, labels: &'a [(GamepadButton, &'a str)]) -> Self {
        Self { labels, ..self }
    }
    pub const fn with_battery(self, battery: Option<float>) -> Self {
        Self { battery, ..self }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }
}
#[cfg(feature = "gamepad")]
impl<D: UiDrawer> Drawable<D> for UiGamepad<'_> {
    /// The button clicked.
    type Output = UiOutput<Option<GamepadButton>>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let size = self.ui_size(ui);
        let alloc = ui.ui_alloc(size);
        let (id, rect) = (alloc.id, alloc.rect);
        let y_up = ui.ui_current().y_up;
        // In the middle, the labels on its sides, and the ones of the menu above it, in two rows.
        let label_of = |button: GamepadButton| self.labels.iter().find(|(b, _)| *b == button).map(|(_, label)| *label);
        let is_menu = |button: GamepadButton| matches!(button, GamepadButton::Select | GamepadButton::Mode | GamepadButton::Start);
        let caption = ui.ui_style().text.caption;
        let above = if self.labels.iter().any(|(button, _)| is_menu(*button)) { ui.ui_world(&caption) * 2.5 } else { 0. };
        let pad = Rect2::new(if y_up { rect.pos } else { rect.pos + vec2(0., above) }, vec2(rect.size.x, rect.size.y - above));
        let frame = DeviceFrame::new(pad, 0.699, rect.size.x * if self.labels.is_empty() { 1. } else { 0.6 }, y_up);
        let (dpad, face) = (vec2(0.345, 0.441), vec2(0.792, 0.294));
        let (trigger, bumper, stick, menu, round) = (vec2(0.112, 0.032), vec2(0.136, 0.028), Vec2::splat(0.087), vec2(0.032, 0.014), Vec2::splat(0.057));
        // Each button: its center, its half size, and how high the line to its label leaves the pad: not through another button
        // (the ones of the menu go up).
        let buttons: [(GamepadButton, Vec2, Vec2, float); 17] = [
            (GamepadButton::LeftTrigger2, vec2(0.205, 0.032), trigger, 0.032),
            (GamepadButton::RightTrigger2, vec2(0.795, 0.032), trigger, 0.032),
            (GamepadButton::LeftTrigger, vec2(0.205, 0.098), bumper, 0.098),
            (GamepadButton::RightTrigger, vec2(0.795, 0.098), bumper, 0.098),
            (GamepadButton::Mode, vec2(0.5, 0.206), Vec2::splat(0.032), 0.),
            (GamepadButton::Select, vec2(0.436, 0.278), menu, 0.),
            (GamepadButton::Start, vec2(0.564, 0.278), menu, 0.),
            (GamepadButton::LeftThumb, vec2(0.182, 0.267), stick, 0.267),
            (GamepadButton::RightThumb, vec2(0.587, 0.441), stick, 0.578),
            (GamepadButton::DPadUp, dpad - vec2(0., 0.074), vec2(0.038, 0.04), 0.373),
            (GamepadButton::DPadLeft, dpad - vec2(0.074, 0.), vec2(0.04, 0.038), 0.441),
            (GamepadButton::DPadDown, dpad + vec2(0., 0.074), vec2(0.038, 0.04), 0.509),
            (GamepadButton::DPadRight, dpad + vec2(0.074, 0.), vec2(0.04, 0.038), 0.578),
            (GamepadButton::North, face - vec2(0., 0.087), round, 0.206),
            (GamepadButton::East, face + vec2(0.087, 0.), round, 0.294),
            (GamepadButton::South, face + vec2(0., 0.087), round, 0.381),
            (GamepadButton::West, face - vec2(0.087, 0.), round, 0.468),
        ];
        let mut clicked = None;
        let mut looks = [UiLook::default(); 17];
        for (i, (button, center, radius, _)) in buttons.iter().enumerate() {
            let part = frame.shape(*center, *radius);
            let part_alloc = UiAlloc { id: id.child(i as u32), outer: part, rect: part, clip: ui.ui_clip_of(part, alloc.clip), align: None };
            let interaction = ui.ui_interact(&part_alloc, UiSense::BLOCK);
            if interaction.is_clicked() {
                clicked = Some(*button);
            }
            looks[i] = interaction.look;
            looks[i].active |= self.pressed.contains(button);
        }
        if alloc.is_visible() {
            let look = ui.ui_look(&alloc);
            let mut clip = ui.ui_clip(alloc.clip);
            let color = |style: &UiStyle, look: &UiLook, base: Color| if look.active { style.color.accent } else { base.lerp(style.color.text, 0.2 * look.hover) };
            clip.ui_paint(|_, ui, style| {
                let base = device_color(style);
                // The triggers go on behind the bumpers, and the bumpers behind the body, with a gap between them.
                let gap = 0.009 * frame.body.size.x;
                for (i, (_, center, radius, _)) in buttons.into_iter().enumerate().take(4) {
                    let is_right = center.x > 0.5;
                    // As the left one: rounder outside, like the shoulder of the body.
                    let center = if is_right { vec2(1. - center.x, center.y) } else { center };
                    let (outer, below) = if i < 2 { (0.068, 0.057) } else { (0.087, 0.085) };
                    let (min, max, inner) = (center - radius, center + radius + vec2(0., below), 0.031);
                    let mut shape = [max; 18];
                    shape[..8].copy_from_slice(&arc::<8>(min + Vec2::splat(outer), Vec2::splat(outer), 0.5, 0.75));
                    shape[8..16].copy_from_slice(&arc::<8>(vec2(max.x - inner, min.y + inner), Vec2::splat(inner), 0.75, 1.));
                    shape[17].x = min.x;
                    let shape = shape.map(|p| frame.at(if is_right { vec2(1. - p.x, p.y) } else { p }));
                    ui.stroke_path(&shape, true, gap, 1., style.color.background);
                    ui.fill_polygon(&shape, color(style, &looks[i], base.lerp(style.color.background, 0.3)));
                }
                // The outline of a side: around the shoulder, then straight to the end of the grip, and around it. The body is what
                // is above `split`, and the grips are below.
                let (shoulder, shoulder_radius, end, end_radius, split) = (vec2(0.231, 0.335), 0.208, vec2(0.061, 0.64), 0.059, 0.589);
                let along: Vec2 = end - shoulder;
                let tau = std::f32::consts::TAU as float;
                // Where the straight parts touch the two circles.
                let (direction, side) = (along.y.atan2(along.x) / tau, ((shoulder_radius - end_radius) / along.length()).acos() / tau);
                let at_split = |angle: float| {
                    let normal = angle.turn().to_vec2(1.);
                    let (from, to) = (shoulder + normal * shoulder_radius, end + normal * end_radius);
                    vec2(from.x + (to.x - from.x) * (split - from.y) / (to.y - from.y), split)
                };
                let (outside, inside) = (direction + side, direction - side);
                let mirror = |p: Vec2| vec2(1. - p.x, p.y);
                let mut left = [at_split(outside); 17];
                left[..16].copy_from_slice(&arc::<16>(shoulder, Vec2::splat(shoulder_radius), 0.75, outside));
                // A corner a bit round, from `from` to `to`.
                let round_corner = |from: Vec2, corner: Vec2, to: Vec2, t: float| from.lerp(corner, t).lerp(corner.lerp(to, t), t);
                // The top is straight, lower in the middle, with a short slope between two round corners.
                let (hill, low) = (vec2(0.33, shoulder.y - shoulder_radius), shoulder.y - shoulder_radius + 0.027);
                let valley = vec2(0.408, low);
                let slope: Vec2 = valley - hill;
                let slope = slope * (0.03 / slope.length());
                let top: [Vec2; 15] = std::array::from_fn(|i| match i {
                    0..7 => round_corner(hill - vec2(0.03, 0.), hill, hill + slope, i as float / 6.),
                    7..14 => round_corner(valley - slope, valley, valley + vec2(0.03, 0.), (i - 7) as float / 6.),
                    _ => vec2(0.5, low),
                });
                let outline: [Vec2; 64] = std::array::from_fn(|i| {
                    frame.at(match i {
                        0..17 => left[i],
                        17..34 => mirror(left[33 - i]),
                        34..49 => mirror(top[i - 34]),
                        _ => top[63 - i],
                    })
                });
                let mut grip = [at_split(outside); 18];
                grip[1..17].copy_from_slice(&arc::<16>(end, Vec2::splat(end_radius), outside, inside));
                grip[17] = at_split(inside);
                ui.stroke_path(&outline, true, gap, 1., style.color.background);
                // It isn't convex: the sides, what is between them under the top, and the slices from there to the top.
                ui.fill_polygon(&[vec2(shoulder.x, low), vec2(1. - shoulder.x, low), vec2(1. - shoulder.x, split), vec2(shoulder.x, split)].map(|p| frame.at(p)), base);
                let mut side = [vec2(shoulder.x, split); 18];
                side[..17].copy_from_slice(&left);
                // The corner between the bottom and a grip is a bit round.
                let (corner, curve) = (grip[17], 0.035);
                let along_grip: Vec2 = grip[16] - corner;
                let (from, to) = (corner + vec2(curve, 0.), corner + along_grip * (curve / along_grip.length()));
                let bottom: [Vec2; 13] = std::array::from_fn(|i| {
                    let t = i as float / 12.;
                    round_corner(from, corner, to, t)
                });
                for flip in [false, true] {
                    let at = |p: Vec2| frame.at(if flip { mirror(p) } else { p });
                    ui.fill_polygon(&side.map(at), base);
                    ui.fill_polygon(&grip.map(at), base);
                    for slice in bottom.windows(2) {
                        ui.fill_polygon(&[corner, slice[0], slice[1]].map(at), base);
                    }
                    let mut from = left[0];
                    for to in top {
                        ui.fill_polygon(&[from, to, vec2(to.x, low), vec2(from.x, low)].map(at), base);
                        from = to;
                    }
                }
            });
            clip.ui_paint(|_, ui, style| {
                // The middle of the d-pad.
                for radius in [vec2(0.049, 0.038), vec2(0.038, 0.049)] {
                    DrawWith::new(style.color.background, frame.shape(dpad, radius)).draw_in(ui);
                }
                for ((button, center, radius, _), look) in buttons.into_iter().zip(&looks) {
                    let part = color(style, look, style.color.background);
                    let text = if look.active { style.color.on_accent } else { style.color.text };
                    match button {
                        // Drawn behind the body.
                        GamepadButton::LeftTrigger | GamepadButton::LeftTrigger2 | GamepadButton::RightTrigger | GamepadButton::RightTrigger2 => frame.name(ui, button, center, radius, text),
                        // A stick moved in its hole (`y` going up).
                        GamepadButton::LeftThumb | GamepadButton::RightThumb => {
                            let value = if button == GamepadButton::LeftThumb { self.left_stick } else { self.right_stick };
                            let (moved, cap) = (center + vec2(value.x, -value.y) * 0.021, radius * 0.72);
                            DrawWith::new(style.color.background, RoundedRect::pill(frame.shape(center, radius))).draw_in(ui);
                            DrawWith::new(color(style, look, device_color(style).lerp(style.color.background, 0.5)), RoundedRect::pill(frame.shape(moved, cap))).draw_in(ui);
                            frame.name(ui, button, moved, cap * 0.65, text);
                        }
                        GamepadButton::DPadUp | GamepadButton::DPadDown | GamepadButton::DPadLeft | GamepadButton::DPadRight => DrawWith::new(part, RoundedRect::new(frame.shape(center, radius), 0.01 * frame.body.size.x)).draw_in(ui),
                        _ => {
                            DrawWith::new(part, RoundedRect::pill(frame.shape(center, radius))).draw_in(ui);
                            // The face buttons: their letter in their color. The others are too small for their name.
                            if let Some(letter) = UiInputButton::Gamepad(button).color() {
                                frame.name(ui, button, center, radius * 0.95, if look.active { text } else { letter.lerp(style.color.text, 0.25) });
                            }
                        }
                    }
                }
                if let Some(battery) = self.battery {
                    let level = battery.clamp(0., 1.);
                    let (center, radius) = (vec2(0.5, 0.343), vec2(0.038, 0.011));
                    let color = if level < 0.2 { Color::rgba(0.85, 0.25, 0.2, 1.) } else { style.color.accent };
                    DrawWith::new(style.color.background, frame.shape(center, radius)).draw_in(ui);
                    DrawWith::new(color, frame.shape(center - vec2(radius.x * (1. - level), 0.), vec2(radius.x * level, radius.y))).draw_in(ui);
                }
            });
            // To the middle of a button, or to the edge of the ones with a name.
            let text_size = frame.labels(&mut *clip, &look, buttons.map(|(button, center, radius, line)| {
                let outside = if center.x > 0.5 { 1. } else { -1. };
                let from = match button {
                    GamepadButton::DPadUp | GamepadButton::DPadDown | GamepadButton::DPadLeft => vec2(center.x, line),
                    GamepadButton::DPadRight => center,
                    // The same for a trigger and its bumper, after their round corner.
                    GamepadButton::LeftTrigger | GamepadButton::LeftTrigger2 | GamepadButton::RightTrigger | GamepadButton::RightTrigger2 => vec2(center.x + (trigger.x - 0.035) * outside, line),
                    GamepadButton::West | GamepadButton::RightThumb => center + vec2(0., radius.y),
                    _ => vec2(center.x + radius.x * outside, line),
                };
                (from, vec2(from.x, line), label_of(button).filter(|_| !is_menu(button)))
            }));
            // As large as the other ones.
            frame.labels_above(&mut *clip, &look, text_size, [GamepadButton::Select, GamepadButton::Mode, GamepadButton::Start].map(|button| {
                let center = buttons.iter().find(|(b, ..)| *b == button).map_or(Vec2::ZERO, |(_, center, ..)| *center);
                (center, label_of(button))
            }));
        }
        UiOutput::new(clicked, id, rect)
    }
}
#[cfg(feature = "gamepad")]
impl<D: UiDrawer> UiElement<D> for UiGamepad<'_> {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        self.size.unwrap_or_else(|| ui.ui_style().plot.size)
    }
}

/// A mouse, drawn with its buttons pressed: to show the controls, or to choose a button (it gives the button clicked). A text
/// can be written next to each button.
///
/// ```ignore
/// ui.ui_add(UiMouse::new().with_labels(&[(MouseButton::Left, "Shoot"), (MouseButton::Right, "Aim")]));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiMouse<'a> {
    pub pressed: &'a [MouseButton],
    /// What each button does, written next to it.
    pub labels: &'a [(MouseButton, &'a str)],
    /// `None`: the height of a [`UiPlotStyle`].
    pub size: Option<UiVec>,
}
impl<'a> UiMouse<'a> {
    pub const fn new() -> Self {
        Self { pressed: &[], labels: &[], size: None }
    }
    pub const fn with_pressed(self, pressed: &'a [MouseButton]) -> Self {
        Self { pressed, ..self }
    }
    pub const fn with_labels(self, labels: &'a [(MouseButton, &'a str)]) -> Self {
        Self { labels, ..self }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }
}
impl<D: UiDrawer> Drawable<D> for UiMouse<'_> {
    /// The button clicked.
    type Output = UiOutput<Option<MouseButton>>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let size = self.ui_size(ui);
        let alloc = ui.ui_alloc(size);
        let (id, rect) = (alloc.id, alloc.rect);
        let y_up = ui.ui_current().y_up;
        let frame = DeviceFrame::new(rect, 1.6, float::INFINITY, y_up);
        // Half of the gap between the parts, and where the buttons end.
        let (gap, split) = (0.02, 0.72);
        let (button, side, wheel) = (vec2(0.25 - gap / 2., split / 2.), vec2(0.055, 0.12), vec2(0.08, 0.18));
        // Each button: its center, its half size, and where the line to its label turns.
        let parts = [
            (MouseButton::Left, vec2(button.x, button.y), button, button),
            (MouseButton::Forward, vec2(0.1, 0.905), side, vec2(0.1, 0.905)),
            (MouseButton::Back, vec2(0.1, 1.17), side, vec2(0.1, 1.17)),
            (MouseButton::Right, vec2(1. - button.x, button.y), button, vec2(1. - button.x, button.y)),
            // At 45°, to go under the label of the right button.
            (MouseButton::Middle, vec2(0.501, 0.42), wheel, vec2(0.501 + 0.22, 0.42 + 0.22)),
        ];
        let mut clicked = None;
        let mut looks = [UiLook::default(); 5];
        for (i, (button, center, radius, _)) in parts.iter().enumerate() {
            let part = frame.shape(*center, *radius);
            let part_alloc = UiAlloc { id: id.child(i as u32), outer: part, rect: part, clip: ui.ui_clip_of(part, alloc.clip), align: None };
            let interaction = ui.ui_interact(&part_alloc, UiSense::BLOCK);
            if interaction.is_clicked() {
                clicked = Some(*button);
            }
            looks[i] = interaction.look;
            looks[i].active |= self.pressed.contains(button);
        }
        if alloc.is_visible() {
            let look = ui.ui_look(&alloc);
            let mut clip = ui.ui_clip(alloc.clip);
            let color = |style: &UiStyle, look: &UiLook, base: Color| if look.active { style.color.accent } else { base.lerp(style.color.text, 0.2 * look.hover) };
            clip.ui_paint(|_, ui, style| {
                let base = device_color(style);
                // The two buttons, round on their outer corner, and the rest of the body, round at the bottom.
                let mut shape = [Vec2::ZERO; 19];
                shape[..16].copy_from_slice(&arc::<16>(vec2(0.5 - gap, 0.5), vec2(0.5 - gap, 0.5), 0.5, 0.75));
                shape[16..].copy_from_slice(&[vec2(0.5 - gap, split), vec2(0., split), vec2(0., 0.5)]);
                ui.fill_polygon(&shape.map(|p| frame.at(p)), color(style, &looks[0], base));
                ui.fill_polygon(&shape.map(|p| frame.at(vec2(1. - p.x, p.y))), color(style, &looks[3], base));
                let mut shape = [Vec2::ZERO; 34];
                shape[..2].copy_from_slice(&[vec2(0., split + gap * 2.), vec2(1., split + gap * 2.)]);
                shape[2..18].copy_from_slice(&arc::<16>(vec2(0.5, 1.1), Vec2::splat(0.5), 0., 0.25));
                shape[18..].copy_from_slice(&arc::<16>(vec2(0.5, 1.1), Vec2::splat(0.5), 0.25, 0.5));
                ui.fill_polygon(&shape.map(|p| frame.at(p)), base);
            });
            clip.ui_paint(|_, ui, style| {
                // On the body: the wheel, and the buttons on the side.
                for (i, radius) in [(1, side), (2, side), (4, wheel)] {
                    DrawWith::new(color(style, &looks[i], style.color.background), RoundedRect::pill(frame.shape(parts[i].1, radius))).draw_in(ui);
                }
            });
            let label_of = |button| self.labels.iter().find(|(b, _)| *b == button).map(|(_, label)| *label);
            frame.labels(&mut *clip, &look, parts.map(|(button, center, _, turn)| (center, turn, label_of(button))));
        }
        UiOutput::new(clicked, id, rect)
    }
}
impl<D: UiDrawer> UiElement<D> for UiMouse<'_> {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        self.size.unwrap_or_else(|| UiVec::new(UiFloat::ZERO, ui.ui_style().plot.size.y))
    }
}

/// The keys of a [`UiVirtualKeyboard`], in [`UiKeyboardAllowFlags`]: all of them but [`Self::Emoji`] by default. Backspace and
/// Enter are always there.
///
/// ```ignore
/// // A code: only the digits.
/// ui.ui_add(UiVirtualKeyboard::new().with_allow(UiKeyboardAllow::Number));
/// // A name: the letters, with their capitals and their accents, and the space bar.
/// ui.ui_add(UiVirtualKeyboard::new().with_allow(UiKeyboardAllow::Letter | UiKeyboardAllow::Shift | UiKeyboardAllow::Accent | UiKeyboardAllow::Space));
/// ```
#[bit_index(default = !Self::Emoji)]
#[repr(u8)]
#[serde(rename_all = "snake_case")]
pub enum UiKeyboardAllow {
    /// The row of the digits, on top: `1234567890`.
    Number,
    /// The letters, in the order of the [`UiKeyboardLayout`].
    Letter,
    /// The key Shift: the next letter is a capital one (also with an accent).
    Shift,
    /// A page of punctuation and of symbols: `.,;:!?'"-_()[]{}<>@#+*/=%&$€\|`.
    Punctuation,
    /// A page of letters with an accent: `éèêëàâäæçñùûü...`.
    Accent,
    /// A page of emojis, typed as they are. Not by default: the font of Hexga has no emojis, its keys would show its fallback
    /// char. For a font that has them.
    Emoji,
    /// The space bar.
    Space,
}

/// The order of the letters of a [`UiVirtualKeyboard`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
pub enum UiKeyboardLayout {
    /// The one of the user, from the language and the region of the system ([`UiDrawer::ui_keyboard_layout`]): AZERTY in
    /// France, QWERTZ in Germany... QWERTY when the drawer doesn't know them.
    #[default]
    System,
    /// `qwertyuiop`: English, and most of the languages.
    Qwerty,
    /// `azertyuiop`: France and Belgium.
    Azerty,
    /// `qwertzuiop`: Germany, Austria, Switzerland, and Central Europe.
    Qwertz,
}
impl UiKeyboardLayout {
    /// The layout used where `locale` is spoken: a tag with a language and a region, like `fr-FR`, `de-CH`, or `fr_BE.UTF-8`
    /// (the variable `LANG`). The region comes first: French in Switzerland is QWERTZ, in Canada QWERTY. [`Self::Qwerty`] when
    /// it doesn't know it.
    pub fn from_locale(locale: &str) -> Self {
        let mut parts = locale.split(['-', '_', '.', '@']);
        let language = parts.next().unwrap_or_default();
        // After the language: maybe a script (`Latn`), then the region in 2 letters (`CH`).
        let region = parts.find(|part| part.len() == 2).unwrap_or_default();
        let is = |part: &str, names: &[&str]| names.iter().any(|name| part.eq_ignore_ascii_case(name));
        if is(region, &["CH", "LI", "LU"]) {
            Self::Qwertz
        } else if is(region, &["FR", "BE", "MC"]) {
            Self::Azerty
        } else if is(region, &["CA"]) {
            Self::Qwerty
        } else if is(language, &["fr", "br"]) {
            Self::Azerty
        } else if is(language, &["de", "cs", "sk", "hu", "sl", "hr", "bs", "sr", "sq", "lb", "rm"]) {
            Self::Qwertz
        } else {
            Self::Qwerty
        }
    }
    /// The 3 rows of letters. [`Self::System`] is QWERTY here: the keyboard asks the drawer what it is.
    pub const fn letters(self) -> [&'static str; 3] {
        match self {
            Self::System | Self::Qwerty => ["qwertyuiop", "asdfghjkl", "zxcvbnm"],
            Self::Azerty => ["azertyuiop", "qsdfghjklm", "wxcvbn"],
            Self::Qwertz => ["qwertzuiop", "asdfghjkl", "yxcvbnm"],
        }
    }
}

/// The keys shown in the 3 rows of letters of a [`UiVirtualKeyboard`]: one page at a time, a key of the last row shows another
/// one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum KeyboardPage {
    Letters,
    Punctuation,
    Accents,
    Emojis,
}
impl KeyboardPage {
    const ALL: [Self; 4] = [Self::Letters, Self::Punctuation, Self::Accents, Self::Emojis];

    fn is_allowed(self, allow: UiKeyboardAllowFlags) -> bool {
        match self {
            Self::Letters => allow.is_letter(),
            Self::Punctuation => allow.is_punctuation(),
            Self::Accents => allow.is_accent(),
            Self::Emojis => allow.is_emoji(),
        }
    }
    /// The one saved at `index`, else the first one allowed. `None`: no page, only the digits and the last row.
    fn saved(index: Option<float>, allow: UiKeyboardAllowFlags) -> Option<Self> {
        let saved = index.and_then(|index| Self::ALL.get(index as usize).copied());
        saved.filter(|page| page.is_allowed(allow)).or_else(|| Self::ALL.into_iter().find(|page| page.is_allowed(allow)))
    }
    fn rows(self, layout: UiKeyboardLayout) -> [&'static str; 3] {
        match self {
            Self::Letters => layout.letters(),
            Self::Punctuation => [".,;:!?'\"-_", "()[]{}<>@#", "+*/=%&$€\\|"],
            Self::Accents => ["éèêëàâäæçñ", "ùûüúôöóœøå", "îïíìòõãÿß"],
            Self::Emojis => ["😀😂😍😎😢😡👍👎👏🙏", "\u{2764}🔥⭐🎉✅❌💯🤔😴🤖", "🐱🐶🍕🍺⚽🎮🚀🌈\u{2600}🌙"],
        }
    }
    /// On the key that shows it.
    const fn label(self) -> &'static str {
        match self {
            Self::Letters => "abc",
            Self::Punctuation => "?!#",
            Self::Accents => "àé",
            Self::Emojis => ":)",
        }
    }
    /// Shift changes its keys: they have capitals.
    const fn has_case(self) -> bool {
        matches!(self, Self::Letters | Self::Accents)
    }
}

/// What a key of a [`UiVirtualKeyboard`] does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum KeyboardKey {
    Char(char),
    Shift,
    Page(KeyboardPage),
    Space,
    Backspace,
    Enter,
}
impl KeyboardKey {
    /// The char it types: its capital with Shift (if it is only one char: `ß` stays `ß`).
    fn char(self, shift: bool) -> Option<char> {
        let Self::Char(c) = self else { return None };
        let mut upper = c.to_uppercase();
        Some(match (shift, upper.next(), upper.next()) {
            (true, Some(upper), None) => upper,
            _ => c,
        })
    }
}

/// A frame of a [`UiVirtualKeyboard`]: its keys are drawn one by one.
struct KeyboardFrame {
    id: UiID,
    clip: Rect2i,
    shift: bool,
    /// Chosen by a click on a key of a page: shown at the next frame.
    next_page: Option<KeyboardPage>,
    typed: Option<UiKeyPress>,
    /// The number of the next key: its id.
    count: u32,
}
impl KeyboardFrame {
    /// A row of keys that type `chars`, centered, as wide as the keys of a row of 10.
    fn chars<D: UiDrawer>(&mut self, ui: &mut D, row: Rect2, chars: &str) {
        let count = chars.chars().count();
        let width = row.size.x / (count as float).max(10.);
        let offset = (row.size.x - width * count as float) / 2.;
        for (i, c) in chars.chars().enumerate() {
            self.key(ui, Rect2::new(vec2(row.pos.x + offset + width * i as float, row.pos.y), vec2(width, row.size.y)), KeyboardKey::Char(c));
        }
    }
    fn key<D: UiDrawer>(&mut self, ui: &mut D, rect: Rect2, key: KeyboardKey) {
        let text_size = rect.size.y.abs() * 0.7;
        let rect = rect.crop_margin_intersect(Vec2::splat(rect.size.y.abs() * 0.05));
        let alloc = UiAlloc { id: self.id.child(self.count), outer: rect, rect, clip: ui.ui_clip_of(rect, self.clip), align: None };
        self.count += 1;
        let interaction = ui.ui_interact(&alloc, UiSense::KEY);
        let mut buffer = [0; 4];
        let text: &str = match key.char(self.shift) {
            Some(c) => c.encode_utf8(&mut buffer),
            None => match key {
                KeyboardKey::Page(page) => page.label(),
                KeyboardKey::Shift => "Shift",
                KeyboardKey::Space => "Space",
                KeyboardKey::Backspace => "Back",
                _ => "Enter",
            },
        };
        if interaction.is_clicked() {
            let press = match key {
                KeyboardKey::Char(_) => Some(UiKeyPress::text(text)),
                KeyboardKey::Space => Some(UiKeyPress::text(" ")),
                KeyboardKey::Backspace => Some(UiKeyPress::key(KeyCode::Backspace)),
                KeyboardKey::Enter => Some(UiKeyPress::key(KeyCode::Enter)),
                KeyboardKey::Shift => {
                    self.shift = !self.shift;
                    None
                }
                KeyboardKey::Page(page) => {
                    self.next_page = Some(page);
                    None
                }
            };
            if let Some(press) = press {
                // Shift is for the next letter only.
                if matches!(key, KeyboardKey::Char(_)) {
                    self.shift = false;
                }
                ui.with_ui(|ui| ui.memory.type_key(press.clone()));
                self.typed = Some(press);
            }
        }
        if alloc.is_visible() {
            let mut look = interaction.look;
            look.active |= key == KeyboardKey::Shift && self.shift;
            let y_up = ui.ui_current().y_up;
            let width = ui.text_size(text, text_size).x;
            let pos = vec2(rect.center().x - width / 2., text_top(&*ui, rect.center().y, text_size, y_up));
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|theme, ui, style| {
                theme.button(ui, style, &look, rect);
                theme.text(ui, style, &look, UiTextKind::Body, text, pos, text_size);
            });
        }
    }
}

/// A keyboard on the screen, to type with the mouse, a finger or a gamepad. Its keys type in the text input focused last (they
/// don't take the focus), and are given back.
///
/// Its keys are the ones of its [`UiKeyboardAllowFlags`]: the digits, the letters, Shift, the space bar, and the keys that show
/// the pages of punctuation and of accents instead of the letters by default (and of emojis, if allowed). Its letters are in
/// the order of its [`UiKeyboardLayout`]: the one of the system by default.
///
/// ```ignore
/// ui.ui_text_input(&mut name);
/// ui.ui_add(UiVirtualKeyboard::new());
/// // A code, with the digits only.
/// ui.ui_add(UiVirtualKeyboard::new().with_allow(UiKeyboardAllow::Number));
/// ui.ui_add(UiVirtualKeyboard::new().with_layout(UiKeyboardLayout::Azerty));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiVirtualKeyboard {
    /// `None`: all the width, and a row of keys as high as a button.
    pub size: Option<UiVec>,
    pub allow: UiKeyboardAllowFlags,
    pub layout: UiKeyboardLayout,
}
impl UiVirtualKeyboard {
    pub const fn new() -> Self {
        Self { size: None, allow: UiKeyboardAllowFlags::DEFAULT, layout: UiKeyboardLayout::System }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }
    /// Only these keys: `UiVirtualKeyboard::new().with_allow(UiKeyboardAllow::Number | UiKeyboardAllow::Punctuation)`.
    pub fn with_allow(self, allow: impl Into<UiKeyboardAllowFlags>) -> Self {
        Self { allow: allow.into(), ..self }
    }
    pub const fn with_layout(self, layout: UiKeyboardLayout) -> Self {
        Self { layout, ..self }
    }
    /// The digits, the 3 rows of a page, and the last row.
    fn rows(&self) -> usize {
        let pages = KeyboardPage::ALL.into_iter().any(|page| page.is_allowed(self.allow));
        self.allow.is_number() as usize + if pages { 3 } else { 0 } + 1
    }
}
impl<D: UiDrawer> Drawable<D> for UiVirtualKeyboard {
    /// The key typed in this frame.
    type Output = UiOutput<Option<UiKeyPress>>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let size = self.ui_size(ui);
        let alloc = ui.ui_alloc(size);
        let (id, rect) = (alloc.id, alloc.rect);
        let y_up = ui.ui_current().y_up;
        let layout = match self.layout {
            UiKeyboardLayout::System => ui.ui_keyboard_layout(),
            layout => layout,
        };
        let (shift_id, page_id) = (id.child_hint(UiID::hash_hint("shift")), id.child_hint(UiID::hash_hint("page")));
        let (shift, page) = ui.with_ui(|ui| (ui.memory.numbers.get(&shift_id).copied(), ui.memory.numbers.get(&page_id).copied()));
        let page = KeyboardPage::saved(page, self.allow);
        let shift = self.allow.is_shift() && shift.is_some_and(|shift| shift > 0.5);
        let mut frame = KeyboardFrame { id, clip: alloc.clip, shift, next_page: None, typed: None, count: 0 };

        let rows = self.rows();
        let height = rect.size.y / rows as float;
        let row_rect = |row: usize| {
            let y = if y_up { rect.pos.y + rect.size.y - (row + 1) as float * height } else { rect.pos.y + row as float * height };
            Rect2::new(vec2(rect.pos.x, y), vec2(rect.size.x, height))
        };
        let mut row = 0;
        if self.allow.is_number() {
            frame.chars(ui, row_rect(row), "1234567890");
            row += 1;
        }
        if let Some(page) = page {
            for chars in page.rows(layout) {
                frame.chars(ui, row_rect(row), chars);
                row += 1;
            }
        }
        // The last row: Shift, the keys of the other pages, the space bar (what is left), Backspace and Enter, in the width of
        // 10 keys.
        let shift_key = (self.allow.is_shift() && page.is_some_and(KeyboardPage::has_case)).then_some((KeyboardKey::Shift, 1.25));
        let pages = KeyboardPage::ALL.map(|other| (other.is_allowed(self.allow) && Some(other) != page).then_some((KeyboardKey::Page(other), 1.)));
        let space = self.allow.is_space().then_some((KeyboardKey::Space, 0.));
        let keys = [shift_key, pages[0], pages[1], pages[2], pages[3], space, Some((KeyboardKey::Backspace, 1.25)), Some((KeyboardKey::Enter, 1.5))];
        let fixed: float = keys.iter().flatten().map(|(_, width)| width).sum();
        let space_width = if space.is_some() { (10. - fixed).max(2.) } else { 0. };
        let unit = rect.size.x / (fixed + space_width);
        let last = row_rect(row);
        let mut x = last.pos.x;
        for (key, width) in keys.into_iter().flatten() {
            let width = if key == KeyboardKey::Space { space_width } else { width } * unit;
            frame.key(ui, Rect2::new(vec2(x, last.pos.y), vec2(width, last.size.y)), key);
            x += width;
        }

        let page = frame.next_page.or(page).map(|page| KeyboardPage::ALL.iter().position(|other| *other == page).unwrap_or(0) as float);
        ui.with_ui(|ui| {
            ui.memory.numbers.insert(shift_id, if frame.shift { 1. } else { 0. });
            if let Some(page) = page {
                ui.memory.numbers.insert(page_id, page);
            }
        });
        UiOutput::new(frame.typed, id, rect)
    }
}
impl<D: UiDrawer> UiElement<D> for UiVirtualKeyboard {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        self.size.unwrap_or_else(|| {
            let height = ui.ui_style().button.size.y;
            UiVec::new(UiFloat::ZERO, UiFloat::value(ui.ui_world(&height) * self.rows() as float))
        })
    }
}

/// A stick on the screen, for the touch screens: dragged from its center, it gives its direction, from `-1` to `1` on each axis
/// (`y` going up). Back to the center when released.
///
/// ```ignore
/// let direction = ui.ui_add(UiVirtualJoystick::new()).value;
/// player.pos += direction * speed * dt;
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiVirtualJoystick {
    /// `None`: a square as high as [`UiPlotStyle::size`].
    pub size: Option<UiVec>,
}
impl UiVirtualJoystick {
    pub const fn new() -> Self {
        Self { size: None }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }
}
impl<D: UiDrawer> Drawable<D> for UiVirtualJoystick {
    type Output = UiOutput<Vec2>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let size = self.ui_size(ui);
        let alloc = ui.ui_alloc(size);
        let (id, rect) = (alloc.id, alloc.rect);
        let y_up = ui.ui_current().y_up;
        let interaction = ui.ui_interact(&alloc, UiSense::BLOCK);
        ui.ui_cursor_drag(&interaction);
        let radius = rect.size.x.min(rect.size.y) / 2.;
        let center = rect.center();
        let mut direction = Vec2::ZERO;
        if interaction.is_down()
            && let Some(cursor) = ui.ui_input().cursor.map(|cursor| ui.ui_pixel_to_world(cursor))
        {
            let offset = (cursor - center) / (radius * 0.6).max(0.0001);
            let offset = if offset.length() > 1. { offset / offset.length() } else { offset };
            direction = vec2(offset.x, if y_up { offset.y } else { -offset.y });
        }
        if alloc.is_visible() {
            let look = interaction.look;
            let knob = center + vec2(direction.x, if y_up { direction.y } else { -direction.y }) * radius * 0.6;
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|_, ui, style| {
                DrawWith::new(style.color.surface.faded(0.6), DrawEllipse::new(center, Vec2::splat(radius))).draw_in(ui);
                DrawWith::new(style.color.surface_for(&look).lerp(style.color.accent, if look.active { 0.6 } else { 0. }), DrawEllipse::new(knob, Vec2::splat(radius * 0.4))).draw_in(ui);
            });
        }
        UiOutput::new(direction, id, rect)
    }
}
impl<D: UiDrawer> UiElement<D> for UiVirtualJoystick {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        self.size.unwrap_or_else(|| UiVec::splat(ui.ui_style().plot.size.y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_layout_comes_from_the_region_then_the_language() {
        let layout = UiKeyboardLayout::from_locale;
        assert_eq!(layout("fr-FR"), UiKeyboardLayout::Azerty);
        assert_eq!(layout("fr_BE.UTF-8"), UiKeyboardLayout::Azerty);
        assert_eq!(layout("nl-BE"), UiKeyboardLayout::Azerty);
        assert_eq!(layout("fr"), UiKeyboardLayout::Azerty);
        assert_eq!(layout("fr-CH"), UiKeyboardLayout::Qwertz);
        assert_eq!(layout("fr-CA"), UiKeyboardLayout::Qwerty);
        assert_eq!(layout("de_DE@euro"), UiKeyboardLayout::Qwertz);
        assert_eq!(layout("sr-Latn-RS"), UiKeyboardLayout::Qwertz);
        assert_eq!(layout("en-US"), UiKeyboardLayout::Qwerty);
        assert_eq!(layout("zh-Hant-TW"), UiKeyboardLayout::Qwerty);
        assert_eq!(layout(""), UiKeyboardLayout::Qwerty);
        assert_eq!(layout("C"), UiKeyboardLayout::Qwerty);
    }

    #[test]
    fn shift_types_a_capital_if_it_is_one_char() {
        assert_eq!(KeyboardKey::Char('e').char(true), Some('E'));
        assert_eq!(KeyboardKey::Char('é').char(true), Some('É'));
        assert_eq!(KeyboardKey::Char('ß').char(true), Some('ß'));
        assert_eq!(KeyboardKey::Char('e').char(false), Some('e'));
        assert_eq!(KeyboardKey::Enter.char(true), None);
    }

    #[test]
    fn the_rows_depend_on_the_keys_allowed() {
        assert_eq!(UiVirtualKeyboard::new().rows(), 5);
        assert_eq!(UiVirtualKeyboard::new().with_allow(UiKeyboardAllow::Number).rows(), 2);
        assert_eq!(UiVirtualKeyboard::new().with_allow(UiKeyboardAllow::Letter | UiKeyboardAllow::Space).rows(), 4);
        assert_eq!(KeyboardPage::saved(Some(3.), UiKeyboardAllow::Letter.into()), Some(KeyboardPage::Letters));
        assert_eq!(KeyboardPage::saved(None, UiKeyboardAllow::Number.into()), None);
    }
}

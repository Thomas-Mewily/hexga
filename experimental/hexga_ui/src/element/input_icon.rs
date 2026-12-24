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

/// `N` points around a superellipse of `center` and `radius` (half its size), turned by `turn`: an ellipse when `exponent` is
/// `2`, a rounded rectangle above. Convex: drawn as it is with [`DrawPolygonExt::fill_polygon`].
fn superellipse<const N: usize>(center: Vec2, radius: Vec2, exponent: float, turn: float) -> [Vec2; N] {
    let rotation = turn.turn().to_vec2(1.);
    std::array::from_fn(|i| {
        let around = (i as float / N as float).turn().to_vec2(1.);
        let shaped = vec2(around.x.signum() * around.x.abs().powf(2. / exponent), around.y.signum() * around.y.abs().powf(2. / exponent)) * radius;
        center + vec2(shaped.x * rotation.x - shaped.y * rotation.y, shaped.x * rotation.y + shaped.y * rotation.x)
    })
}

/// The part of the convex polygon `points` where `side(point) >= 0`, and its number of points: `N` holds one more point.
fn clip_convex<const N: usize>(points: &[Vec2], side: impl Fn(Vec2) -> float) -> ([Vec2; N], usize) {
    let mut out = [Vec2::ZERO; N];
    let mut len = 0;
    for (i, &a) in points.iter().enumerate() {
        let b = points[(i + 1) % points.len()];
        let (da, db) = (side(a), side(b));
        if da >= 0. && len < N {
            out[len] = a;
            len += 1;
        }
        if (da >= 0.) != (db >= 0.) && len < N {
            out[len] = a + (b - a) * (da / (da - db));
            len += 1;
        }
    }
    (out, len)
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
/// let pad = UiController::new().with_pressed(&[GamepadButton::South]).with_sticks(left, right).with_battery(Some(0.8));
/// let pad = pad.with_labels(&[(GamepadButton::South, "Jump"), (GamepadButton::West, "Attack")]);
/// if let Some(button) = ui.ui_add(pad).value {
///     rebind(button);
/// }
/// ```
#[cfg(feature = "gamepad")]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiController<'a> {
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
impl<'a> UiController<'a> {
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
impl<D: UiDrawer> Drawable<D> for UiController<'_> {
    /// The button clicked.
    type Output = UiOutput<Option<GamepadButton>>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let size = self.ui_size(ui);
        let alloc = ui.ui_alloc(size);
        let (id, rect) = (alloc.id, alloc.rect);
        let y_up = ui.ui_current().y_up;
        // The pad in the middle, the labels on its sides.
        let width = rect.size.x.min(rect.size.y * 1.6) * if self.labels.is_empty() { 1. } else { 0.6 };
        let body = Rect2::new(vec2(rect.center().x - width / 2., rect.center().y - width / 1.6 / 2.), vec2(width, width / 1.6));
        // A point of the pad from its top left corner, in its widths, `y` going down: it is 1 wide, 0.625 high.
        let at = |p: Vec2| to_corner(body, y_up, vec2(p.x, p.y * 1.6));
        let shape = |center: Vec2, radius: Vec2| Rect2::from_corners(at(center - radius), at(center + radius));
        let (dpad, face) = (vec2(0.38, 0.39), vec2(0.7, 0.245));
        // The half of an arm of the d-pad, up or down, and how far it is from its middle.
        let (arm, reach) = (vec2(0.017, 0.021), 0.037);
        // Each button: its center and its half size. Behind the body, its top: the triggers, then the bumpers.
        let buttons: [(GamepadButton, Vec2, Vec2); 17] = [
            (GamepadButton::LeftTrigger2, vec2(0.255, 0.07), vec2(0.075, 0.04)),
            (GamepadButton::RightTrigger2, vec2(0.745, 0.07), vec2(0.075, 0.04)),
            (GamepadButton::LeftTrigger, vec2(0.255, 0.115), vec2(0.115, 0.035)),
            (GamepadButton::RightTrigger, vec2(0.745, 0.115), vec2(0.115, 0.035)),
            (GamepadButton::LeftThumb, vec2(0.3, 0.245), Vec2::splat(0.05)),
            (GamepadButton::RightThumb, vec2(0.62, 0.39), Vec2::splat(0.05)),
            (GamepadButton::DPadUp, dpad - vec2(0., reach), arm),
            (GamepadButton::DPadDown, dpad + vec2(0., reach), arm),
            (GamepadButton::DPadLeft, dpad - vec2(reach, 0.), vec2(arm.y, arm.x)),
            (GamepadButton::DPadRight, dpad + vec2(reach, 0.), vec2(arm.y, arm.x)),
            (GamepadButton::Select, vec2(0.44, 0.245), vec2(0.022, 0.012)),
            (GamepadButton::Start, vec2(0.56, 0.245), vec2(0.022, 0.012)),
            (GamepadButton::Mode, vec2(0.5, 0.18), Vec2::splat(0.028)),
            (GamepadButton::North, face - vec2(0., 0.06), Vec2::splat(0.032)),
            (GamepadButton::South, face + vec2(0., 0.06), Vec2::splat(0.032)),
            (GamepadButton::West, face - vec2(0.06, 0.), Vec2::splat(0.032)),
            (GamepadButton::East, face + vec2(0.06, 0.), Vec2::splat(0.032)),
        ];
        let mut clicked = None;
        let mut looks = [UiLook::default(); 17];
        for (i, (button, center, radius)) in buttons.iter().enumerate() {
            let part = shape(*center, *radius);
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
            let caption = ui.ui_style().text.caption;
            let text_size = ui.ui_world(&caption);
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|_, ui, style| {
                // A line, in the widths of the pad.
                let line = ui.ui_world(&style.line) / width;
                let shell = style.color.surface.lerp(style.color.text_dim, 0.35);
                let rim = style.color.background;
                let part = |look: &UiLook| if look.active { style.color.accent } else { style.color.surface.lerp(style.color.hot, look.hover) };
                let fill = |ui: &mut D, center: Vec2, radius: Vec2, exponent: float, turn: float, color: Color| {
                    ui.fill_polygon(&superellipse::<40>(center, radius, exponent, turn).map(at), color);
                };
                // The triggers and the bumpers, outlined.
                for i in 0..4 {
                    let (_, center, radius) = buttons[i];
                    fill(ui, center, radius + Vec2::splat(line), 4., 0., rim);
                    fill(ui, center, radius, 4., 0., part(&looks[i]));
                }
                // The body: its middle and its two handles, turned outward, outlined together.
                let shell_parts = [(vec2(0.5, 0.27), vec2(0.37, 0.14), 3., 0.), (vec2(0.255, 0.43), vec2(0.135, 0.175), 2.2, 0.055), (vec2(0.745, 0.43), vec2(0.135, 0.175), 2.2, -0.055)];
                for (center, radius, exponent, turn) in shell_parts {
                    fill(ui, center, radius + Vec2::splat(line * 1.5), exponent, turn, rim);
                }
                for (center, radius, exponent, turn) in shell_parts {
                    fill(ui, center, radius, exponent, turn, shell);
                }
                // The sticks in their well, moved (`y` going up).
                for (i, value) in [(4, self.left_stick), (5, self.right_stick)] {
                    let (_, center, radius) = buttons[i];
                    fill(ui, center, radius * 1.45, 2., 0., rim);
                    let moved = center + vec2(value.x, -value.y) * 0.022;
                    fill(ui, moved, radius, 2., 0., part(&looks[i]));
                    fill(ui, moved, radius * 0.68, 2., 0., part(&looks[i]).lerp(rim, 0.3));
                }
                // The cross of the d-pad, and its arms.
                fill(ui, dpad, vec2(reach + arm.y + line, arm.x + line), 8., 0., rim);
                fill(ui, dpad, vec2(arm.x + line, reach + arm.y + line), 8., 0., rim);
                for i in 6..10 {
                    let (_, center, radius) = buttons[i];
                    fill(ui, center, radius, 8., 0., part(&looks[i]));
                }
                // Select, Start, and the button in the middle.
                for i in 10..13 {
                    let (_, center, radius) = buttons[i];
                    fill(ui, center, radius + Vec2::splat(line), 2., 0., rim);
                    fill(ui, center, radius, 2., 0., part(&looks[i]));
                }
                if let Some(battery) = self.battery {
                    let outline = shape(vec2(0.5, 0.33), vec2(0.03, 0.011));
                    let thickness = ui.ui_world(&style.line);
                    DrawOutline::new(outline).with_thickness(thickness).with_align(-1.).with_color(rim).draw_in(ui);
                    let level = battery.clamp(0., 1.);
                    let color = if level < 0.2 { Color::rgba(0.85, 0.25, 0.2, 1.) } else { style.color.accent };
                    DrawWith::new(color, Rect2::new(outline.pos, vec2(outline.size.x * level, outline.size.y)).crop_margin_intersect(Vec2::splat(thickness))).draw_in(ui);
                }
                // The lines to the labels, from the edge of their button, under the face buttons.
                for (button, _) in self.labels {
                    let Some(&(_, center, radius)) = buttons.iter().find(|(b, _, _)| b == button) else { continue };
                    let right = center.x >= 0.5;
                    let from = at(center + vec2(if right { radius.x } else { -radius.x }, 0.));
                    let x = if right { body.pos.x + body.size.x + text_size } else { body.pos.x - text_size };
                    ui.stroke_path(&[from, vec2(x, from.y)], false, ui.ui_world(&style.line) * 0.5, 0., style.color.text_dim);
                }
            });
            // The face buttons in their color, with their letter.
            for i in 13..17 {
                let (button, center, radius) = buttons[i];
                paint_input_icon(&mut *clip, &looks[i], &UiInputButton::Gamepad(button), shape(center, radius), y_up);
            }
            // The names of the triggers and of the bumpers, on their part out of the body.
            for (i, y) in [0.05, 0.05, 0.103, 0.103].into_iter().enumerate() {
                let (button, center, _) = buttons[i];
                let name = UiInputButton::Gamepad(button).name();
                let size = width * 0.035;
                let name_width = clip.text_size(&name, size).x;
                let middle = at(vec2(center.x, y));
                let pos = vec2(middle.x - name_width / 2., text_top(&*clip, middle.y, size, y_up));
                let active = looks[i].active;
                clip.ui_paint(|_, ui, style| DrawWith::new(if active { style.color.on_accent } else { style.color.text_dim }, DrawTextUpright::new(&name, pos, size)).draw_in(ui));
            }
            // The labels, on the side of their button.
            for (button, label) in self.labels {
                let Some(&(_, center, _)) = buttons.iter().find(|(b, _, _)| b == button) else { continue };
                let right = center.x >= 0.5;
                let center = at(center);
                let x = if right { body.pos.x + body.size.x + text_size } else { body.pos.x - text_size };
                let label_width = clip.text_size(label, text_size).x;
                let pos = vec2(if right { x } else { x - label_width }, text_top(&*clip, center.y, text_size, y_up));
                clip.ui_paint(|theme, ui, style| theme.text(ui, style, &look, UiTextKind::Caption, label, pos, text_size));
            }
        }
        UiOutput::new(clicked, id, rect)
    }
}
#[cfg(feature = "gamepad")]
impl<D: UiDrawer> UiElement<D> for UiController<'_> {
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
        let width = rect.size.y * 0.6;
        let body = Rect2::new(vec2(rect.center().x - width / 2., rect.pos.y), vec2(width, rect.size.y));
        // A point of the mouse from its top left corner, in its widths, `y` going down: it is 1 wide, `long` long.
        let long = 1. / 0.6;
        let at = |p: Vec2| to_corner(body, y_up, vec2(p.x, p.y / long));
        let shape = |center: Vec2, radius: Vec2| Rect2::from_corners(at(center - radius), at(center + radius));
        let (center, radius) = (vec2(0.5, long / 2.), vec2(0.5, long / 2.));
        // The buttons are the front of the shell, inside its edge and apart: a part of the shell, cut.
        let (gap, split) = (0.04, 0.7);
        let inner: [Vec2; 48] = superellipse(center, radius - Vec2::splat(gap), 2.6, 0.);
        let half = |left: bool| {
            let (front, len) = clip_convex::<50>(&inner, |p| split - gap / 2. - p.y);
            clip_convex::<52>(&front[..len], |p| if left { 0.5 - gap / 2. - p.x } else { p.x - 0.5 - gap / 2. })
        };
        let (left, right) = (half(true), half(false));
        let bounds = |(points, len): &([Vec2; 52], usize)| {
            let (min, max) = points[..*len].iter().fold((Vec2::splat(float::MAX), Vec2::splat(float::MIN)), |(min, max), p| (vec2(min.x.min(p.x), min.y.min(p.y)), vec2(max.x.max(p.x), max.y.max(p.y))));
            Rect2::from_corners(at(min), at(max))
        };
        let (wheel, wheel_radius) = (vec2(0.5, 0.38), vec2(0.055, 0.15));
        // On the left side, after the buttons.
        let (side_radius, side_forward, side_back) = (vec2(0.04, 0.095), vec2(0.09, 0.95), vec2(0.09, 1.17));
        let parts = [
            (MouseButton::Left, bounds(&left)),
            (MouseButton::Right, bounds(&right)),
            (MouseButton::Middle, shape(wheel, wheel_radius)),
            (MouseButton::Forward, shape(side_forward, side_radius)),
            (MouseButton::Back, shape(side_back, side_radius)),
        ];
        let mut clicked = None;
        let mut looks = [UiLook::default(); 5];
        for (i, (button, part)) in parts.iter().enumerate() {
            let part_alloc = UiAlloc { id: id.child(i as u32), outer: *part, rect: *part, clip: ui.ui_clip_of(*part, alloc.clip), align: None };
            let interaction = ui.ui_interact(&part_alloc, UiSense::BLOCK);
            if interaction.is_clicked() {
                clicked = Some(*button);
            }
            looks[i] = interaction.look;
            looks[i].active |= self.pressed.contains(button);
        }
        if alloc.is_visible() {
            let look = ui.ui_look(&alloc);
            let caption = ui.ui_style().text.caption;
            let text_size = ui.ui_world(&caption);
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|_, ui, style| {
                let shell = style.color.surface.lerp(style.color.text_dim, 0.35);
                let rim = style.color.background;
                let part = |look: &UiLook| if look.active { style.color.accent } else { shell.lerp(style.color.text, 0.12 + 0.2 * look.hover) };
                let line = ui.ui_world(&style.line);
                let outline = superellipse::<48>(center, radius, 2.6, 0.).map(at);
                ui.fill_polygon(&outline, shell);
                ui.stroke_path(&outline, true, line, 0., rim);
                for (i, (points, len)) in [(0, &left), (1, &right)] {
                    let mut shown = [Vec2::ZERO; 52];
                    for (to, from) in shown.iter_mut().zip(&points[..*len]) {
                        *to = at(*from);
                    }
                    ui.fill_polygon(&shown[..*len], part(&looks[i]));
                }
                // The wheel in its slot, with its ridges.
                DrawWith::new(rim, RoundedRect::pill(shape(wheel, wheel_radius + Vec2::splat(0.03)))).draw_in(ui);
                let wheel_color = if looks[2].active { style.color.accent } else { rim.lerp(style.color.text, 0.3 + 0.2 * looks[2].hover) };
                DrawWith::new(wheel_color, RoundedRect::pill(parts[2].1)).draw_in(ui);
                for ridge in [-0.08, -0.04, 0., 0.04, 0.08] {
                    let y = wheel.y + ridge;
                    ui.stroke_path(&[at(vec2(wheel.x - wheel_radius.x * 0.7, y)), at(vec2(wheel.x + wheel_radius.x * 0.7, y))], false, line * 0.6, 0., wheel_color.lerp(rim, 0.45));
                }
                // The buttons on the side, outlined.
                for (i, center) in [(3, side_forward), (4, side_back)] {
                    DrawWith::new(rim, RoundedRect::pill(shape(center, side_radius + Vec2::splat(0.015)))).draw_in(ui);
                    DrawWith::new(part(&looks[i]), RoundedRect::pill(parts[i].1)).draw_in(ui);
                }
            });
            // The labels, on the side of their button, with a line.
            for (button, label) in self.labels {
                let Some((_, part)) = parts.iter().find(|(b, _)| b == button) else { continue };
                let right = matches!(button, MouseButton::Right | MouseButton::Middle);
                let c = part.center();
                let x = if right { body.pos.x + body.size.x + text_size } else { body.pos.x - text_size };
                let label_width = clip.text_size(label, text_size).x;
                let pos = vec2(if right { x } else { x - label_width }, text_top(&*clip, c.y, text_size, y_up));
                clip.ui_paint(|theme, ui, style| {
                    ui.stroke_path(&[c, vec2(x, c.y)], false, ui.ui_world(&style.line) * 0.5, 0., style.color.text_dim);
                    theme.text(ui, style, &look, UiTextKind::Caption, label, pos, text_size);
                });
            }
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

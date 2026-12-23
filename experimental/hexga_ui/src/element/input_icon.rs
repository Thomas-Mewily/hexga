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
                    clip.ui_paint(|theme, painter, style| theme.text(painter, style, &look, UiTextKind::Body, text, pos, body));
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
    ui.ui_paint(|theme, painter, style| {
        let mut shown = *look;
        shown.hover = shown.hover.max(if look.active { 1. } else { 0. });
        theme.input_icon(painter, style, &shown, rect, round, color);
        let text = if color.is_some() { style.color.on_accent } else { style.color.text };
        if fits {
            painter.paint_text(&name, pos, size, text);
        }
    });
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
            clip.ui_paint(|theme, painter, style| theme.field(painter, style, &look, rect, waiting));
            let field_style = clip.ui_style();
            let padding = clip.ui_world(&field_style.field.padding);
            if waiting {
                let size = clip.ui_world(&field_style.text.body);
                let pos = vec2(rect.pos.x + padding.x, text_top(&*clip, rect.center().y, size, y_up));
                clip.ui_paint(|theme, painter, style| theme.hint_text(painter, style, &look, "Press a key...", pos, size));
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
        let body_width = rect.size.x.min(rect.size.y * 1.6) * if self.labels.is_empty() { 1. } else { 0.6 };
        let body = Rect2::new(vec2(rect.center().x - body_width / 2., rect.center().y - body_width / 1.6 / 2.), vec2(body_width, body_width / 1.6));
        // A point of the pad, from its top left corner, in its widths.
        let at = |x: float, y: float| to_corner(body, y_up, vec2(x, y * 1.6));
        let r = body_width * 0.045;
        let buttons: [(GamepadButton, Vec2, float); 18] = [
            (GamepadButton::North, at(0.78, 0.22), r),
            (GamepadButton::South, at(0.78, 0.38), r),
            (GamepadButton::West, at(0.72, 0.30), r),
            (GamepadButton::East, at(0.84, 0.30), r),
            (GamepadButton::DPadUp, at(0.33, 0.30), r * 0.8),
            (GamepadButton::DPadDown, at(0.33, 0.46), r * 0.8),
            (GamepadButton::DPadLeft, at(0.27, 0.38), r * 0.8),
            (GamepadButton::DPadRight, at(0.39, 0.38), r * 0.8),
            (GamepadButton::Select, at(0.43, 0.24), r * 0.7),
            (GamepadButton::Start, at(0.57, 0.24), r * 0.7),
            (GamepadButton::Mode, at(0.5, 0.33), r * 0.8),
            (GamepadButton::LeftThumb, at(0.22, 0.24), r * 1.6),
            (GamepadButton::RightThumb, at(0.64, 0.42), r * 1.6),
            (GamepadButton::LeftTrigger, at(0.24, 0.07), r * 1.2),
            (GamepadButton::RightTrigger, at(0.76, 0.07), r * 1.2),
            (GamepadButton::LeftTrigger2, at(0.08, 0.02), r),
            (GamepadButton::RightTrigger2, at(0.92, 0.02), r),
            (GamepadButton::C, at(-1., -1.), 0.),
        ];
        let mut clicked = None;
        let mut looks = [UiLook::default(); 18];
        for (i, (button, center, radius)) in buttons.iter().enumerate() {
            if *radius <= 0. {
                continue;
            }
            let part = Rect2::new(*center - Vec2::splat(*radius), Vec2::splat(radius * 2.));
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
            clip.ui_paint(|_, painter, style| {
                // The body: two handles and the middle.
                let color = style.color.surface.lerp(style.color.text_dim, 0.3);
                painter.paint_ellipse(at(0.25, 0.42), vec2(body_width * 0.22, body_width * 0.2), color);
                painter.paint_ellipse(at(0.75, 0.42), vec2(body_width * 0.22, body_width * 0.2), color);
                let middle = Rect2::from_corners(at(0.22, 0.12), at(0.78, 0.5));
                painter.paint_rect(middle, color);
                // The sticks, moved.
                for (stick, value) in [(at(0.22, 0.24), self.left_stick), (at(0.64, 0.42), self.right_stick)] {
                    painter.paint_ellipse(stick, Vec2::splat(r * 1.9), style.color.background);
                    let offset = vec2(value.x, if y_up { value.y } else { -value.y }) * r * 0.6;
                    painter.paint_ellipse(stick + offset, Vec2::splat(r * 1.3), style.color.surface);
                }
                if let Some(battery) = self.battery {
                    let outline = Rect2::from_corners(at(0.46, 0.4), at(0.54, 0.44));
                    let line = painter.paint_world(style.line);
                    painter.paint_outline(outline, line, style.color.text_dim);
                    let level = battery.clamp(0., 1.);
                    let fill = if level < 0.2 { Color::rgba(0.85, 0.25, 0.2, 1.) } else { style.color.accent };
                    painter.paint_rect(Rect2::new(outline.pos, vec2(outline.size.x * level, outline.size.y)).crop_margin_intersect(Vec2::splat(line)), fill);
                }
            });
            for (i, (button, center, radius)) in buttons.iter().enumerate() {
                if *radius <= 0. || matches!(button, GamepadButton::LeftThumb | GamepadButton::RightThumb) {
                    continue;
                }
                let part = Rect2::new(*center - Vec2::splat(*radius), Vec2::splat(radius * 2.));
                paint_input_icon(&mut *clip, &looks[i], &UiInputButton::Gamepad(*button), part, y_up);
            }
            // The labels, on the side of their button, with a line.
            for (button, label) in self.labels {
                let Some((_, center, _)) = buttons.iter().find(|(b, _, _)| b == button) else { continue };
                let right = center.x > body.center().x;
                let x = if right { body.pos.x + body.size.x + text_size } else { body.pos.x - text_size };
                let width = clip.text_size(label, text_size).x;
                let pos = vec2(if right { x } else { x - width }, text_top(&*clip, center.y, text_size, y_up));
                clip.ui_paint(|theme, painter, style| {
                    painter.paint_line(*center, vec2(x, center.y), painter.paint_world(style.line) * 0.5, style.color.text_dim);
                    theme.text(painter, style, &look, UiTextKind::Caption, label, pos, text_size);
                });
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
        let height = rect.size.y;
        let body = Rect2::new(vec2(rect.center().x - height * 0.3, rect.pos.y), vec2(height * 0.6, height));
        let top = |coef: float| -> float { if y_up { body.pos.y + body.size.y * (1. - coef) } else { body.pos.y + body.size.y * coef } };
        let half = body.size.x / 2.;
        let parts = [
            (MouseButton::Left, Rect2::from_corners(vec2(body.pos.x, top(0.)), vec2(body.pos.x + half, top(0.42)))),
            (MouseButton::Right, Rect2::from_corners(vec2(body.pos.x + half, top(0.)), vec2(body.pos.x + body.size.x, top(0.42)))),
            (MouseButton::Middle, Rect2::from_corners(vec2(body.center().x - half * 0.18, top(0.1)), vec2(body.center().x + half * 0.18, top(0.3)))),
        ];
        let mut clicked = None;
        let mut looks = [UiLook::default(); 3];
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
            clip.ui_paint(|_, painter, style| {
                painter.paint_pill(body, style.color.surface.lerp(style.color.text_dim, 0.3));
                for (i, (_, part)) in parts.iter().enumerate() {
                    let color = if looks[i].active { style.color.accent } else { style.color.surface.lerp(style.color.hot, looks[i].hover) };
                    painter.paint_rect(part.crop_margin_intersect(Vec2::splat(body.size.x * 0.03)), color);
                }
            });
            for (button, label) in self.labels {
                let Some((_, part)) = parts.iter().find(|(b, _)| b == button) else { continue };
                let right = *button != MouseButton::Left;
                let c = part.center();
                let x = if right { body.pos.x + body.size.x + text_size } else { body.pos.x - text_size };
                let width = clip.text_size(label, text_size).x;
                let pos = vec2(if right { x } else { x - width }, text_top(&*clip, c.y, text_size, y_up));
                clip.ui_paint(|theme, painter, style| {
                    painter.paint_line(c, vec2(x, c.y), painter.paint_world(style.line) * 0.5, style.color.text_dim);
                    theme.text(painter, style, &look, UiTextKind::Caption, label, pos, text_size);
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

/// A keyboard on the screen, to type with the mouse, a finger or a gamepad. Its keys type in the text input focused last (they
/// don't take the focus), and are given back.
///
/// ```ignore
/// ui.ui_text_input(&mut name);
/// ui.ui_add(UiVirtualKeyboard::new());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiVirtualKeyboard {
    /// `None`: all the width, 5 rows of keys.
    pub size: Option<UiVec>,
}
impl UiVirtualKeyboard {
    pub const fn new() -> Self {
        Self { size: None }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }
}
const KEYBOARD_ROWS: [&str; 4] = ["1234567890", "qwertyuiop", "asdfghjkl", "zxcvbnm"];
impl<D: UiDrawer> Drawable<D> for UiVirtualKeyboard {
    /// The key typed in this frame.
    type Output = UiOutput<Option<UiKeyPress>>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let size = self.ui_size(ui);
        let alloc = ui.ui_alloc(size);
        let (id, rect) = (alloc.id, alloc.rect);
        let y_up = ui.ui_current().y_up;
        let shift_id = id.child_hint(UiID::hash_hint("shift"));
        let mut shift = ui.with_ui(|ui| ui.memory.numbers.get(&shift_id).copied()).unwrap_or(0.) > 0.5;
        let key_height = rect.size.y / 5.;
        let key_width = rect.size.x / 10.;
        let mut typed = None;
        // Each row, then the last one: shift, space, backspace, enter.
        let mut keys: Vec<(Rect2, Option<char>, &str)> = Vec::with_capacity(44);
        for (row, chars) in KEYBOARD_ROWS.iter().enumerate() {
            let offset = (10 - chars.len()) as float * key_width / 2.;
            let top = row as float * key_height;
            for (i, c) in chars.chars().enumerate() {
                let x = rect.pos.x + offset + i as float * key_width;
                let y = if y_up { rect.pos.y + rect.size.y - top - key_height } else { rect.pos.y + top };
                keys.push((Rect2::new(vec2(x, y), vec2(key_width, key_height)), Some(c), ""));
            }
        }
        let y = if y_up { rect.pos.y } else { rect.pos.y + key_height * 4. };
        for (from, to, label) in [(0., 1.5, "Shift"), (1.5, 6.5, "Space"), (6.5, 8.25, "Back"), (8.25, 10., "Enter")] {
            keys.push((Rect2::new(vec2(rect.pos.x + from * key_width, y), vec2((to - from) * key_width, key_height)), None, label));
        }
        // A capital letter about a third of a key.
        let text_size = key_height * 0.7;
        for (i, (key, c, label)) in keys.iter().enumerate() {
            let key = key.crop_margin_intersect(Vec2::splat(key_height * 0.05));
            let key_alloc = UiAlloc { id: id.child(i as u32), outer: key, rect: key, clip: ui.ui_clip_of(key, alloc.clip), align: None };
            let interaction = ui.ui_interact(&key_alloc, UiSense::KEY);
            if interaction.is_clicked() {
                let press = match (c, *label) {
                    (Some(c), _) => Some(UiKeyPress::text(if shift { c.to_ascii_uppercase() } else { *c }.to_string())),
                    (None, "Shift") => {
                        shift = !shift;
                        None
                    }
                    (None, "Space") => Some(UiKeyPress::text(" ")),
                    (None, "Back") => Some(UiKeyPress::key(KeyCode::Backspace)),
                    _ => Some(UiKeyPress::key(KeyCode::Enter)),
                };
                if let Some(press) = press {
                    if c.is_some() && shift {
                        shift = false;
                    }
                    ui.with_ui(|ui| ui.memory.type_key(press.clone()));
                    typed = Some(press);
                }
            }
            if key_alloc.is_visible() {
                let mut look = interaction.look;
                look.active |= *label == "Shift" && shift;
                let mut buffer = [0; 4];
                let text: &str = match c {
                    Some(c) => (if shift { c.to_ascii_uppercase() } else { *c }).encode_utf8(&mut buffer),
                    None => label,
                };
                let width = ui.text_size(text, text_size).x;
                let pos = vec2(key.center().x - width / 2., text_top(&*ui, key.center().y, text_size, y_up));
                let mut clip = ui.ui_clip(key_alloc.clip);
                clip.ui_paint(|theme, painter, style| {
                    theme.button(painter, style, &look, key);
                    theme.text(painter, style, &look, UiTextKind::Body, text, pos, text_size);
                });
            }
        }
        ui.with_ui(|ui| ui.memory.numbers.insert(shift_id, if shift { 1. } else { 0. }));
        UiOutput::new(typed, id, rect)
    }
}
impl<D: UiDrawer> UiElement<D> for UiVirtualKeyboard {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        self.size.unwrap_or_else(|| {
            let height = ui.ui_style().button.size.y;
            UiVec::new(UiFloat::ZERO, UiFloat::value(ui.ui_world(&height) * 5.))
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
            clip.ui_paint(|_, painter, style| {
                painter.paint_ellipse(center, Vec2::splat(radius), style.color.surface.faded(0.6));
                painter.paint_ellipse(knob, Vec2::splat(radius * 0.4), style.color.surface_for(&look).lerp(style.color.accent, if look.active { 0.6 } else { 0. }));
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

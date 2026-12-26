use super::*;

/// What a [`UiTextInput`] did in a frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UiTextEdited {
    /// Its text changed.
    pub changed: bool,
    /// `Enter` was pressed in it (on one line).
    pub submitted: bool,
    /// It is focused: it takes the keys.
    pub focused: bool,
}

/// A text to edit: on one line, or on several ([`Self::multiline`]). A click focuses it, then it takes the keys: a cursor, a
/// selection (with the mouse, or `Shift` and the arrows), copy, cut and paste (`Ctrl + C`, `X`, `V`, the letters of the layout of
/// the keyboard: the drawer reads and writes the clipboard, see [`UiState::take_clipboard`]), undo and redo (`Ctrl + Z`, `Y`),
/// `Ctrl` and the arrows to go from word to word...
///
/// One type for every kind of field: a password ([`Self::password`]), a search ([`Self::search`]: an icon and a button to clear
/// it), some code ([`Self::code`]: the numbers of the lines, and colors), a placeholder, a max length, the chars it accepts...
/// The text stays on its lines: it doesn't wrap, it scrolls to keep the cursor in view. On several lines, the wheel or a finger
/// scrolls it too, even without the focus: the cursor is back in view when it moves.
///
/// ```ignore
/// ui.ui_text_input(&mut name);
/// let search = UiTextInput::search().with_placeholder("Search");
/// if search.show(ui, &mut query).value.changed {
///     filter(&query);
/// }
/// UiTextInput::multiline(8).show(ui, &mut notes);
/// ```
#[derive(Clone, Debug)]
pub struct UiTextInput {
    /// Shown dimmed while the text is empty.
    pub placeholder: UiStrID,
    /// On several lines: `Enter` goes to the next line.
    pub multiline: bool,
    /// The number of lines shown (its height), when it is on several lines.
    pub lines: usize,
    /// Each char is shown as a `*`, and can't be copied.
    pub password: bool,
    /// An icon of a search on its left.
    pub search: bool,
    /// A button to clear it, while it isn't empty.
    pub clearable: bool,
    /// Some code: the numbers of the lines on the left, and colors for the keywords, the strings, the numbers and the comments.
    pub code: bool,
    pub read_only: bool,
    /// The most chars it holds.
    pub max_chars: Option<usize>,
    /// The chars it accepts: ex: `|c| c.is_ascii_digit()`. `None`: every char.
    pub filter: Option<fn(char) -> bool>,
    /// `None`: the one of the [`UiFieldStyle`] (all the width), or the lines asked. A side of `0` takes all the remaining space.
    pub size: Option<UiVec>,
}
impl Default for UiTextInput {
    fn default() -> Self {
        Self::new()
    }
}
impl UiTextInput {
    /// On one line.
    pub fn new() -> Self {
        Self {
            placeholder: UiStrID::EMPTY,
            multiline: false,
            lines: 1,
            password: false,
            search: false,
            clearable: false,
            code: false,
            read_only: false,
            max_chars: None,
            filter: None,
            size: None,
        }
    }
    /// On several lines, `lines` shown.
    pub fn multiline(lines: usize) -> Self {
        Self { multiline: true, lines, ..Self::new() }
    }
    /// A password: each char is shown as a `*`.
    pub fn password() -> Self {
        Self { password: true, ..Self::new() }
    }
    /// A search: an icon, and a button to clear it.
    pub fn search() -> Self {
        Self { search: true, clearable: true, ..Self::new() }
    }
    /// Some code on `lines` lines: the numbers of the lines, and colors.
    pub fn code(lines: usize) -> Self {
        Self { code: true, ..Self::multiline(lines) }
    }
    pub fn with_placeholder(self, placeholder: impl Into<UiStrID>) -> Self {
        Self { placeholder: placeholder.into(), ..self }
    }
    pub fn with_max_chars(self, max_chars: usize) -> Self {
        Self { max_chars: Some(max_chars), ..self }
    }
    pub fn with_filter(self, filter: fn(char) -> bool) -> Self {
        Self { filter: Some(filter), ..self }
    }
    pub fn with_clearable(self, clearable: bool) -> Self {
        Self { clearable, ..self }
    }
    pub fn with_read_only(self, read_only: bool) -> Self {
        Self { read_only, ..self }
    }
    pub fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }

    /// What it accepts when it is edited.
    pub const fn rules(&self) -> UiTextRules {
        UiTextRules { multiline: self.multiline, max_chars: self.max_chars, filter: self.filter, read_only: self.read_only }
    }

    /// The size it asks for.
    pub fn size<D: UiDrawer>(&self, ui: &mut D) -> UiVec {
        if let Some(size) = self.size {
            return size;
        }
        let style = ui.ui_style();
        if !self.multiline {
            return style.field.size;
        }
        let line = ui.ui_world(&style.text.body);
        let padding = ui.ui_world(&style.field.padding);
        UiVec::new(style.field.size.x, UiFloat::value(line * Ord::max(self.lines, 1) as float + padding.y * 2.))
    }

    /// Draws it, and edits `text` while it is focused.
    pub fn show<D: UiDrawer>(&self, ui: &mut D, text: &mut String) -> UiOutput<UiTextEdited> {
        let size = self.size(ui);
        let alloc = ui.ui_alloc(size);
        let id = alloc.id;
        let rect = alloc.rect;
        let style = ui.ui_style();
        let y_up = ui.ui_current().y_up;
        let line_height = ui.ui_world(&style.text.body);
        // As it is drawn: a pixel font at a whole number of times its size.
        let shown = ui.text_size("A", line_height).y;
        let padding = ui.ui_world(&style.field.padding);
        let mut edited = UiTextEdited::default();

        // The icon on the left, the button to clear it on the right.
        let side = (rect.size.y - padding.y * 2.).min(line_height * 1.2).max(0.);
        let left = if self.search { side + padding.x } else { 0. };
        let clear = self.clearable && !text.is_empty() && !self.read_only;
        let right = if clear { side + padding.x * 0.5 } else { 0. };
        if clear {
            let button = Rect2::new(vec2(rect.pos.x + rect.size.x - padding.x * 0.5 - side, rect.pos.y + (rect.size.y - side) / 2.), Vec2::splat(side));
            let alloc = UiAlloc { id: id.child_hint(UiID::hash_hint("clear")), outer: button, rect: button, clip: ui.ui_clip_of(button, alloc.clip), align: None };
            let interaction = ui.ui_interact(&alloc, UiSense::KEY);
            ui.ui_cursor_over(&interaction, UiCursor::Pointer);
            if interaction.is_clicked() {
                let mut edit = UiTextEdit::new(id, text);
                edit.select_all(text);
                edit.insert(text, "", &self.rules());
                edited.changed = true;
            }
            if alloc.is_visible() {
                let look = interaction.look;
                let mut clip = ui.ui_clip(alloc.clip);
                clip.ui_paint(|theme, ui, style| {
                    let (c, r) = (button.center(), button.size.x * 0.22);
                    let color = style.color.text_dim.lerp(style.color.text, look.hover);
                    let thickness = ui.ui_world(&style.line) * 1.2;
                    ui.stroke_path(&[c + vec2(-r, -r), c + vec2(r, r)], false, thickness, 0., color);
                    ui.stroke_path(&[c + vec2(-r, r), c + vec2(r, -r)], false, thickness, 0., color);
                    let _ = theme;
                });
            }
        }

        // Focused, a finger selects in it. It scrolls when all its lines are not shown: else what is around it does.
        let was_focused = ui.ui_focus() == Some(id);
        let higher = self.multiline && (text.matches('\n').count() + 1) as float * line_height > (rect.size.y - padding.y * 2.) * 1.001;
        let sense = UiSense { scroll: higher, ..UiSense::FIELD.with_pan(UiFingerAxes::new(false, higher)).with_drag(UiFingerAxes::new(was_focused, false)) };
        let interaction = ui.ui_interact(&alloc, sense);
        // Its text can be selected, even read only.
        ui.ui_cursor_over(&interaction, UiCursor::Text);
        let look = interaction.look;
        let (focused, input, keys, time, target) = ui.with_ui(|ui| {
            let memory = &ui.memory;
            let focused = memory.focus == Some(id);
            let keys = if focused || memory.text_target == Some(id) { std::mem::take(&mut ui.memory.keys) } else { Vec::new() };
            (focused, ui.memory.input, keys, ui.memory.time, ui.memory.text_target == Some(id))
        });
        edited.focused = focused;

        // The text, inside its padding.
        let gutter = if self.code { ui.text_size("0000", line_height * 0.85).x + padding.x } else { 0. };
        let inner = Rect2::new(vec2(rect.pos.x + padding.x + left + gutter, rect.pos.y + padding.y), vec2((rect.size.x - padding.x * 2. - left - right - gutter).max(0.), (rect.size.y - padding.y * 2.).max(0.)));
        // The top of the first line, without the scroll: centered on one line.
        let top = if self.multiline {
            if y_up { inner.pos.y + inner.size.y } else { inner.pos.y }
        } else if y_up {
            inner.pos.y + (inner.size.y + shown) / 2.
        } else {
            inner.pos.y + (inner.size.y - shown) / 2.
        };

        // Just focused, or its cursor moved: it stays in view.
        let mut reveal = !ui.with_ui(|ui| ui.memory.edit.as_ref().is_some_and(|edit| edit.id == id));
        let known = if focused || target { ui.with_ui(|ui| ui.memory.edit.take().filter(|edit| edit.id == id)) } else { None };
        let mut edit = known.unwrap_or_else(|| {
            let mut edit = UiTextEdit::new(id, text);
            edit.scroll.y = ui.with_ui(|ui| ui.memory.text_scrolls.get(&id).copied().unwrap_or(0.));
            edit
        });
        edit.clamp(text);
        if focused || target {
            let typed_only = UiInput::default();
            let change = edit.apply(text, &keys, if focused { &input } else { &typed_only }, &self.rules());
            edited.changed |= change.changed;
            edited.submitted |= change.submitted;
            if change.moved {
                edit.moved = time;
            }
            if let Some(copied) = change.copied
                && !self.password
            {
                ui.ui_set_clipboard(copied);
            }
            if let Some(direction) = change.navigate {
                ui.ui_navigate(direction);
            }
        } else if !keys.is_empty() {
            ui.with_ui(|ui| ui.memory.keys = keys);
        }

        // The mouse places the cursor, and selects.
        let cursor = input.cursor.map(|cursor| ui.ui_pixel_to_world(cursor));
        if (interaction.pressed || interaction.is_down()) && !interaction.focused.then_some(input.activate).unwrap_or(false)
            && let Some(cursor) = cursor
        {
            let down = if y_up { top + edit.scroll.y - cursor.y } else { cursor.y - top + edit.scroll.y };
            let line = if self.multiline { (down / line_height).floor().max(0.) as usize } else { 0 };
            let start = line_start(text, line);
            let end = UiTextEdit::line_end(text, start);
            let x = cursor.x - inner.pos.x + edit.scroll.x;
            let at = start + byte_at(ui, &text[start..end], x, line_height, self.password);
            if interaction.pressed && input.double_pressed {
                edit.anchor = UiTextEdit::prev_word(text, Self::word_end(text, at));
                edit.cursor = UiTextEdit::next_word(text, edit.anchor);
            } else {
                edit.set_cursor(at, !interaction.pressed || input.modifiers.is_shift());
            }
            edit.moved = time;
        }

        // The cursor stays in view: until the text is scrolled.
        reveal |= edit.moved == time;
        let (cursor_line, cursor_x) = {
            let start = UiTextEdit::line_start(text, edit.cursor);
            let line = text[..start].matches('\n').count();
            (line, measure(ui, &text[start..edit.cursor], line_height, self.password))
        };
        if focused {
            let width = inner.size.x;
            if cursor_x - edit.scroll.x > width {
                edit.scroll.x = cursor_x - width;
            } else if cursor_x < edit.scroll.x {
                edit.scroll.x = cursor_x;
            }
            if self.multiline && reveal {
                let line_top = cursor_line as float * line_height;
                if line_top + line_height - edit.scroll.y > inner.size.y {
                    edit.scroll.y = line_top + line_height - inner.size.y;
                } else if line_top < edit.scroll.y {
                    edit.scroll.y = line_top;
                }
            }
        }
        // Scrolled with the wheel or a finger, even without the focus. It stays there once it loses the focus.
        if self.multiline {
            if ui.with_ui(|ui| ui.memory.scroll_hot == Some(id)) {
                edit.scroll.y -= input.wheel.y * line_height * 3.;
            }
            if let Some(UiGesture { scroll, .. }) = ui.ui_gesture(id) {
                edit.scroll.y -= if y_up { -scroll.y } else { scroll.y };
            }
            let max = ((text.matches('\n').count() + 1) as float * line_height - inner.size.y).max(0.);
            edit.scroll.y = edit.scroll.y.clamp(0., max);
            let scroll = edit.scroll.y;
            ui.with_ui(|ui| if scroll > 0. { ui.memory.text_scrolls.insert(id, scroll) } else { ui.memory.text_scrolls.remove(&id) });
        }

        if alloc.is_visible() {
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|theme, ui, style| theme.field(ui, style, &look, rect, focused));
            if self.search {
                let c = vec2(rect.pos.x + padding.x + side * 0.42, rect.center().y + if y_up { side * 0.08 } else { -side * 0.08 });
                clip.ui_paint(|_, ui, style| {
                    let r = side * 0.26;
                    let thickness = ui.ui_world(&style.line) * 1.3;
                    let color = style.color.text_dim;
                    let points: Vec<Vec2> = (0..20).map(|i| c + Angle::from_turn(i as float / 20.).to_vector2(r)).collect();
                    ui.stroke_path(&points, true, thickness, 0., color);
                    let d = if y_up { vec2(1., -1.) } else { vec2(1., 1.) } * (r * 0.7);
                    ui.stroke_path(&[c + d, c + d * 2.1], false, thickness * 1.3, 0., color);
                });
            }
            let inner_clip = clip.ui_clip_of(Rect2::new(vec2(inner.pos.x, rect.pos.y), vec2(inner.size.x, rect.size.y)), alloc.clip);
            let line_top = |line: usize, scroll: float| if y_up { top + scroll - line as float * line_height } else { top - scroll + line as float * line_height };
            // The numbers of the lines.
            if self.code {
                let gutter_x = rect.pos.x + padding.x + left;
                let size = line_height * 0.85;
                for (i, _) in text.split('\n').enumerate() {
                    let y = line_top(i, edit.scroll.y);
                    if (y_up && y < rect.pos.y) || (!y_up && y > rect.pos.y + rect.size.y) {
                        break;
                    }
                    let number = clip.ui_str(i + 1);
                    clip.with_ui_str(number, |clip, number| {
                        let width = clip.text_size(number, size).x;
                        clip.ui_paint(|theme, ui, style| theme.hint_text(ui, style, &look, number, vec2(gutter_x + gutter - padding.x - width, y), size));
                    });
                }
            }
            let mut text_clip = clip.ui_clip(inner_clip);
            if text.is_empty() {
                let placeholder = text_clip.ui_str(&self.placeholder);
                text_clip.with_ui_str(placeholder, |ui, placeholder| {
                    ui.ui_paint(|theme, ui, style| theme.hint_text(ui, style, &look, placeholder, vec2(inner.pos.x, line_top(0, 0.)), line_height));
                });
            }
            let selection = edit.selection();
            let mut start = 0;
            for (i, line) in text.split('\n').enumerate() {
                let end = start + line.len();
                let y = line_top(i, edit.scroll.y);
                let visible = if y_up { y > inner.pos.y - line_height && y - line_height < inner.pos.y + inner.size.y + line_height } else { y < inner.pos.y + inner.size.y + line_height && y + line_height > inner.pos.y - line_height };
                if visible {
                    let x0 = inner.pos.x - edit.scroll.x;
                    let line_rect = |from: float, to: float| Rect2::new(vec2(x0 + from, if y_up { y - line_height } else { y }), vec2(to - from, line_height));
                    // The selection.
                    if (focused || target) && edit.has_selection() && selection.start <= end && selection.end >= start {
                        let from = measure(&mut *text_clip, &line[..Ord::max(selection.start, start) - start], line_height, self.password);
                        let to = measure(&mut *text_clip, &line[..Ord::min(selection.end, end) - start], line_height, self.password);
                        let extra = if selection.end > end { line_height * 0.3 } else { 0. };
                        text_clip.ui_paint(|theme, ui, style| theme.text_selection(ui, style, line_rect(from, to + extra)));
                    }
                    if self.password {
                        let masked: String = line.chars().map(|_| '*').collect();
                        text_clip.ui_paint(|theme, ui, style| theme.text(ui, style, &look, UiTextKind::Body, &masked, vec2(x0, y), line_height));
                    } else if self.code {
                        draw_code(&mut *text_clip, &look, line, vec2(x0, y), line_height);
                    } else {
                        text_clip.ui_paint(|theme, ui, style| theme.text(ui, style, &look, UiTextKind::Body, line, vec2(x0, y), line_height));
                    }
                    // The cursor, blinking after it moved.
                    if focused && i == cursor_line {
                        let blink = style.field.blink;
                        let on = blink <= 0. || ((time - edit.moved) / blink) as i64 % 2 == 0;
                        if on {
                            let width = text_clip.ui_world(&style.field.cursor);
                            text_clip.ui_paint(|theme, ui, style| theme.text_cursor(ui, style, line_rect(cursor_x, cursor_x + width)));
                        }
                    }
                }
                start = end + 1;
            }
        }
        if focused || target {
            ui.with_ui(|ui| ui.memory.edit = Some(edit));
        }
        UiOutput::new(edited, id, rect)
    }

    /// The end of the word under `at`.
    fn word_end(text: &str, at: usize) -> usize {
        let word = text[at..].char_indices().find(|(_, c)| !(c.is_alphanumeric() || *c == '_')).map_or(text.len(), |(i, _)| at + i);
        if word == at { UiTextEdit::next_word(text, at) } else { word }
    }
}

/// The start of the line `line` of `text`, in bytes (the end of `text` when it has fewer lines).
fn line_start(text: &str, line: usize) -> usize {
    if line == 0 {
        return 0;
    }
    text.match_indices('\n').nth(line - 1).map_or_else(|| UiTextEdit::line_start(text, text.len()), |(i, _)| i + 1)
}

/// The width of `text` on a line `size` high, its chars hidden if `password`.
fn measure<D: UiDrawer>(ui: &mut D, text: &str, size: float, password: bool) -> float {
    if text.is_empty() {
        return 0.;
    }
    if password {
        let masked: String = text.chars().map(|_| '*').collect();
        return ui.text_size(&masked, size).x;
    }
    ui.text_size(text, size).x
}

/// The byte of `line` nearest to `x` (from its start), on a line `size` high.
fn byte_at<D: UiDrawer>(ui: &mut D, line: &str, x: float, size: float, password: bool) -> usize {
    let mut previous = (0, 0.);
    for (i, c) in line.char_indices() {
        let end = i + c.len_utf8();
        let width = measure(ui, &line[..end], size, password);
        if width >= x {
            return if x - previous.1 < width - x { previous.0 } else { end };
        }
        previous = (end, width);
    }
    line.len()
}

/// The words of Rust shown as keywords.
const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod",
    "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where", "while",
];

/// Draws a line of code, with colors: the keywords, the strings, the numbers, the comments.
fn draw_code<D: UiDrawer>(ui: &mut D, look: &UiLook, line: &str, pos: Vec2, size: float) {
    let style = ui.ui_style();
    let color = &style.color;
    let string_color = hsla(0.3, 0.6, 0.55, 1.).to_rgba();
    let number_color = hsla(0.08, 0.8, 0.6, 1.).to_rgba();
    let fade = look.fade(style.fade_in);
    ui.ui_find_text(line, pos, size);
    let mut x = pos.x;
    let mut rest = line;
    while !rest.is_empty() {
        let first = rest.chars().next().unwrap_or(' ');
        let (len, paint) = if rest.starts_with("//") {
            (rest.len(), color.text_dim)
        } else if first == '"' {
            let end = rest[1..].find('"').map_or(rest.len(), |i| i + 2);
            (end, string_color)
        } else if first.is_ascii_digit() {
            let end = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '_')).unwrap_or(rest.len());
            (end, number_color)
        } else if first.is_alphanumeric() || first == '_' {
            let end = rest.find(|c: char| !(c.is_alphanumeric() || c == '_')).unwrap_or(rest.len());
            (end, if KEYWORDS.contains(&&rest[..end]) { color.accent.lerp(color.text, 0.25) } else { color.text })
        } else {
            (first.len_utf8(), color.text)
        };
        let token = &rest[..len];
        let width = ui.text_size(token, size).x;
        ui.ui_paint(|_, ui, _| DrawWith::new(paint.faded(fade), DrawTextUpright::new(token, vec2(x, pos.y), size)).draw_in(ui));
        x += width;
        rest = &rest[len..];
    }
}

/// What a [`UiNumberInput`] did in a frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiNumberEdited {
    /// The new value.
    pub value: float,
    pub changed: bool,
}

/// A number to edit: typed (a click focuses it), or changed by dragging it to the right or to the left, between a min and a max,
/// by a step. With [`Self::with_buttons`]: a `-` and a `+` on its sides (a spin box).
///
/// [`Continuity::Discrete`] for an integer: it changes by whole steps.
///
/// ```ignore
/// ui.ui_number(&mut volume, 0. ..=100.);
/// let count = UiNumberInput::new(lives as float).with_range(0., 9.).with_continuity(Continuity::Discrete).with_buttons();
/// lives = count.show(ui).value.value as u32;
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiNumberInput {
    pub value: float,
    pub min: float,
    pub max: float,
    /// How much it changes for each step: a click on `-` or `+`, and the arrows.
    pub step: float,
    /// How much it changes when dragged by a pixel.
    pub speed: float,
    /// [`Continuity::Discrete`]: only whole steps.
    pub continuity: Continuity,
    /// The number of decimals shown.
    pub decimals: usize,
    /// A `-` and a `+` on its sides.
    pub buttons: bool,
    /// `None`: the one of the [`UiFieldStyle`].
    pub size: Option<UiVec>,
}
impl UiNumberInput {
    /// Any number, by steps of `1`.
    pub const fn new(value: float) -> Self {
        Self { value, min: float::MIN, max: float::MAX, step: 1., speed: 0.1, continuity: Continuity::Continuous, decimals: 2, buttons: false, size: None }
    }
    pub const fn with_range(self, min: float, max: float) -> Self {
        Self { min, max, ..self }
    }
    pub const fn with_step(self, step: float) -> Self {
        Self { step, ..self }
    }
    pub const fn with_speed(self, speed: float) -> Self {
        Self { speed, ..self }
    }
    /// [`Continuity::Discrete`]: an integer, without decimals.
    pub const fn with_continuity(self, continuity: Continuity) -> Self {
        let decimals = if matches!(continuity, Continuity::Discrete) { 0 } else { self.decimals };
        Self { continuity, decimals, ..self }
    }
    pub const fn with_decimals(self, decimals: usize) -> Self {
        Self { decimals, ..self }
    }
    /// A `-` and a `+` on its sides: a spin box.
    pub const fn with_buttons(self) -> Self {
        Self { buttons: true, ..self }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }

    /// `value` in its range, on its steps if it is discrete.
    pub fn fix(&self, value: float) -> float {
        let value = match self.continuity {
            Continuity::Discrete if self.step > 0. => (value / self.step).round() * self.step,
            _ => value,
        };
        value.clamp(self.min.min(self.max), self.max.max(self.min))
    }

    /// Draws it: gives its new value. Dragged to the right or to the left, it changes. Clicked, its text is edited.
    pub fn show<D: UiDrawer>(&self, ui: &mut D) -> UiOutput<UiNumberEdited> {
        let style = ui.ui_style();
        let alloc = ui.ui_alloc(self.size.unwrap_or(style.field.size));
        let (id, rect) = (alloc.id, alloc.rect);
        let mut value = self.value;
        let y_up = ui.ui_current().y_up;
        let mut row = ui.ui_push_container(UiContainer::new(id, rect, UiAxis::X, y_up, alloc.clip));
        if self.buttons {
            let side = UiVec::splat(UiFloat::value(rect.size.y));
            row.ui_id("minus").ui_set_margin_coef(0.).ui_set_next_size(side);
            if row.ui_button("-").is_clicked() {
                value = self.fix(value - self.step);
            }
            row.ui_id("plus").ui_at_end().ui_set_margin_coef(0.).ui_set_next_size(side);
            if row.ui_button("+").is_clicked() {
                value = self.fix(value + self.step);
            }
        }
        let field = row.ui_id("field").ui_next_id();
        let was_focused = row.ui_focus() == Some(field);
        // Pressed while it wasn't focused: `x` the pixels not turned into the value yet, `y` how far the cursor went.
        let drag = row.with_ui(|ui| ui.memory.positions.get(&field).copied());
        // While it is typed, its text is kept: it may not be a number yet ("1.", "-").
        let kept = row.with_ui(|ui| ui.memory.texts.remove(&field));
        let mut text = match (kept, drag) {
            (Some(kept), None) => kept,
            _ => Self::format(value, self.decimals),
        };
        let filter: fn(char) -> bool = |c| c.is_ascii_digit() || matches!(c, '.' | ',' | '-' | '+' | 'e' | 'E');
        row.ui_set_margin_coef(0.).ui_set_next_size(UiVec::ZERO);
        let edited = UiTextInput::new().with_filter(filter).show(&mut *row, &mut text).value;
        let input = row.ui_input();
        let down = row.ui_active() == Some(field);
        // Not typed in: dragged to change it, the cursor of something to drag instead of the one of a text.
        if !was_focused || drag.is_some() {
            if down {
                row.ui_set_cursor(UiCursor::Grabbing);
            } else if row.ui_active().is_none() && row.ui_hot() == Some(field) {
                row.ui_set_cursor(UiCursor::Grab);
            }
        }
        match drag {
            None if edited.focused && !was_focused && down => {
                row.with_ui(|ui| ui.memory.positions.insert(field, Vec2::ZERO));
            }
            Some(drag) if down => {
                let (mut pending, moved) = (drag.x + input.delta.x, drag.y + input.delta.x.abs());
                if moved > 4. {
                    let change = pending * self.speed;
                    let change = match self.continuity {
                        Continuity::Discrete if self.step > 0. => (change / self.step).trunc() * self.step,
                        _ => change,
                    };
                    if change != 0. {
                        value = self.fix(value + change);
                        pending -= change / self.speed;
                    }
                }
                row.with_ui(|ui| ui.memory.positions.insert(field, vec2(pending, moved)));
            }
            Some(drag) => {
                row.with_ui(|ui| ui.memory.positions.remove(&field));
                // Dragged: not to type in.
                if drag.y > 4. {
                    row.ui_set_focus(None);
                }
            }
            None => {}
        }
        if edited.focused && drag.is_none() {
            if edited.changed
                && let Ok(typed) = text.replace(',', ".").parse::<float>()
            {
                value = self.fix(typed);
            }
            row.with_ui(|ui| ui.memory.texts.insert(field, text));
        }
        drop(row);
        UiOutput::new(UiNumberEdited { value, changed: value != self.value }, id, rect)
    }

    fn format(value: float, decimals: usize) -> String {
        format!("{value:.decimals$}")
    }
}

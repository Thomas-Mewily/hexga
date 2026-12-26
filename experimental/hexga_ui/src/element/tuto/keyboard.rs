use super::*;

/// A keyboard, drawn with its keys pressed: to show the controls, or to choose a key (it gives the key clicked). A text can be
/// written for each key, above or below the keyboard, with a line to it. The keys with a text stand out.
///
/// A key is where it is on the keyboard ([`KeyCode`]): `KeyCode::W` is written `Z` on an AZERTY one. Without a numeric keypad.
///
/// ```ignore
/// ui.ui_add(UiTutoKeyboard::new().with_labels(&[(KeyCode::Space, "Jump"), (KeyCode::E, "Open")]));
/// // Or key by key.
/// let mut keyboard = UiTutoKeyboard::new();
/// if let Some(key) = keyboard.get_mut(KeyCode::Space) {
///     key.label = UiTutoLabel::new(UiTutoText::new("Jump").with_color(Color::RED));
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiTutoKeyboard<'a> {
    /// Each key, also given by [`Get`] and [`GetMut`] from its [`KeyCode`].
    pub keys: [UiTutoButton<'a, KeyCode>; UiTutoKeyboard::KEYS],
    /// The letters written on the keys.
    pub layout: UiKeyboardLayout,
    /// The keys with their name on them.
    pub names: UiTutoNames,
    /// `None`: as wide as the container, at the ratio of a keyboard.
    pub size: Option<UiVec>,
}
impl Default for UiTutoKeyboard<'_> {
    fn default() -> Self {
        Self::new()
    }
}
impl UiTutoKeyboard<'_> {
    /// How many keys there are.
    pub const KEYS: usize = 84;
    /// Around the keys, in keys.
    const PADDING: float = 0.25;
    /// The size of the whole keyboard, in keys.
    const SIZE: Vec2 = vec2(18.25 + 2. * Self::PADDING, 6.25 + 2. * Self::PADDING);
    /// Each key: its left, its top, and its width, in keys.
    const LAYOUT: [(KeyCode, float, float, float); UiTutoKeyboard::KEYS] = [
        (KeyCode::Escape, 0., 0., 1.), (KeyCode::F1, 2., 0., 1.), (KeyCode::F2, 3., 0., 1.), (KeyCode::F3, 4., 0., 1.), (KeyCode::F4, 5., 0., 1.), (KeyCode::F5, 6.5, 0., 1.), (KeyCode::F6, 7.5, 0., 1.), (KeyCode::F7, 8.5, 0., 1.), (KeyCode::F8, 9.5, 0., 1.), (KeyCode::F9, 11., 0., 1.), (KeyCode::F10, 12., 0., 1.), (KeyCode::F11, 13., 0., 1.), (KeyCode::F12, 14., 0., 1.),
        (KeyCode::Backquote, 0., 1.25, 1.), (KeyCode::Digit1, 1., 1.25, 1.), (KeyCode::Digit2, 2., 1.25, 1.), (KeyCode::Digit3, 3., 1.25, 1.), (KeyCode::Digit4, 4., 1.25, 1.), (KeyCode::Digit5, 5., 1.25, 1.), (KeyCode::Digit6, 6., 1.25, 1.), (KeyCode::Digit7, 7., 1.25, 1.), (KeyCode::Digit8, 8., 1.25, 1.), (KeyCode::Digit9, 9., 1.25, 1.), (KeyCode::Digit0, 10., 1.25, 1.), (KeyCode::Minus, 11., 1.25, 1.), (KeyCode::Equal, 12., 1.25, 1.), (KeyCode::Backspace, 13., 1.25, 2.),
        (KeyCode::Tab, 0., 2.25, 1.5), (KeyCode::Q, 1.5, 2.25, 1.), (KeyCode::W, 2.5, 2.25, 1.), (KeyCode::E, 3.5, 2.25, 1.), (KeyCode::R, 4.5, 2.25, 1.), (KeyCode::T, 5.5, 2.25, 1.), (KeyCode::Y, 6.5, 2.25, 1.), (KeyCode::U, 7.5, 2.25, 1.), (KeyCode::I, 8.5, 2.25, 1.), (KeyCode::O, 9.5, 2.25, 1.), (KeyCode::P, 10.5, 2.25, 1.), (KeyCode::BracketLeft, 11.5, 2.25, 1.), (KeyCode::BracketRight, 12.5, 2.25, 1.), (KeyCode::Backslash, 13.5, 2.25, 1.5),
        (KeyCode::CapsLock, 0., 3.25, 1.75), (KeyCode::A, 1.75, 3.25, 1.), (KeyCode::S, 2.75, 3.25, 1.), (KeyCode::D, 3.75, 3.25, 1.), (KeyCode::F, 4.75, 3.25, 1.), (KeyCode::G, 5.75, 3.25, 1.), (KeyCode::H, 6.75, 3.25, 1.), (KeyCode::J, 7.75, 3.25, 1.), (KeyCode::K, 8.75, 3.25, 1.), (KeyCode::L, 9.75, 3.25, 1.), (KeyCode::Semicolon, 10.75, 3.25, 1.), (KeyCode::Quote, 11.75, 3.25, 1.), (KeyCode::Enter, 12.75, 3.25, 2.25),
        (KeyCode::ShiftLeft, 0., 4.25, 2.25), (KeyCode::Z, 2.25, 4.25, 1.), (KeyCode::X, 3.25, 4.25, 1.), (KeyCode::C, 4.25, 4.25, 1.), (KeyCode::V, 5.25, 4.25, 1.), (KeyCode::B, 6.25, 4.25, 1.), (KeyCode::N, 7.25, 4.25, 1.), (KeyCode::M, 8.25, 4.25, 1.), (KeyCode::Comma, 9.25, 4.25, 1.), (KeyCode::Period, 10.25, 4.25, 1.), (KeyCode::Slash, 11.25, 4.25, 1.), (KeyCode::ShiftRight, 12.25, 4.25, 2.75),
        (KeyCode::ControlLeft, 0., 5.25, 1.25), (KeyCode::SuperLeft, 1.25, 5.25, 1.25), (KeyCode::AltLeft, 2.5, 5.25, 1.25), (KeyCode::Space, 3.75, 5.25, 6.25), (KeyCode::AltRight, 10., 5.25, 1.25), (KeyCode::SuperRight, 11.25, 5.25, 1.25), (KeyCode::ContextMenu, 12.5, 5.25, 1.25), (KeyCode::ControlRight, 13.75, 5.25, 1.25),
        (KeyCode::Insert, 15.25, 1.25, 1.), (KeyCode::Home, 16.25, 1.25, 1.), (KeyCode::PageUp, 17.25, 1.25, 1.),
        (KeyCode::Delete, 15.25, 2.25, 1.), (KeyCode::End, 16.25, 2.25, 1.), (KeyCode::PageDown, 17.25, 2.25, 1.),
        (KeyCode::Up, 16.25, 4.25, 1.),
        (KeyCode::Left, 15.25, 5.25, 1.), (KeyCode::Down, 16.25, 5.25, 1.), (KeyCode::Right, 17.25, 5.25, 1.),
    ];

    /// The center and the half size of the key `i`, in widths of the keyboard.
    fn key(i: usize) -> (Vec2, Vec2) {
        let (_, x, y, width) = Self::LAYOUT[i];
        let gap = 0.05;
        let center = vec2(x + width / 2., y + 0.5) + Vec2::splat(Self::PADDING);
        (center / Self::SIZE.x, vec2(width / 2. - gap, 0.5 - gap) / Self::SIZE.x)
    }
    /// What is written on a key.
    fn name(code: KeyCode, layout: UiKeyboardLayout) -> std::borrow::Cow<'static, str> {
        use std::borrow::Cow;
        const ROWS: [&[KeyCode]; 3] = [
            &[KeyCode::Q, KeyCode::W, KeyCode::E, KeyCode::R, KeyCode::T, KeyCode::Y, KeyCode::U, KeyCode::I, KeyCode::O, KeyCode::P],
            &[KeyCode::A, KeyCode::S, KeyCode::D, KeyCode::F, KeyCode::G, KeyCode::H, KeyCode::J, KeyCode::K, KeyCode::L, KeyCode::Semicolon],
            &[KeyCode::Z, KeyCode::X, KeyCode::C, KeyCode::V, KeyCode::B, KeyCode::N, KeyCode::M],
        ];
        for (row, letters) in ROWS.into_iter().zip(layout.letters()) {
            let letter = row.iter().position(|key| *key == code).and_then(|i| letters.chars().nth(i));
            if let Some(letter) = letter {
                return Cow::Owned(letter.to_uppercase().collect());
            }
        }
        let [qwerty, azerty, qwertz] = match code {
            KeyCode::Backquote => ["`", "²", "^"],
            KeyCode::Minus => ["-", ")", "ß"],
            KeyCode::Equal => ["=", "=", "´"],
            KeyCode::BracketLeft => ["[", "^", "Ü"],
            KeyCode::BracketRight => ["]", "$", "+"],
            KeyCode::Backslash => ["\\", "*", "#"],
            KeyCode::Semicolon => [";", "M", "Ö"],
            KeyCode::Quote => ["'", "ù", "Ä"],
            KeyCode::M => ["M", ",", "M"],
            KeyCode::Comma => [",", ";", ","],
            KeyCode::Period => [".", ":", "."],
            KeyCode::Slash => ["/", "!", "-"],
            KeyCode::CapsLock => ["Caps"; 3],
            KeyCode::ContextMenu => ["Menu"; 3],
            KeyCode::Insert => ["Ins"; 3],
            KeyCode::Delete => ["Del"; 3],
            KeyCode::PageUp => ["PgUp"; 3],
            KeyCode::PageDown => ["PgDn"; 3],
            code => return UiInputButton::Key(code).name(),
        };
        Cow::Borrowed(match layout {
            UiKeyboardLayout::System | UiKeyboardLayout::Qwerty => qwerty,
            UiKeyboardLayout::Azerty => azerty,
            UiKeyboardLayout::Qwertz => qwertz,
        })
    }
}
impl<'a> UiTutoKeyboard<'a> {
    pub const fn new() -> Self {
        let mut keys = [UiTutoButton::new(KeyCode::Escape); UiTutoKeyboard::KEYS];
        let mut i = 0;
        while i < Self::KEYS {
            keys[i].button = UiTutoKeyboard::LAYOUT[i].0;
            i += 1;
        }
        Self { keys, layout: UiKeyboardLayout::System, names: UiTutoNames::All, size: None }
    }
    /// Shows these keys pressed, and only them.
    pub fn with_pressed(mut self, pressed: &[KeyCode]) -> Self {
        for key in &mut self.keys {
            key.pressed = pressed.contains(&key.button);
        }
        self
    }
    /// The text of each of these keys. The others keep theirs.
    pub fn with_labels<T: Into<UiTutoText<'a>> + Copy>(mut self, labels: &[(KeyCode, T)]) -> Self {
        for (code, text) in labels {
            if let Some(key) = self.get_mut(*code) {
                key.label.text = Some((*text).into());
            }
        }
        self
    }
    /// The letters written on the keys: the ones of the keyboard of the user by default.
    pub const fn with_layout(self, layout: UiKeyboardLayout) -> Self {
        Self { layout, ..self }
    }
    /// The keys with their name on them: all of them by default.
    pub const fn with_names(self, names: UiTutoNames) -> Self {
        Self { names, ..self }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }
}
impl<'t> CollectionIndex<KeyCode> for UiTutoKeyboard<'t> {
    type Output = UiTutoButton<'t, KeyCode>;
    type Ref<'a>
        = &'a Self::Output
    where
        Self: 'a;
}
impl<'t> CollectionIndexMut<KeyCode> for UiTutoKeyboard<'t> {
    type OutputMut = UiTutoButton<'t, KeyCode>;
    type RefMut<'a>
        = &'a mut Self::OutputMut
    where
        Self: 'a;
}
impl Get<KeyCode> for UiTutoKeyboard<'_> {
    fn get<'a>(&'a self, code: KeyCode) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        self.keys.iter().find(|key| key.button == code)
    }
}
impl GetMut<KeyCode> for UiTutoKeyboard<'_> {
    fn get_mut<'a>(&'a mut self, code: KeyCode) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        self.keys.iter_mut().find(|key| key.button == code)
    }
}

/// A label above or below the keyboard: its line goes straight up or down, and its text is on a side of the line.
#[derive(Clone, Copy, Default)]
struct KeyLabel {
    key: usize,
    /// The line, in widths of the keyboard.
    x: float,
    above: bool,
    /// The width of the text and of the gap between it and the line, in the world.
    long: float,
    /// The text is on the left of the line, else on its right.
    left: bool,
    /// How many rows of texts there are between it and the keyboard.
    row: usize,
}
impl KeyLabel {
    /// Puts each text on the closest row where it isn't on another text, nor on the line of one. Above and below the keyboard, the
    /// texts of the first keys can be on the left of their line, and the others on the right: when it makes less rows.
    /// `labels`: from right to left. Gives how many rows there are above and below.
    fn stack(labels: &mut [Self], width: float) -> [usize; 2] {
        // The row of each text on the right of its line, where only the keys on its right matter, and on the left of it.
        let mut rows = [[0; 2]; UiTutoKeyboard::KEYS];
        for i in 0..labels.len() {
            let label = labels[i];
            let next = (0..i).filter(|j| labels[*j].above == label.above && labels[*j].x * width < label.x * width + label.long);
            rows[i][0] = next.map(|j| rows[j][0] + 1).max().unwrap_or(0);
        }
        for i in (0..labels.len()).rev() {
            let label = labels[i];
            let next = (i + 1..labels.len()).filter(|j| labels[*j].above == label.above && labels[*j].x * width > label.x * width - label.long);
            rows[i][1] = next.map(|j| rows[j][1] + 1).max().unwrap_or(0);
        }
        [true, false].map(|above| {
            // The first `cut` labels are on the right of their line.
            let height = |cut: usize| (0..labels.len()).filter(|i| labels[*i].above == above).map(|i| rows[i][usize::from(i >= cut)] + 1).max().unwrap_or(0);
            let cut = (0..=labels.len()).rev().min_by_key(|cut| height(*cut)).unwrap_or(0);
            let height = height(cut);
            for (i, label) in labels.iter_mut().enumerate().filter(|(_, label)| label.above == above) {
                label.left = i >= cut;
                label.row = rows[i][usize::from(label.left)];
            }
            height
        })
    }
    /// The left and the right of the keyboard with its labels, from the left of the keyboard.
    fn sides(labels: &[Self], width: float) -> (float, float) {
        labels.iter().fold((0., width), |(min, max): (float, float), label| {
            let x = label.x * width;
            if label.left { (min.min(x - label.long), max) } else { (min, max.max(x + label.long)) }
        })
    }
}

impl<D: UiDrawer> Drawable<D> for UiTutoKeyboard<'_> {
    /// The key clicked.
    type Output = UiOutput<Option<KeyCode>>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let size = self.ui_size(ui);
        let alloc = ui.ui_alloc(size);
        let (rect, y_up) = (alloc.rect, ui.ui_current().y_up);
        let ratio = Self::SIZE.y / Self::SIZE.x;
        let unit = 1. / Self::SIZE.x;

        let mut labels = [KeyLabel::default(); UiTutoKeyboard::KEYS];
        let mut count = 0;
        for (key, part) in self.keys.iter().enumerate() {
            if part.label.placed_by_device().is_some() {
                // The lines of the two rows in the middle go between the keys of the next one.
                labels[count] = KeyLabel { key, x: Self::key(key).0.x, above: Self::LAYOUT[key].2 < 3., ..KeyLabel::default() };
                count += 1;
            }
        }
        let labels = &mut labels[..count];
        for i in 0..count {
            // Not on the line of a key which is closer to its text.
            let label = labels[i];
            let depth = |label: &KeyLabel| Self::LAYOUT[label.key].2 * if label.above { 1. } else { -1. };
            if labels.iter().any(|other| other.above == label.above && (other.x - label.x).abs() < 0.1 * unit && depth(other) < depth(&label)) {
                labels[i].x += 0.3 * unit;
            }
        }
        labels.sort_unstable_by(|a, b| b.x.total_cmp(&a.x));

        // The keyboard is as large as its labels let it be. They are smaller when they would take most of the space.
        let mut scale = 1.;
        let (width, row) = loop {
            let mut line = 0.;
            for label in labels.iter_mut() {
                let Some(text) = self.keys[label.key].label.placed_by_device() else { continue };
                let size = text.world_size(ui) * scale;
                // The texts are lower than their line.
                line = float::max(line, ui.text_size("A", size).y * 0.75);
                label.long = ui.text_size(text.text, size).x + size * 0.6;
            }
            let largest = rect.size.x.min(rect.size.y / ratio);
            let mut width = largest;
            for _ in 0..8 {
                let [above, below] = KeyLabel::stack(labels, width);
                // With a gap between the texts and the keyboard.
                let gaps = [above, below].into_iter().filter(|rows| *rows > 0).count() as float * 0.4;
                let (left, right) = KeyLabel::sides(labels, width);
                width = width.min((rect.size.y - ((above + below) as float + gaps) * line) / ratio).min(width - (right - left - rect.size.x)).max(0.0001);
            }
            if width >= largest * 0.5 || scale < 0.4 {
                break (width, line);
            }
            scale *= 0.7;
        };
        let [above, below] = KeyLabel::stack(labels, width);
        let (left, right) = KeyLabel::sides(labels, width);
        let room = |rows: usize| if rows > 0 { (rows as float + 0.4) * row } else { 0. };
        let body = vec2(width, width * ratio);
        // The keyboard and its labels are in the middle.
        let free = (rect.size.y - body.y - room(above) - room(below)) / 2.;
        let corner = vec2((rect.size.x - (right - left)) / 2. - left, free + if y_up { room(below) } else { room(above) });
        let frame = DeviceFrame { body: Rect2::new(rect.pos + corner, body), side: 0., ratio, y_up };

        let mut index = 0;
        let areas = self.keys.map(|key| {
            let (center, radius) = Self::key(index);
            index += 1;
            (center, radius, key.pressed)
        });
        let (clicked, looks) = frame.interact(ui, &alloc, areas);
        if alloc.is_visible() {
            let layout = match self.layout {
                UiKeyboardLayout::System => ui.ui_keyboard_layout(),
                layout => layout,
            };
            let look = ui.ui_look(&alloc);
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|_, ui, style| {
                let key_size = unit * width;
                DrawWith::new(device_color(style), RoundedRect::new(frame.body, 0.35 * key_size)).draw_in(ui);
                for ((key, (center, radius, _)), look) in self.keys.iter().zip(areas).zip(&looks) {
                    let used = key.label.shown().is_some();
                    let base = if used { style.color.background.lerp(style.color.accent, 0.35) } else { style.color.background };
                    DrawWith::new(part_color(style, look, base), RoundedRect::new(frame.shape(center, radius), 0.15 * key_size)).draw_in(ui);
                    if !self.names.is_shown(&key.label) {
                        continue;
                    }
                    let color = if look.active { style.color.on_accent } else if used { style.color.text } else { style.color.text_dim };
                    // The arrows, as triangles.
                    let arrow = match key.button {
                        KeyCode::Up => Some(vec2(0., -1.)),
                        KeyCode::Down => Some(vec2(0., 1.)),
                        KeyCode::Left => Some(vec2(-1., 0.)),
                        KeyCode::Right => Some(vec2(1., 0.)),
                        _ => None,
                    };
                    if let Some(to) = arrow {
                        let (to, side) = (to * 0.15 * unit, vec2(-to.y, to.x) * 0.2 * unit);
                        ui.fill_polygon(&[center + to, center - to + side, center - to - side].map(|p| frame.at(p)), color);
                        continue;
                    }
                    let name = Self::name(key.button, layout);
                    let size = key_size * if name.chars().count() > 1 { 0.4 } else { 0.55 };
                    let room = radius.x * 2. * width;
                    let size = size * (room * 0.85 / ui.text_size(&name, size).x.max(0.0001)).min(1.);
                    let text = ui.text_size(&name, size);
                    // A pixel font can't be smaller than its pixels: without its name when it still doesn't fit.
                    if text.x <= room && text.y <= key_size * 1.2 {
                        let middle = frame.at(center);
                        let pos = vec2(middle.x - text.x / 2., text_top(&*ui, middle.y, size, y_up));
                        DrawWith::new(color, DrawTextUpright::new(&name, pos, size)).draw_in(ui);
                    }
                }
            });
            for label in labels.iter() {
                let part = &self.keys[label.key];
                let Some(text) = part.label.placed_by_device() else { continue };
                let (center, radius) = Self::key(label.key);
                let named = self.names.is_shown(&part.label);
                let size = text.world_size(&mut *clip) * scale;
                // The middle of the text, and the end of the line, as high as the text.
                let (out, edge) = if label.above { (-1., 0.) } else { (1., ratio) };
                let middle = edge + out * (label.row as float + 0.9) * row / width;
                let line = middle + out * 0.4 * row / width;
                let start = center.y + if named { out * radius.y } else { 0. };
                frame.label_line(&mut *clip, &part.label, [vec2(label.x, start), vec2(label.x, line), vec2(label.x, line)]);
                let at = frame.at(vec2(label.x, middle));
                let x = if label.left { at.x - label.long + size * 0.3 } else { at.x + size * 0.3 };
                let pos = vec2(x, text_top(&*clip, at.y, size, y_up));
                text.paint(&mut *clip, &look, pos, size);
            }
            let beside = self.keys.iter().zip(areas).filter(|(key, _)| key.label.offset.is_some());
            frame.labels_beside(&mut *clip, &look, beside.map(|(key, (center, radius, _))| TutoBeside { center, radius, named: self.names.is_shown(&key.label), offset: Vec2::ZERO, label: &key.label }));
        }
        UiOutput::new(clicked.map(|i| self.keys[i].button), alloc.id, rect)
    }
}
impl<D: UiDrawer> UiElement<D> for UiTutoKeyboard<'_> {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        self.size.unwrap_or_else(|| ui.ui_style().plot.size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_keys_do_not_overlap() {
        for (i, (code, x, y, width)) in UiTutoKeyboard::LAYOUT.into_iter().enumerate() {
            assert!(x >= 0. && x + width <= 18.25 && y + 1. <= 6.25, "{code:?} is out of the keyboard");
            for (other, other_x, other_y, other_width) in &UiTutoKeyboard::LAYOUT[..i] {
                assert_ne!(code, *other);
                assert!(y != *other_y || x >= other_x + other_width || x + width <= *other_x, "{code:?} is on {other:?}");
            }
        }
    }

    #[test]
    fn the_letters_depend_on_the_layout() {
        let name = UiTutoKeyboard::name;
        assert_eq!(name(KeyCode::W, UiKeyboardLayout::Qwerty), "W");
        assert_eq!(name(KeyCode::W, UiKeyboardLayout::Azerty), "Z");
        assert_eq!(name(KeyCode::Semicolon, UiKeyboardLayout::Azerty), "M");
        assert_eq!(name(KeyCode::M, UiKeyboardLayout::Azerty), ",");
        assert_eq!(name(KeyCode::Y, UiKeyboardLayout::Qwertz), "Z");
        assert_eq!(name(KeyCode::Digit1, UiKeyboardLayout::Qwerty), "1");
        assert_eq!(name(KeyCode::Escape, UiKeyboardLayout::Qwerty), "Esc");
    }

    #[test]
    fn a_text_is_not_on_the_line_of_another_one() {
        let label = |x, above| KeyLabel { x, above, long: 0.3, ..KeyLabel::default() };
        // From right to left. Above, the last one goes on the left of its line, not to be over the others. The one below is alone.
        let mut labels = [label(0.9, true), label(0.5, true), label(0.45, false), label(0.3, true)];
        assert_eq!(KeyLabel::stack(&mut labels, 1.), [1, 1]);
        assert_eq!(labels.map(|label| label.left), [false, false, false, true]);
        assert_eq!(KeyLabel::sides(&labels, 1.), (0., 1.2));
        // Too close to each other: two rows, the longest lines in the middle.
        let mut labels = [label(0.6, true), label(0.5, true), label(0.4, true), label(0.3, true)];
        assert_eq!(KeyLabel::stack(&mut labels, 1.), [2, 0]);
        assert_eq!(labels.map(|label| (label.left, label.row)), [(false, 0), (false, 1), (true, 1), (true, 0)]);
    }

    #[test]
    fn a_label_is_given_to_its_key() {
        let keyboard = UiTutoKeyboard::new().with_labels(&[(KeyCode::Space, "Jump"), (KeyCode::Numpad0, "None")]).with_pressed(&[KeyCode::W]);
        assert_eq!(keyboard.keys.iter().filter(|key| key.label.shown().is_some()).count(), 1);
        assert_eq!(keyboard.get(KeyCode::Space).unwrap().label.text, Some("Jump".into()));
        assert!(keyboard.get(KeyCode::W).unwrap().pressed);
    }
}

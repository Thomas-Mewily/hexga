//! [`UiFind`]: the search in the texts of the ui, as in a web browser (`Ctrl + F`).
use super::*;
use std::ops::Range;

/// The search in the ui, as in a web browser: open while [`UiMemory::find`] is `Some`. `Ctrl + F` opens it (`Cmd + F` on macOS),
/// `Enter` and `F3` go to the next match, `Shift` and one of them to the previous one, `Escape` closes it. The app can open it
/// too: [`UiDrawer::ui_set_find`].
///
/// Every text drawn by the ui is searched, whatever its case: the labels, the buttons, the elements of a list, the cells of a
/// table... Even the ones that are scrolled out: going to a match scrolls to it. In a [`UiScrollList`] or a [`UiTable`], the
/// [`Self::ELEMENTS`] before and after the visible ones are searched too.
///
/// What isn't drawn can't be found: a closed part, another tab. A match is in one line, and in one format of a markdown text.
///
/// A text drawn without the theme is found with [`UiDrawer::ui_find_text`]. The matches are drawn by [`UiTheme::find_match`].
/// An app with its own search turns this one off with [`UiNavigation::find`].
#[derive(Clone, Debug, PartialEq)]
pub struct UiFind {
    query: String,
    /// [`Self::query`] in lower case.
    needle: String,
    current: usize,
    /// The matches to go forward (or back) at the end of the frame.
    step: i32,
    /// Where the current match goes, in pixels: scrolled, a long list searches other elements, and the index of the match changes.
    expected: Option<Vec2>,
    /// The query changed: goes to the first match that can be seen.
    choose: bool,
    /// For how many frames it still scrolls to the current match: each frame scrolls one of the areas around it.
    reveal: u8,
    /// Its field asks for the focus, with its text selected.
    ask_focus: bool,
    /// The focused element before it: focused again after it.
    previous_focus: Option<UiID>,
    /// The matches of the frame, in the order they were drawn.
    found: Vec<UiFound>,
    /// The scrolled areas of the frame.
    areas: Vec<UiFindArea>,
    /// The areas being drawn: the last one is in the others.
    open: Vec<usize>,
}

/// A match of a [`UiFind`].
#[derive(Clone, Copy, Debug, PartialEq)]
struct UiFound {
    /// In pixels, `y` going down.
    rect: Rect2,
    /// The innermost scrolled area it is in.
    area: Option<usize>,
}

/// Something that scrolls: a match in it can be out of its view.
#[derive(Clone, Copy, Debug, PartialEq)]
struct UiFindArea {
    id: UiID,
    /// Where its content can be seen, in pixels.
    view: Rect2,
    parent: Option<usize>,
    scroll: UiFindScroll,
}

/// Where the scroll of an area is kept, to move it by some pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum UiFindScroll {
    /// In [`UiMemory::positions`]: the size of a pixel in the world.
    Position(Vec2),
    /// In [`UiMemory::scrolls`]: lines of `columns` elements along `axis`, each of `step` pixels.
    Lines { axis: UiAxis, step: float, columns: usize },
}

impl UiFind {
    /// How many elements are searched before and after the visible ones, in a list that only draws the visible ones.
    pub const ELEMENTS: usize = 1000;
    /// The clip of what is scrolled out while searching: a pixel far from the screen, so it is still drawn (and found).
    pub(crate) const OUT: Rect2i = Rect2i::new(Vector2::new(-1_000_000, -1_000_000), Vector2::new(1, 1));

    /// Searches `query`.
    pub fn new(query: impl Into<String>) -> Self {
        let mut find = Self {
            query: String::new(),
            needle: String::new(),
            current: 0,
            step: 0,
            expected: None,
            choose: false,
            reveal: 0,
            ask_focus: true,
            previous_focus: None,
            found: Vec::new(),
            areas: Vec::new(),
            open: Vec::new(),
        };
        find.set_query(query);
        find
    }
    /// The text searched.
    pub fn query(&self) -> &str {
        &self.query
    }
    /// Searches `query`, and goes to its first match.
    pub fn set_query(&mut self, query: impl Into<String>) -> &mut Self {
        self.query = query.into();
        self.needle = self.query.to_lowercase();
        self.choose = true;
        self
    }
    /// The number of matches in the frame.
    pub fn count(&self) -> usize {
        self.found.len()
    }
    /// The index of the current match: the one scrolled to. `None` if there is no match.
    pub fn current(&self) -> Option<usize> {
        (self.current < self.found.len()).then_some(self.current)
    }
    /// Goes to the match `step` matches after the current one (before it if it is negative), and from the last one to the first: at the
    /// end of the frame, once all the matches are known.
    pub fn go(&mut self, step: i32) -> &mut Self {
        self.step += step;
        self
    }

    pub(crate) fn is_searching(&self) -> bool {
        !self.needle.is_empty()
    }
    /// What is scrolled out is drawn too: in an area, while searching.
    pub(crate) fn is_drawing_all(&self) -> bool {
        self.is_searching() && !self.open.is_empty()
    }
    /// Asks for the focus, with its text selected.
    pub(crate) fn focus(&mut self) {
        self.ask_focus = true;
    }
    pub(crate) fn begin_frame(&mut self) {
        self.found.clear();
        self.areas.clear();
        self.open.clear();
    }
    /// What is drawn until [`Self::end_area`] is in this area.
    pub(crate) fn begin_area(&mut self, id: UiID, view: Rect2, scroll: UiFindScroll) {
        let parent = self.open.last().copied();
        self.open.push(self.areas.len());
        self.areas.push(UiFindArea { id, view, parent, scroll });
    }
    pub(crate) fn end_area(&mut self) {
        self.open.pop();
    }
    /// The matches in `line`, in bytes.
    pub(crate) fn matches(&self, line: &str) -> Vec<Range<usize>> {
        let mut matches = Vec::new();
        let mut at = 0;
        while let Some(c) = line[at..].chars().next() {
            match match_len(&line[at..], &self.needle) {
                Some(len) => {
                    matches.push(at..at + len);
                    at += len;
                }
                None => at += c.len_utf8(),
            }
        }
        matches
    }
    /// A match at `rect`, in pixels. Gives if it is the current one, `None` if it can't be seen, even by scrolling (`clip`: where it
    /// is drawn).
    pub(crate) fn add(&mut self, rect: Rect2, clip: Rect2) -> Option<bool> {
        let area = self.open.last().copied();
        if area.is_none() && !overlaps(rect, clip) {
            return None;
        }
        self.found.push(UiFound { rect, area });
        Some(self.current + 1 == self.found.len())
    }

    fn is_shown(&self, found: &UiFound) -> bool {
        self.hidden_by(found).is_none()
    }
    /// The innermost area that has `found` out of its view.
    fn hidden_by(&self, found: &UiFound) -> Option<&UiFindArea> {
        let mut area = found.area.map(|area| &self.areas[area]);
        while let Some(at) = area {
            if !holds(at.view, found.rect) {
                return Some(at);
            }
            area = at.parent.map(|parent| &self.areas[parent]);
        }
        None
    }
    /// All the texts were drawn: chooses the current match, and gives the area to scroll to show it, with by how much in pixels.
    fn end_frame(&mut self) -> Option<(UiID, UiFindScroll, Vec2)> {
        if std::mem::take(&mut self.choose) {
            self.current = self.found.iter().position(|found| self.is_shown(found)).unwrap_or(0);
            self.reveal = 6;
        }
        if let Some(expected) = self.expected.take()
            && let Some(moved) = self.found.iter().position(|found| (found.rect.center() - expected).length() < 2.)
        {
            self.current = moved;
        }
        self.current = Ord::min(self.current, self.found.len().saturating_sub(1));
        let step = std::mem::take(&mut self.step);
        if step != 0 && !self.found.is_empty() {
            self.current = (self.current as i64 + step as i64).rem_euclid(self.found.len() as i64) as usize;
            self.reveal = 6;
        }
        if self.reveal == 0 {
            return None;
        }
        self.reveal -= 1;
        let found = *self.found.get(self.current)?;
        let area = *self.hidden_by(&found)?;
        // In the middle of the view, along the sides where it is out of it.
        let mut by = found.rect.center() - area.view.center();
        let (min, max) = (area.view.pos, area.view.pos + area.view.size);
        if found.rect.pos.x >= min.x && found.rect.pos.x + found.rect.size.x <= max.x {
            by.x = 0.;
        }
        if found.rect.pos.y >= min.y && found.rect.pos.y + found.rect.size.y <= max.y {
            by.y = 0.;
        }
        self.expected = Some(found.rect.center() - by);
        Some((area.id, area.scroll, by))
    }
}

/// The length in bytes of the start of `text` that is `needle` (in lower case), whatever its case.
fn match_len(text: &str, needle: &str) -> Option<usize> {
    let mut needle = needle.chars().peekable();
    for (i, c) in text.char_indices() {
        if needle.peek().is_none() {
            return Some(i);
        }
        for lower in c.to_lowercase() {
            if needle.next() != Some(lower) {
                return None;
            }
        }
    }
    needle.peek().is_none().then_some(text.len())
}
fn overlaps(a: Rect2, b: Rect2) -> bool {
    a.pos.x < b.pos.x + b.size.x && b.pos.x < a.pos.x + a.size.x && a.pos.y < b.pos.y + b.size.y && b.pos.y < a.pos.y + a.size.y
}
/// `rect` is in `view`, or as much as it can (it is bigger): a pixel of error is fine.
fn holds(view: Rect2, rect: Rect2) -> bool {
    let along = |view: float, view_size: float, at: float, size: float| {
        if size > view_size { (at + size / 2. - view - view_size / 2.).abs() <= size / 2. } else { at >= view - 1. && at + size <= view + view_size + 1. }
    };
    along(view.pos.x, view.size.x, rect.pos.x, rect.size.x) && along(view.pos.y, view.size.y, rect.pos.y, rect.size.y)
}

impl UiMemory {
    /// Opens the search in the ui, or selects its text if it is open: `Ctrl + F`.
    pub fn open_find(&mut self) -> &mut UiFind {
        // A list open over the rest takes the keys.
        self.overlay = None;
        let focus = self.focus;
        let find = self.find.get_or_insert_with(|| UiFind { previous_focus: focus, ..UiFind::new("") });
        find.focus();
        find
    }
    /// Closes the search in the ui: the element focused before it is focused again.
    pub fn close_find(&mut self) {
        if let Some(find) = self.find.take() {
            self.unfocus();
            self.focus = find.previous_focus;
        }
    }
    /// The keys of the search, whatever is focused. Gives `true` if it takes `key`.
    pub(crate) fn find_key(&mut self, key: &KeyEvent, is_f: bool, over_ui: bool) -> bool {
        if !self.navigation.find {
            return false;
        }
        let down = key.state.is_down();
        let command = (key.modifiers.is_control() || key.modifiers.is_super()) && !key.modifiers.is_alt() && !key.modifiers.is_shift();
        if command && is_f && (over_ui || self.find.is_some()) {
            if down {
                self.open_find();
            }
            return true;
        }
        let Some(find) = &mut self.find else { return false };
        match key.code {
            KeyCode::F3 => {
                if down {
                    find.go(if key.modifiers.is_shift() { -1 } else { 1 });
                }
                true
            }
            // A popup is closed first.
            KeyCode::Escape if self.overlay.is_none() => {
                if down {
                    self.close_find();
                }
                true
            }
            _ => false,
        }
    }
}

/// The texts of the frame were all drawn: scrolls to the current match.
pub(crate) fn end_find<D: UiDrawer>(ui: &mut D, find: &mut UiFind) {
    let Some((id, scroll, by)) = find.end_frame() else { return };
    ui.with_ui(|ui| match scroll {
        UiFindScroll::Position(pixel) => *ui.memory.positions.entry(id).or_insert(Vec2::ZERO) += by * pixel,
        UiFindScroll::Lines { axis, step, columns } => {
            if let Some(scroll) = ui.memory.scrolls.get_mut(&id) {
                let lines = axis.of(by) / step.max(0.0001);
                scroll.jump_to(scroll.value.add_lines(lines, columns));
            }
        }
    });
}

/// Draws the bar of the search in the top right corner of the viewport, in pixels. Gives `false` if it was closed.
pub(crate) fn draw_find<D: UiDrawer>(ui: &mut D, find: &mut UiFind, viewport: Rect2, screen: Rect2i) -> bool {
    let style = ui.ui_style();
    let id = UiID(UiID::hash_hint("find"));
    let padding = ui.ui_world(&UiVec::splat(style.padding));
    let height = ui.ui_world(&style.field.size).y;
    let caption = ui.ui_world(&style.text.caption);
    let count = ui.text_size("0000 / 0000", caption).x;
    let buttons = height * 3.;
    let room = viewport.size.x - padding.x * 6. - count - buttons;
    let field = (ui.ui_world(&style.popup.width) * 1.4).min(room).max(height);
    let size = vec2(field + count + buttons + padding.x * 4., height + padding.y * 2.);
    let rect = Rect2::new(vec2(viewport.pos.x + viewport.size.x - size.x - padding.x, viewport.pos.y + padding.y), size);
    let part = |x: float, width: float| Rect2::new(vec2(rect.pos.x + x, rect.pos.y + padding.y), vec2(width, height));

    // A click on it doesn't go through it, and keeps the focus.
    let whole = UiAlloc { id, outer: rect, rect, clip: ui.ui_clip_of(rect, screen), align: None };
    ui.ui_interact(&whole, UiSense { keep_focus: true, ..UiSense::BLOCK });
    let mut bar = ui.ui_push_container(UiContainer::new(id, rect, UiAxis::X, false, whole.clip));
    bar.ui_paint(|theme, ui, style| theme.popup(ui, style, rect, None));

    let field_id = id.child_hint(UiID::hash_hint("field"));
    if std::mem::take(&mut find.ask_focus) {
        let mut edit = UiTextEdit::new(field_id, &find.query);
        edit.select_all(&find.query);
        bar.with_ui(|ui| {
            ui.memory.focus_clicked(field_id);
            ui.memory.edit = Some(edit);
        });
    }
    bar.ui_id("field").ui_place_next(part(padding.x, field));
    let mut query = std::mem::take(&mut find.query);
    let edited = UiTextInput::search().with_placeholder("Find").with_size(UiVec::ZERO).show(&mut *bar, &mut query).value;
    match edited.changed {
        true => _ = find.set_query(query),
        false => find.query = query,
    }
    if edited.submitted {
        find.go(if bar.ui_input().modifiers.is_shift() { -1 } else { 1 });
    }

    let look = bar.ui_look(&whole);
    // "3 / 12".
    if find.is_searching() {
        let total = find.count();
        let count_rect = part(padding.x * 2. + field, count);
        let text = bar.ui_str(ui_format!("{} / {}", if total == 0 { 0 } else { find.current + 1 }, total));
        bar.with_ui_str(text, |bar, text| {
            let pos = vec2(count_rect.center().x - bar.text_size(text, caption).x / 2., text_top(bar, count_rect.center().y, caption, false));
            bar.ui_paint(|theme, ui, style| theme.hint_text(ui, style, &look, text, pos, caption));
        });
    }

    let mut open = true;
    for (i, name) in ["previous", "next", "close"].into_iter().enumerate() {
        let rect = part(padding.x * 3. + field + count + i as float * height, height);
        let button = UiAlloc { id: id.child_hint(UiID::hash_hint(name)), outer: rect, rect, clip: bar.ui_clip_of(rect, whole.clip), align: None };
        let interaction = bar.ui_interact(&button, UiSense::KEY);
        bar.ui_cursor_over(&interaction, UiCursor::Pointer);
        if interaction.is_clicked() {
            match i {
                0 => _ = find.go(-1),
                1 => _ = find.go(1),
                _ => open = false,
            }
        }
        let look = interaction.look;
        bar.ui_paint(|theme, ui, style| {
            if look.hover > 0. || look.active {
                theme.button(ui, style, &look, rect.crop_margin_intersect(rect.size * 0.08));
            }
            let (c, r) = (rect.center(), height * 0.16);
            let thickness = ui.ui_world(&style.line) * 1.4;
            let color = style.color.text_dim.lerp(style.color.text, look.hover);
            let up = if i == 0 { r * 0.5 } else { -r * 0.5 };
            if i < 2 {
                ui.stroke_path(&[c + vec2(-r, up), c + vec2(0., -up), c + vec2(r, up)], false, thickness, 0., color);
            } else {
                ui.stroke_path(&[c + vec2(-r, -r), c + vec2(r, r)], false, thickness, 0., color);
                ui.stroke_path(&[c + vec2(-r, r), c + vec2(r, -r)], false, thickness, 0., color);
            }
        });
    }
    open
}

#[cfg(test)]
mod tests {
    use super::*;
    use hexga_utils::button::prelude::*;

    fn key(code: KeyCode, text: &str, modifiers: KeyModifiersFlags) -> AppEventAction {
        AppEventAction::Key(KeyEvent {
            code,
            key: Key::Text(text.into()),
            text: None,
            state: ButtonState::Down,
            repeat: ButtonRepeat::NotRepeated,
            modifiers,
            location: KeyLocation::Standard,
        })
    }

    #[test]
    fn matches_whatever_the_case() {
        let find = UiFind::new("éT");
        assert_eq!(find.matches("L'ÉTÉ, l'été"), [2..5, 11..14]);
        assert_eq!(UiFind::new("aa").matches("aaaaa"), [0..2, 2..4]);
        assert!(UiFind::new("save").matches("sav").is_empty());
    }

    #[test]
    fn goes_around_and_scrolls_to_the_current_match() {
        let mut find = UiFind::new("a");
        let view = rect2(0., 0., 100., 100.);
        find.begin_area(UiID(1), view, UiFindScroll::Position(Vec2::ONE));
        assert_eq!(find.add(rect2(0., 300., 10., 10.), view), Some(true));
        assert_eq!(find.add(rect2(0., 50., 10., 10.), view), Some(false));
        find.end_area();
        // Out of an area, it can't be scrolled to.
        assert_eq!(find.add(rect2(0., 300., 10., 10.), view), None);
        // The first one that can be seen.
        assert_eq!(find.end_frame(), None);
        assert_eq!((find.current(), find.count()), (Some(1), 2));
        find.go(1);
        assert_eq!(find.end_frame(), Some((UiID(1), UiFindScroll::Position(Vec2::ONE), vec2(0., 255.))));
        assert_eq!(find.current(), Some(0));
        // Scrolled there: other matches may be found before it.
        find.begin_frame();
        find.begin_area(UiID(1), view, UiFindScroll::Position(Vec2::ONE));
        find.add(rect2(0., -80., 10., 10.), view);
        find.add(rect2(0., 45., 10., 10.), view);
        assert_eq!((find.end_frame(), find.current()), (None, Some(1)));
        find.go(1);
        find.end_frame();
        assert_eq!(find.current(), Some(0));
    }

    #[test]
    fn the_keys_open_and_close_it() {
        let mut memory = UiMemory::new();
        let ctrl_f = key(KeyCode::F, "f", KeyModifiersFlags::Control);
        // No ui: it is for the app.
        assert!(!memory.consumes(&ctrl_f));
        memory.begin_frame(0.);
        memory.interact(UiID(7), rect2(0., 0., 10., 10.), UiSense::CLICK, 0.);
        memory.focus = Some(UiID(7));
        assert!(memory.consumes(&ctrl_f));
        assert!(memory.find.is_some());
        memory.focus = Some(UiID(8));
        assert!(memory.consumes(&key(KeyCode::Escape, "", KeyModifiersFlags::EMPTY)));
        assert_eq!((memory.find.is_none(), memory.focus), (true, Some(UiID(7))));
        memory.navigation.find = false;
        assert!(!memory.consumes(&ctrl_f));
    }
}

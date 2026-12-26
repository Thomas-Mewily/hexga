//! [`UiTextEdit`]: the editing of a text, without drawing it: its cursor, its selection and its history.
use super::*;
use std::ops::Range;

/// What a text accepts when it is edited (see [`UiTextEdit::apply`]).
#[derive(Clone, Copy, Debug)]
pub struct UiTextRules {
    /// `Enter` goes to the next line. Else `Enter` submits the text, and the arrows up and down move the focus.
    pub multiline: bool,
    /// The most chars it holds.
    pub max_chars: Option<usize>,
    /// The chars it accepts: ex: only the digits for a number. `None`: every char (but the control ones).
    pub filter: Option<fn(char) -> bool>,
    /// It can be selected and copied, but not changed.
    pub read_only: bool,
}
impl UiTextRules {
    pub const DEFAULT: Self = Self { multiline: false, max_chars: None, filter: None, read_only: false };
}
impl Default for UiTextRules {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// What [`UiTextEdit::apply`] did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiTextChange {
    /// The text changed.
    pub changed: bool,
    /// `Enter` was pressed in a text on one line.
    pub submitted: bool,
    /// The cursor or the selection moved.
    pub moved: bool,
    /// A text to put in the clipboard (copied or cut).
    pub copied: Option<String>,
    /// The arrows up and down of a text on one line: the focus moves.
    pub navigate: Option<UiDirection>,
}

/// The editing of the focused text ([`UiTextInput`]): its cursor and its selection (in bytes, always on the boundary of a
/// char), its scroll, and its history to undo. Kept by the ui ([`UiMemory::edit`]) for the focused text only.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiTextEdit {
    /// The text input it edits.
    pub id: UiID,
    /// Where the next char goes, in bytes.
    pub cursor: usize,
    /// The other end of the selection, in bytes: the selection is between it and the cursor. Nothing is selected when it is the
    /// cursor.
    pub anchor: usize,
    /// How much the text is scrolled, in the world: the cursor stays in view.
    pub scroll: Vec2,
    /// When the cursor moved, in seconds: it blinks after a moment.
    pub moved: float,
    /// The texts before each change, with their cursor: to undo them.
    undo: Vec<(String, usize)>,
    redo: Vec<(String, usize)>,
    /// The last change typed chars: the next ones go in the same change of the history.
    typing: bool,
}

impl UiTextEdit {
    /// The cursor at the end of `text`.
    pub fn new(id: UiID, text: &str) -> Self {
        Self { id, cursor: text.len(), anchor: text.len(), ..Default::default() }
    }

    /// The selected bytes.
    pub fn selection(&self) -> Range<usize> {
        Ord::min(self.cursor, self.anchor)..Ord::max(self.cursor, self.anchor)
    }
    pub fn has_selection(&self) -> bool {
        self.cursor != self.anchor
    }
    /// The selected part of `text`.
    pub fn selected<'a>(&self, text: &'a str) -> &'a str {
        text.get(self.selection()).unwrap_or("")
    }
    /// Selects all of `text`.
    pub fn select_all(&mut self, text: &str) {
        self.anchor = 0;
        self.cursor = text.len();
    }
    /// Keeps the cursor and the selection in `text`, on the boundaries of its chars: after `text` changed elsewhere.
    pub fn clamp(&mut self, text: &str) {
        let fix = |at: usize| {
            let mut at = Ord::min(at, text.len());
            while !text.is_char_boundary(at) {
                at -= 1;
            }
            at
        };
        self.cursor = fix(self.cursor);
        self.anchor = fix(self.anchor);
    }
    /// Places the cursor at `at` (in bytes), selecting from the anchor if `select`.
    pub fn set_cursor(&mut self, at: usize, select: bool) {
        self.cursor = at;
        if !select {
            self.anchor = at;
        }
        self.typing = false;
    }

    /// The start of the char before `at`.
    fn prev_char(text: &str, at: usize) -> usize {
        text[..at].char_indices().next_back().map_or(0, |(i, _)| i)
    }
    /// The end of the char after `at`.
    fn next_char(text: &str, at: usize) -> usize {
        text[at..].chars().next().map_or(at, |c| at + c.len_utf8())
    }
    fn is_word(c: char) -> bool {
        c.is_alphanumeric() || c == '_'
    }
    /// The start of the word before `at` (the spaces before it are skipped).
    pub fn prev_word(text: &str, at: usize) -> usize {
        let mut chars = text[..at].char_indices().rev().peekable();
        while chars.next_if(|(_, c)| !Self::is_word(*c)).is_some() {}
        let mut start = chars.peek().map_or(0, |(i, _)| *i);
        for (i, c) in chars {
            if !Self::is_word(c) {
                break;
            }
            start = i;
        }
        start
    }
    /// The end of the word after `at` (the spaces before it are skipped).
    pub fn next_word(text: &str, at: usize) -> usize {
        let mut end = at;
        let mut chars = text[at..].char_indices().peekable();
        while let Some((i, c)) = chars.next_if(|(_, c)| !Self::is_word(*c)) {
            end = at + i + c.len_utf8();
        }
        for (i, c) in chars {
            if !Self::is_word(c) {
                break;
            }
            end = at + i + c.len_utf8();
        }
        end
    }
    /// The start of the line of `at`.
    pub fn line_start(text: &str, at: usize) -> usize {
        text[..at].rfind('\n').map_or(0, |i| i + 1)
    }
    /// The end of the line of `at` (before its `\n`).
    pub fn line_end(text: &str, at: usize) -> usize {
        text[at..].find('\n').map_or(text.len(), |i| at + i)
    }

    /// Saves `text` before a change, to undo it.
    fn save(&mut self, text: &str, typing: bool) {
        if !(typing && self.typing) {
            self.undo.push((text.to_string(), self.cursor));
            if self.undo.len() > 100 {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
        self.typing = typing;
    }

    /// Replaces the selection by `insert` (only the chars it accepts, until it is full). `true` if it changed.
    pub fn insert(&mut self, text: &mut String, insert: &str, rules: &UiTextRules) -> bool {
        if rules.read_only {
            return false;
        }
        let range = self.selection();
        let kept = text.chars().count() - text[range.clone()].chars().count();
        let room = rules.max_chars.map_or(usize::MAX, |max| max.saturating_sub(kept));
        let accepted = |c: &char| !c.is_control() || (*c == '\n' && rules.multiline) || *c == '\t';
        let accepted: String = insert
            .chars()
            .map(|c| if c == '\r' { '\n' } else { c })
            .filter(accepted)
            .filter(|c| *c == '\n' || rules.filter.is_none_or(|filter| filter(*c)))
            .take(room)
            .collect();
        if accepted.is_empty() && range.is_empty() {
            return false;
        }
        self.save(text, accepted.chars().all(|c| !c.is_whitespace()) && range.is_empty());
        text.replace_range(range.clone(), &accepted);
        self.cursor = range.start + accepted.len();
        self.anchor = self.cursor;
        true
    }
    /// Deletes the selection, or what is between the cursor and `to`. `true` if it changed.
    fn delete_to(&mut self, text: &mut String, to: usize, rules: &UiTextRules) -> bool {
        if rules.read_only {
            return false;
        }
        let range = if self.has_selection() { self.selection() } else { Ord::min(self.cursor, to)..Ord::max(self.cursor, to) };
        if range.is_empty() {
            return false;
        }
        self.save(text, false);
        text.replace_range(range.clone(), "");
        self.cursor = range.start;
        self.anchor = range.start;
        true
    }

    /// Goes back to the text before the last change. `true` if there was one.
    pub fn undo(&mut self, text: &mut String) -> bool {
        let Some((old, cursor)) = self.undo.pop() else {
            return false;
        };
        self.redo.push((std::mem::replace(text, old), self.cursor));
        self.set_cursor(Ord::min(cursor, text.len()), false);
        self.clamp(text);
        true
    }
    /// Does again the last change undone. `true` if there was one.
    pub fn redo(&mut self, text: &mut String) -> bool {
        let Some((new, cursor)) = self.redo.pop() else {
            return false;
        };
        self.undo.push((std::mem::replace(text, new), self.cursor));
        self.set_cursor(Ord::min(cursor, text.len()), false);
        self.clamp(text);
        true
    }

    /// Edits `text` with the keys of a frame (and the copy, cut, undo and redo of `input`).
    pub fn apply(&mut self, text: &mut String, keys: &[UiKeyPress], input: &UiInput, rules: &UiTextRules) -> UiTextChange {
        self.clamp(text);
        let mut change = UiTextChange::default();
        let (cursor, anchor) = (self.cursor, self.anchor);
        if (input.copy || input.cut) && self.has_selection() {
            change.copied = Some(self.selected(text).to_string());
            if input.cut {
                change.changed |= self.delete_to(text, self.cursor, rules);
            }
        }
        if input.undo {
            change.changed |= !rules.read_only && self.undo(text);
        }
        if input.redo {
            change.changed |= !rules.read_only && self.redo(text);
        }
        for key in keys {
            let select = key.modifiers.is_shift();
            let word = key.modifiers.is_control() || key.modifiers.is_alt();
            match key.code {
                KeyCode::Left => {
                    let at = if self.has_selection() && !select { self.selection().start } else if word { Self::prev_word(text, self.cursor) } else { Self::prev_char(text, self.cursor) };
                    self.set_cursor(at, select);
                }
                KeyCode::Right => {
                    let at = if self.has_selection() && !select { self.selection().end } else if word { Self::next_word(text, self.cursor) } else { Self::next_char(text, self.cursor) };
                    self.set_cursor(at, select);
                }
                KeyCode::Up | KeyCode::Down if !rules.multiline => {
                    change.navigate = Some(if key.code == KeyCode::Up { UiDirection::Up } else { UiDirection::Down });
                }
                KeyCode::Up | KeyCode::Down => {
                    // The same column (in chars) on the line above or below.
                    let start = Self::line_start(text, self.cursor);
                    let column = text[start..self.cursor].chars().count();
                    let line = if key.code == KeyCode::Up {
                        (start > 0).then(|| Self::line_start(text, start - 1))
                    } else {
                        let end = Self::line_end(text, self.cursor);
                        (end < text.len()).then_some(end + 1)
                    };
                    let at = match line {
                        Some(line) => {
                            let end = Self::line_end(text, line);
                            text[line..end].char_indices().nth(column).map_or(end, |(i, _)| line + i)
                        }
                        None if key.code == KeyCode::Up => 0,
                        None => text.len(),
                    };
                    self.set_cursor(at, select);
                }
                KeyCode::Home => {
                    let at = if word || !rules.multiline { 0 } else { Self::line_start(text, self.cursor) };
                    self.set_cursor(at, select);
                }
                KeyCode::End => {
                    let at = if word || !rules.multiline { text.len() } else { Self::line_end(text, self.cursor) };
                    self.set_cursor(at, select);
                }
                KeyCode::A if key.modifiers.is_control() || key.modifiers.is_super() => self.select_all(text),
                KeyCode::Backspace | KeyCode::NumpadBackspace => {
                    let to = if word { Self::prev_word(text, self.cursor) } else { Self::prev_char(text, self.cursor) };
                    change.changed |= self.delete_to(text, to, rules);
                }
                KeyCode::Delete => {
                    let to = if word { Self::next_word(text, self.cursor) } else { Self::next_char(text, self.cursor) };
                    change.changed |= self.delete_to(text, to, rules);
                }
                KeyCode::Enter | KeyCode::NumpadEnter if rules.multiline => change.changed |= self.insert(text, "\n", rules),
                KeyCode::Enter | KeyCode::NumpadEnter => change.submitted = true,
                _ => {
                    let control = (key.modifiers.is_control() && !key.modifiers.is_alt()) || key.modifiers.is_super();
                    if let Some(typed) = &key.text
                        && !control
                    {
                        change.changed |= self.insert(text, typed, rules);
                    }
                }
            }
        }
        change.moved = change.changed || self.cursor != cursor || self.anchor != anchor;
        change
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(text: &str) -> UiKeyPress {
        UiKeyPress::text(text)
    }
    fn key(code: KeyCode, modifiers: KeyModifiersFlags) -> UiKeyPress {
        UiKeyPress { modifiers, ..UiKeyPress::key(code) }
    }

    #[test]
    fn typing_and_deleting() {
        let mut text = String::from("héllo");
        let mut edit = UiTextEdit::new(UiID(1), &text);
        let input = UiInput::default();
        let rules = UiTextRules::DEFAULT;
        edit.apply(&mut text, &[typed(" wörld")], &input, &rules);
        assert_eq!(text, "héllo wörld");
        edit.apply(&mut text, &[key(KeyCode::Backspace, KeyModifiersFlags::Control)], &input, &rules);
        assert_eq!(text, "héllo ");
        edit.apply(&mut text, &[key(KeyCode::Home, KeyModifiersFlags::EMPTY), key(KeyCode::Right, KeyModifiersFlags::Shift), key(KeyCode::Right, KeyModifiersFlags::Shift)], &input, &rules);
        assert_eq!(edit.selected(&text), "hé");
        edit.apply(&mut text, &[typed("H")], &input, &rules);
        assert_eq!(text, "Hllo ");
        assert!(edit.undo(&mut text));
        assert_eq!(text, "héllo ");
        assert!(edit.redo(&mut text));
        assert_eq!(text, "Hllo ");
    }

    #[test]
    fn the_rules_filter_what_is_typed() {
        let mut text = String::from("12");
        let mut edit = UiTextEdit::new(UiID(1), &text);
        let rules = UiTextRules { max_chars: Some(4), filter: Some(|c| c.is_ascii_digit()), ..UiTextRules::DEFAULT };
        let change = edit.apply(&mut text, &[typed("3a45678"), key(KeyCode::Enter, KeyModifiersFlags::EMPTY)], &UiInput::default(), &rules);
        assert_eq!(text, "1234");
        assert!(change.submitted);
    }

    #[test]
    fn words_and_lines() {
        let text = "let foo = bar;\nbaz";
        assert_eq!(UiTextEdit::prev_word(text, 9), 4);
        assert_eq!(UiTextEdit::next_word(text, 3), 7);
        assert_eq!(UiTextEdit::line_start(text, 16), 15);
        assert_eq!(UiTextEdit::line_end(text, 2), 14);
        let mut text = String::from("abc\nde");
        let mut edit = UiTextEdit::new(UiID(1), &text);
        let rules = UiTextRules { multiline: true, ..UiTextRules::DEFAULT };
        edit.apply(&mut text, &[key(KeyCode::Up, KeyModifiersFlags::EMPTY)], &UiInput::default(), &rules);
        assert_eq!(edit.cursor, 2);
    }
}

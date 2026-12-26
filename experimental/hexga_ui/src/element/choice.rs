use super::*;
use std::collections::{BTreeSet, HashSet};
use std::hash::BuildHasher;

/// What is picked among some values of type `T`: its type says how many can be.
///
/// | State | Picked |
/// |---|---|
/// | `T` | always one |
/// | `Option<T>` | none or one |
/// | `Vec<T>`, `BTreeSet<T>`, `HashSet<T>`, some flags... | any number |
///
/// The state of a [`UiChoice`] and of [`UiSections`].
pub trait UiPick<T> {
    /// Several values can be picked.
    const MANY: bool;
    /// Nothing can be picked.
    const NONE: bool;

    fn is_picked(&self, value: &T) -> bool;
    /// The number of values picked.
    fn picked_len(&self) -> usize;
    /// Picks `value`: with the others when several can be, else instead of the previous one.
    fn pick(&mut self, value: &T);
    /// `value` isn't picked anymore. Nothing changes if one must be.
    fn unpick(&mut self, value: &T);
    /// Nothing is picked anymore. Nothing changes if one must be.
    fn unpick_all(&mut self);

    /// What a click on `value` does, the same whatever the look.
    ///
    /// - It switches to `value`: the others aren't picked anymore.
    /// - On the only one picked: it isn't anymore, when nothing can be picked.
    /// - `add` (a `Shift` + click) when several can be picked: only `value` changes, the others stay.
    fn click(&mut self, value: &T, add: bool) {
        let picked = self.is_picked(value);
        if picked && Self::NONE && ((add && Self::MANY) || self.picked_len() <= 1) {
            self.unpick(value);
        } else if add && Self::MANY {
            self.pick(value);
        } else {
            self.unpick_all();
            self.pick(value);
        }
    }
}
impl<T: Clone + PartialEq> UiPick<T> for T {
    const MANY: bool = false;
    const NONE: bool = false;
    fn is_picked(&self, value: &T) -> bool {
        self == value
    }
    fn picked_len(&self) -> usize {
        1
    }
    fn pick(&mut self, value: &T) {
        self.clone_from(value);
    }
    fn unpick(&mut self, _: &T) {}
    fn unpick_all(&mut self) {}
}
impl<T: Clone + PartialEq> UiPick<T> for Option<T> {
    const MANY: bool = false;
    const NONE: bool = true;
    fn is_picked(&self, value: &T) -> bool {
        self.as_ref() == Some(value)
    }
    fn picked_len(&self) -> usize {
        self.is_some() as usize
    }
    fn pick(&mut self, value: &T) {
        *self = Some(value.clone());
    }
    fn unpick(&mut self, value: &T) {
        if self.is_picked(value) {
            *self = None;
        }
    }
    fn unpick_all(&mut self) {
        *self = None;
    }
}
impl<T: Clone + PartialEq> UiPick<T> for Vec<T> {
    const MANY: bool = true;
    const NONE: bool = true;
    fn is_picked(&self, value: &T) -> bool {
        self.iter().any(|picked| picked == value)
    }
    fn picked_len(&self) -> usize {
        self.len()
    }
    fn pick(&mut self, value: &T) {
        if !self.is_picked(value) {
            self.push(value.clone());
        }
    }
    fn unpick(&mut self, value: &T) {
        self.retain(|picked| picked != value);
    }
    fn unpick_all(&mut self) {
        self.clear();
    }
}
impl<T: Clone + Ord> UiPick<T> for BTreeSet<T> {
    const MANY: bool = true;
    const NONE: bool = true;
    fn is_picked(&self, value: &T) -> bool {
        self.contains(value)
    }
    fn picked_len(&self) -> usize {
        self.len()
    }
    fn pick(&mut self, value: &T) {
        self.insert(value.clone());
    }
    fn unpick(&mut self, value: &T) {
        self.remove(value);
    }
    fn unpick_all(&mut self) {
        self.clear();
    }
}
impl<T: Clone + Eq + Hash, S: BuildHasher> UiPick<T> for HashSet<T, S> {
    const MANY: bool = true;
    const NONE: bool = true;
    fn is_picked(&self, value: &T) -> bool {
        self.contains(value)
    }
    fn picked_len(&self) -> usize {
        self.len()
    }
    fn pick(&mut self, value: &T) {
        self.insert(value.clone());
    }
    fn unpick(&mut self, value: &T) {
        self.remove(value);
    }
    fn unpick_all(&mut self) {
        self.clear();
    }
}

/// Some values picked among others, each one with its name. The code says what can be picked and the type of the state how many
/// ([`UiPick`]). A [`UiChoiceLook`] says how it is shown: radios, tabs, chips, a combo box...
///
/// A click switches to a value, `Shift` + click adds it to the others or removes it (see [`UiPick::click`]).
///
/// ```ignore
/// const VIEWS: &[(View, &str)] = &[(View::List, "List"), (View::Grid, "Grid"), (View::Map, "Map")];
/// // Always one, shown like the style says.
/// ui.ui_choice(&mut view, VIEWS);
/// // Any number: a `Vec<View>`. A plain click adds, like some tags.
/// UiChoice::new(VIEWS).with_look(UiChoiceLook::Chip).with_add(true).show(ui, &mut views);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiChoice<'a, T, L = &'a str> {
    /// The values that can be picked, and their names.
    pub choices: &'a [(T, L)],
    /// `None`: the one of the style ([`UiLooks::choice`]).
    pub look: Option<UiChoiceLook>,
    /// A click does what a `Shift` + click does: the others stay picked. For some tags, some filters...
    pub add: bool,
}
impl<'a, T, L> UiChoice<'a, T, L> {
    pub const fn new(choices: &'a [(T, L)]) -> Self {
        Self { choices, look: None, add: false }
    }
    pub const fn with_look(self, look: UiChoiceLook) -> Self {
        Self { look: Some(look), ..self }
    }
    pub const fn with_add(self, add: bool) -> Self {
        Self { add, ..self }
    }

    /// Draws it, and changes `state` when a value is clicked. Gives `true` when it changed.
    pub fn show<D: UiDrawer, S: UiPick<T>>(&self, ui: &mut D, state: &mut S) -> UiOutput<bool>
    where
        L: std::fmt::Display,
    {
        let look = ui.ui_look_of(self.look);
        let names = UiNames { names: self.choices, groups: &[], look, many: S::MANY, actions: 0 };
        let clicked = names.show(ui, |value| state.is_picked(value), |_, _| {});
        let add = self.add || ui.ui_input().modifiers.is_shift();
        clicked.map(|clicked| pick_clicked(state, self.choices, clicked, add))
    }
}

/// A click on the name `clicked`. Gives `true` when it changed the state.
pub(crate) fn pick_clicked<T, L, S: UiPick<T>>(state: &mut S, names: &[(T, L)], clicked: Option<usize>, add: bool) -> bool {
    let Some((value, _)) = clicked.and_then(|index| names.get(index)) else {
        return false;
    };
    let before = (state.is_picked(value), state.picked_len());
    state.click(value, add);
    before != (state.is_picked(value), state.picked_len())
}

/// The names of a [`UiChoice`], or of some [`UiSections`]: they only give the one clicked.
pub(crate) struct UiNames<'a, T, L> {
    pub names: &'a [(T, L)],
    /// A title before the name of this index. Only in a list.
    pub groups: &'a [(usize, &'a str)],
    pub look: UiChoiceLook,
    pub many: bool,
    /// The number of square spaces kept at the end of each row of a list, for small buttons.
    pub actions: usize,
}
impl<T, L: std::fmt::Display> UiNames<'_, T, L> {
    /// `action` draws in the space kept at the end of a row of a list.
    pub fn show<D: UiDrawer>(&self, ui: &mut D, picked: impl Fn(&T) -> bool, action: impl FnMut(&mut D, &T)) -> UiOutput<Option<usize>> {
        match self.look {
            UiChoiceLook::Mark => self.marks(ui, picked),
            UiChoiceLook::Button => self.lines(ui, UiToggleLook::Button, picked),
            UiChoiceLook::Tab => self.lines(ui, UiToggleLook::Tab, picked),
            UiChoiceLook::Chip => self.lines(ui, UiToggleLook::Chip, picked),
            UiChoiceLook::List => self.list(ui, picked, action),
            UiChoiceLook::Combo => self.combo(ui, picked),
            UiChoiceLook::Arrows => self.arrows(ui, picked),
        }
    }

    fn marks<D: UiDrawer>(&self, ui: &mut D, picked: impl Fn(&T) -> bool) -> UiOutput<Option<usize>> {
        let style = ui.ui_style();
        let row = ui.ui_world(&style.toggle.size).max(ui.ui_world(&style.text.body)) + ui.ui_world(&style.margin.y) * style.margin_coef * 2.;
        // The marks have their own margins.
        ui.ui_set_margin_coef(0.);
        let mut column = ui.ui_container(UiVec::new(UiFloat::ZERO, UiFloat::value((row * self.names.len() as float).max(0.0001))), UiSeparatorAxis::Y);
        let (id, rect) = (column.id(), column.rect());
        let mut clicked = None;
        for (index, (value, name)) in self.names.iter().enumerate() {
            if toggle(&mut *column, UiToggleLook::Mark, !self.many, picked(value), name) {
                clicked = Some(index);
            }
        }
        drop(column);
        UiOutput::new(clicked, id, rect)
    }

    /// Side by side, on as many lines as it takes.
    fn lines<D: UiDrawer>(&self, ui: &mut D, kind: UiToggleLook, picked: impl Fn(&T) -> bool) -> UiOutput<Option<usize>> {
        let style = ui.ui_style();
        let gap = if kind == UiToggleLook::Chip { ui.ui_world(&style.margin.x) * style.margin_coef * 2. } else { 0. };
        let next = ui.with_ui(|ui| ui.layout.next);
        let wide = match (next.rect, next.size) {
            (Some(rect), _) => rect.size.x,
            (None, Some(size)) if ui.ui_world(&size).x > 0. => ui.ui_world(&size).x,
            _ => ui.ui_remaining().size.x,
        };
        let wide = wide - ui.ui_world(&style.margin.x) * style.margin_coef * 2.;
        // The place of each name, from the top left.
        let (mut x, mut y, mut line) = (0., 0., 0.);
        let mut places = Vec::with_capacity(self.names.len());
        for (_, name) in self.names {
            let label = UiText::new(ui.ui_str(name));
            let size = toggle_kind_size(ui, kind, Some(&label));
            let size = ui.ui_world(&size);
            if x > 0. && x + size.x > wide + 1e-4 {
                (x, y) = (0., y + line + gap);
            }
            places.push((vec2(x, y), size));
            x += size.x + gap;
            line = size.y;
        }
        let height = (y + line).max(0.0001);
        let mut container = ui.ui_container(UiVec::new(UiFloat::ZERO, UiFloat::value(height)), UiSeparatorAxis::X);
        let (id, rect) = (container.id(), container.rect());
        let y_up = container.ui_current().y_up;
        let mut clicked = None;
        for (index, ((value, name), (at, size))) in self.names.iter().zip(places).enumerate() {
            let top = if y_up { rect.pos.y + rect.size.y - at.y - size.y } else { rect.pos.y + at.y };
            container.ui_place_next(Rect2::new(vec2(rect.pos.x + at.x, top), size));
            if toggle(&mut *container, kind, !self.many, picked(value), name) {
                clicked = Some(index);
            }
        }
        drop(container);
        UiOutput::new(clicked, id, rect)
    }

    /// The height of a list, and the width its names need, in the world.
    pub fn list_size<D: UiDrawer>(&self, ui: &mut D) -> Vec2 {
        let style = ui.ui_style();
        let item = ui.ui_world(&style.list.item);
        let text_size = ui.ui_world(&style.text.body);
        let mut width: float = 0.;
        for (_, name) in self.names {
            let name = ui.ui_str(name);
            width = width.max(ui.with_ui_str(name, |ui, name| ui.text_size(name, text_size).x));
        }
        for (_, group) in self.groups {
            width = width.max(ui.ui_text_size(group, UiTextKind::Caption).x);
        }
        let padding = ui.ui_world(&style.button.padding.x);
        vec2(width + padding * 2. + item * self.actions as float, item * (self.names.len() + self.groups.len()) as float)
    }

    fn list<D: UiDrawer>(&self, ui: &mut D, picked: impl Fn(&T) -> bool, mut action: impl FnMut(&mut D, &T)) -> UiOutput<Option<usize>> {
        let height = self.list_size(ui).y.max(0.0001);
        let style = ui.ui_style();
        let y_up = ui.ui_current().y_up;
        let padding = ui.ui_world(&style.button.padding.x);
        let text_size = ui.ui_world(&style.text.body);
        let mut column = ui.ui_container(UiVec::new(UiFloat::ZERO, UiFloat::value(height)), UiSeparatorAxis::Y);
        let (id, rect) = (column.id(), column.rect());
        let row_size = UiVec::new(UiFloat::ZERO, style.list.item);
        let mut clicked = None;
        for (index, (value, name)) in self.names.iter().enumerate() {
            for (_, group) in self.groups.iter().filter(|(before, _)| *before == index) {
                column.ui_id(("group", index)).ui_set_margin_coef(0.);
                let alloc = column.ui_alloc(row_size);
                draw_content(&mut *column, alloc.id, alloc.rect.crop_margin_intersect(vec2(padding * 0.5, 0.)), alloc.clip, UiAlign::LEFT, &UiText::caption(*group));
            }
            column.ui_id(("name", index)).ui_set_margin_coef(0.);
            let row = column.ui_alloc(row_size);
            let actions = row.rect.size.y * self.actions as float;
            // A click on an action isn't a click on the name.
            let rect = Rect2::new(row.rect.pos, vec2((row.rect.size.x - actions).max(0.), row.rect.size.y));
            let alloc = UiAlloc { rect, clip: column.ui_clip_of(rect, row.clip), ..row };
            let interaction = column.ui_interact(&alloc, UiSense::CLICK);
            column.ui_cursor_over(&interaction, UiCursor::Pointer);
            if interaction.is_clicked() {
                clicked = Some(index);
            }
            if row.is_visible() {
                let (look, selected) = (interaction.look, picked(value));
                let mut clip = column.ui_clip(row.clip);
                clip.ui_paint(|theme, ui, style| theme.list_item(ui, style, &look, row.rect, selected));
                let mut clip = clip.ui_clip(alloc.clip);
                let label = clip.ui_str(name);
                clip.with_ui_str(label, |clip, label| {
                    let pos = vec2(rect.pos.x + padding, text_top(&*clip, rect.center().y, text_size, y_up));
                    clip.ui_paint(|theme, ui, style| theme.text(ui, style, &look, UiTextKind::Body, label, pos, text_size));
                });
            }
            if self.actions > 0 {
                let mut end = actions_container(&mut *column, &row, actions, y_up);
                action(&mut *end, value);
            }
        }
        drop(column);
        UiOutput::new(clicked, id, rect)
    }

    fn combo<D: UiDrawer>(&self, ui: &mut D, picked: impl Fn(&T) -> bool) -> UiOutput<Option<usize>> {
        let text = self.picked_text(ui, &picked);
        let size = ui.ui_style().field.size;
        combo_button(ui, size, text, |ui| {
            let mut selected = None;
            let items = self.names.iter().enumerate().map(|(index, (value, name))| {
                let picked = picked(value);
                if picked && !self.many {
                    selected = Some(index);
                }
                let name = ui.ui_str(name);
                let label = ui.with_ui(|ui| ui.get_ui_str(&name).to_string());
                UiOverlayItem { label, enabled: true, checked: self.many.then_some(picked), ..Default::default() }
            });
            let items = items.collect();
            (items, selected)
        })
    }

    fn arrows<D: UiDrawer>(&self, ui: &mut D, picked: impl Fn(&T) -> bool) -> UiOutput<Option<usize>> {
        let text = self.picked_text(ui, &picked);
        let current = self.names.iter().position(|(value, _)| picked(value));
        let style = ui.ui_style();
        let alloc = ui.ui_alloc(style.field.size);
        let (id, rect) = (alloc.id, alloc.rect);
        // Focused as a whole: left and right change it.
        let interaction = ui.ui_interact(&alloc, UiSense::PAGES);
        let side = rect.size.y.min(rect.size.x / 2.);
        let len = self.names.len();
        let mut clicked = None;
        for (before, x) in [(true, rect.pos.x), (false, rect.pos.x + rect.size.x - side)] {
            let button = Rect2::new(vec2(x, rect.pos.y), vec2(side, rect.size.y));
            let (button, pressed) = part_to_click(ui, &alloc, id.child(before as u32), button, len > 0);
            if button.is_visible() {
                let (look, c, h) = (pressed.look, button.rect.center(), side * 0.15 * if before { -1. } else { 1. });
                let mut clip = ui.ui_clip(button.clip);
                clip.ui_paint(|theme, ui, style| {
                    theme.button(ui, style, &look, button.rect);
                    theme.arrow(ui, style, &look, [c + vec2(-h, -h * 1.4), c + vec2(-h, h * 1.4), c + vec2(h, 0.)]);
                });
            }
            let asked = interaction.direction == Some(if before { UiDirection::Left } else { UiDirection::Right });
            if (pressed.is_clicked() || asked) && len > 0 {
                clicked = Some(match (current, before) {
                    (Some(current), true) => (current + len - 1) % len,
                    (Some(current), false) => (current + 1) % len,
                    (None, true) => len - 1,
                    (None, false) => 0,
                });
            }
        }
        let middle = Rect2::new(vec2(rect.pos.x + side, rect.pos.y), vec2((rect.size.x - side * 2.).max(0.), rect.size.y));
        draw_content(ui, id, middle, alloc.clip, UiAlign::CENTER, &UiText::new(text));
        // The only name clicked again: nothing to change.
        UiOutput::new(clicked.filter(|clicked| Some(*clicked) != current), id, rect)
    }

    /// The names picked, on one line.
    fn picked_text<D: UiDrawer>(&self, ui: &mut D, picked: &impl Fn(&T) -> bool) -> UiStrID {
        ui.ui_format(|writer| {
            let mut first = true;
            for (_, name) in self.names.iter().filter(|(value, _)| picked(value)) {
                write!(writer, "{}{name}", if first { "" } else { ", " })?;
                first = false;
            }
            if first { write!(writer, "-") } else { Ok(()) }
        })
    }
}

/// The space of the small buttons at the end of `row`, `width` wide.
pub(crate) fn actions_container<'a, D: UiDrawer>(ui: &'a mut D, row: &UiAlloc, width: float, y_up: bool) -> UiScope<'a, D> {
    let rect = Rect2::new(vec2(row.rect.pos.x + row.rect.size.x - width, row.rect.pos.y), vec2(width, row.rect.size.y));
    let clip = ui.ui_clip_of(rect, row.clip);
    ui.ui_push_container(UiContainer::new(row.id.child_hint(UiID::hash_hint("actions")), rect, UiAxis::X, y_up, clip))
}

/// A name to click, that shows if it is `picked` but doesn't change it. Gives `true` when it is clicked.
fn toggle<D: UiDrawer>(ui: &mut D, kind: UiToggleLook, radio: bool, picked: bool, name: &impl std::fmt::Display) -> bool {
    let label = UiText::new(ui.ui_str(name));
    let size = toggle_kind_size(ui, kind, Some(&label));
    let area = UiAreaPressable::new(size).draw_in(ui);
    draw_toggle_kind(ui, &area, kind, &area.value.look, picked, radio, Some(&label));
    area.value.clicked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_switches_and_shift_adds() {
        let mut open = Vec::new();
        open.click(&1, false);
        open.click(&2, false);
        assert_eq!(open, [2]);
        open.click(&3, true);
        assert_eq!(open, [2, 3]);
        // On an open one: only it stays, then nothing.
        open.click(&3, false);
        assert_eq!(open, [3]);
        open.click(&3, false);
        assert!(open.is_empty());
        open.click(&1, true);
        open.click(&2, true);
        open.click(&1, true);
        assert_eq!(open, [2]);
    }

    #[test]
    fn the_type_of_the_state_says_how_many() {
        let mut one = 1;
        one.click(&1, false);
        assert_eq!(one, 1);
        one.click(&2, true);
        assert_eq!(one, 2);
        let mut maybe = None;
        maybe.click(&2, true);
        maybe.click(&3, true);
        assert_eq!(maybe, Some(3));
        maybe.click(&3, false);
        assert_eq!(maybe, None);
    }

    #[test]
    fn a_click_says_if_it_changed_something() {
        let names = [(1, "One"), (2, "Two")];
        let mut one = 1;
        assert!(!pick_clicked(&mut one, &names, None, false));
        assert!(!pick_clicked(&mut one, &names, Some(0), false));
        assert!(pick_clicked(&mut one, &names, Some(1), false));
        let mut many = vec![1, 2];
        assert!(pick_clicked(&mut many, &names, Some(1), false));
        assert_eq!(many, [2]);
    }
}

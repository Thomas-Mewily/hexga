use super::*;

/// What a [`UiSections`] asks to draw for a section.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UiSectionPart {
    /// The small buttons on the line of its name ([`UiSections::with_actions`]), side by side.
    Actions,
    /// Its content.
    Content,
}

/// The names of the sections, for the dots of a carousel.
struct UiSectionNames<'a, T, L>(&'a [(T, L)]);
impl<T, L: std::fmt::Display> UiPages for UiSectionNames<'_, T, L> {
    fn pages(&self) -> usize {
        self.0.len()
    }
    fn write_page(&self, page: usize, writer: &mut UiWriter<'_>) -> std::fmt::Result {
        write!(writer, "{}", self.0[page].1)
    }
}

/// Contents with a name, some of them open. The code says which ones exist and what they contain, the type of the state how many
/// can be open ([`UiPick`]). A [`UiSectionsLook`] says how they are shown: collapsing headers, tabs, a list on the left...
///
/// A click switches to a section, `Shift` + click opens it with the others or closes it, whatever the look (see
/// [`UiPick::click`]).
///
/// ```ignore
/// const TABS: &[(Tab, &str)] = &[(Tab::Audio, "Audio"), (Tab::Video, "Video")];
/// // Always one open, shown like the style says.
/// ui.ui_sections(&mut tab, TABS, |ui, tab| match tab {
///     Tab::Audio => { ui.ui_slider(&mut volume, 0. ..=1.); }
///     Tab::Video => { ui.ui_checkbox(&mut vsync, "Vertical sync"); }
/// });
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiSections<'a, T, L = &'a str> {
    /// The sections, and their names.
    pub sections: &'a [(T, L)],
    /// A title before the section of this index. Only shown when the names are under each other.
    pub groups: &'a [(usize, &'a str)],
    /// `None`: the one of the style ([`UiLooks::sections`]).
    pub look: Option<UiSectionsLook>,
    /// A click does what a `Shift` + click does: the others stay open.
    pub add: bool,
    /// The number of small square buttons on the line of the name of a section, drawn with [`UiSectionPart::Actions`]: to pin
    /// it, to close it...
    pub actions: usize,
    /// It takes all the space left, and its contents scroll. Else, it is as high as its contents.
    pub scroll: bool,
}
impl<'a, T, L> UiSections<'a, T, L> {
    pub const fn new(sections: &'a [(T, L)]) -> Self {
        Self { sections, groups: &[], look: None, add: false, actions: 0, scroll: false }
    }
    pub const fn with_groups(self, groups: &'a [(usize, &'a str)]) -> Self {
        Self { groups, ..self }
    }
    pub const fn with_look(self, look: UiSectionsLook) -> Self {
        Self { look: Some(look), ..self }
    }
    pub const fn with_add(self, add: bool) -> Self {
        Self { add, ..self }
    }
    pub const fn with_actions(self, actions: usize) -> Self {
        Self { actions, ..self }
    }
    pub const fn with_scroll(self, scroll: bool) -> Self {
        Self { scroll, ..self }
    }
}
impl<T, L: std::fmt::Display> UiSections<'_, T, L> {
    /// Draws the names and the open contents, and changes `state` when a name is clicked. Gives `true` when it changed.
    pub fn show<D: UiDrawer, S: UiPick<T>>(&self, ui: &mut D, state: &mut S, mut content: impl FnMut(&mut D, &T)) -> UiOutput<bool> {
        self.show_with(ui, state, |ui, section, part| {
            if part == UiSectionPart::Content {
                content(ui, section);
            }
        })
    }

    /// [`Self::show`], with the small buttons on the line of each name ([`Self::with_actions`]).
    pub fn show_with<D: UiDrawer, S: UiPick<T>>(&self, ui: &mut D, state: &mut S, mut part: impl FnMut(&mut D, &T, UiSectionPart)) -> UiOutput<bool> {
        let look = ui.ui_look_of(self.look);
        let add = self.add || ui.ui_input().modifiers.is_shift();
        if look == UiSectionsLook::List {
            return self.list(ui, state, add, part);
        }
        let mut outer = if self.scroll {
            ui.ui_container(UiVec::ZERO, UiSeparatorAxis::Y)
        } else {
            let id = ui.ui_next_id().child_hint(UiID::hash_hint("sections"));
            measured_container(ui, id, 0., 1.)
        };
        let (id, rect) = (outer.id(), outer.rect());
        let names = match look {
            UiSectionsLook::Button => Some(UiChoiceLook::Button),
            UiSectionsLook::Tab => Some(UiChoiceLook::Tab),
            UiSectionsLook::Chip => Some(UiChoiceLook::Chip),
            UiSectionsLook::Combo => Some(UiChoiceLook::Combo),
            UiSectionsLook::Arrows => Some(UiChoiceLook::Arrows),
            _ => None,
        };
        let mut changed = false;
        if let Some(look) = names {
            let names = UiNames { names: self.sections, groups: &[], look, many: S::MANY, actions: 0 };
            let clicked = names.show(&mut *outer, |value| state.is_picked(value), |_, _| {}).value;
            changed = pick_clicked(state, self.sections, clicked, add);
        }
        changed |= if self.scroll {
            let mut area = outer.ui_id("body").ui_set_margin_coef(0.).ui_scroll_area(UiVec::ZERO);
            self.body(&mut *area, look, state, add, &mut part)
        } else {
            self.body(&mut *outer, look, state, add, &mut part)
        };
        drop(outer);
        UiOutput::new(changed, id, rect)
    }

    /// What is under the names.
    fn body<D: UiDrawer, S: UiPick<T>>(&self, ui: &mut D, look: UiSectionsLook, state: &mut S, add: bool, part: &mut impl FnMut(&mut D, &T, UiSectionPart)) -> bool {
        match look {
            UiSectionsLook::Collapsing => self.collapsing(ui, state, add, part),
            UiSectionsLook::Carousel => self.carousel(ui, state, part),
            UiSectionsLook::All => {
                self.contents(ui, |_| true, true, true, part);
                false
            }
            _ => {
                self.contents(ui, |value| state.is_picked(value), false, true, part);
                false
            }
        }
    }

    /// The title of the group that starts before the section `index`.
    fn group<D: UiDrawer>(&self, ui: &mut D, index: usize) {
        for (_, group) in self.groups.iter().filter(|(before, _)| *before == index) {
            ui.ui_id(("group", index)).ui_add(UiText::caption(*group));
        }
    }

    fn collapsing<D: UiDrawer, S: UiPick<T>>(&self, ui: &mut D, state: &mut S, add: bool, part: &mut impl FnMut(&mut D, &T, UiSectionPart)) -> bool {
        let y_up = ui.ui_current().y_up;
        let kept = ui.ui_style().list.item;
        let kept = ui.ui_world(&kept) * self.actions as float;
        let mut changed = false;
        for (index, (value, name)) in self.sections.iter().enumerate() {
            self.group(ui, index);
            let label = ui.ui_str(name);
            ui.ui_id(("section", index));
            let header = UiCollapsing::new(UiText::new(label)).header(ui, kept, |clicked| {
                changed |= pick_clicked(state, self.sections, clicked.then_some(index), add);
                state.is_picked(value)
            });
            if self.actions > 0 {
                let mut end = actions_container(ui, &header.alloc, kept, y_up);
                part(&mut *end, value, UiSectionPart::Actions);
            }
            if header.opened > 0. {
                let mut content = measured_container(ui, header.alloc.id.child_hint(UiID::hash_hint("content")), 0., header.opened);
                part(&mut *content, value, UiSectionPart::Content);
            }
        }
        changed
    }

    /// The open contents under each other. With their names when there are several (or `titles`), or with their `actions`.
    fn contents<D: UiDrawer>(&self, ui: &mut D, open: impl Fn(&T) -> bool, titles: bool, actions: bool, part: &mut impl FnMut(&mut D, &T, UiSectionPart)) {
        let y_up = ui.ui_current().y_up;
        let style = ui.ui_style();
        let item = style.list.item;
        // The titles are above the first letter of the contents.
        let margin = ui.ui_world(&style.margin.x) * style.margin_coef;
        let actions = if actions { self.actions } else { 0 };
        let titles = titles || actions > 0 || self.sections.iter().filter(|(value, _)| open(value)).count() > 1;
        let mut first = true;
        for (index, (value, name)) in self.sections.iter().enumerate().filter(|(_, (value, _))| open(value)) {
            if titles {
                if !first {
                    ui.ui_id(("separator", index)).ui_separator();
                }
                ui.ui_id(("title", index)).ui_set_margin_coef(0.);
                let row = ui.ui_alloc(UiVec::new(UiFloat::ZERO, item));
                let width = row.rect.size.y * actions as float;
                let label = Rect2::new(vec2(row.rect.pos.x + margin, row.rect.pos.y), vec2((row.rect.size.x - width - margin).max(0.), row.rect.size.y));
                let name = UiText::new(ui.ui_str(name));
                draw_content(ui, row.id, label, row.clip, UiAlign::LEFT, &name);
                if actions > 0 {
                    let mut end = actions_container(ui, &row, width, y_up);
                    part(&mut *end, value, UiSectionPart::Actions);
                }
            }
            first = false;
            let id = ui.ui_id(("section", index)).ui_next_id().child_hint(UiID::hash_hint("content"));
            let mut content = measured_container(ui, id, 0., 1.);
            part(&mut *content, value, UiSectionPart::Content);
        }
    }

    /// The names on the left, the open contents on the right. The bar between them is dragged to resize them, and a double click on it
    /// gives the names the width they need again.
    fn list<D: UiDrawer, S: UiPick<T>>(&self, ui: &mut D, state: &mut S, add: bool, mut part: impl FnMut(&mut D, &T, UiSectionPart)) -> UiOutput<bool> {
        let names = UiNames { names: self.sections, groups: self.groups, look: UiChoiceLook::List, many: S::MANY, actions: self.actions };
        let list = names.list_size(ui);
        let id = ui.ui_next_id();
        let content_id = id.child_hint(UiID::hash_hint("contents"));
        let remaining = ui.ui_remaining().size.y;
        let height = if self.scroll {
            0.
        } else {
            let content = ui.with_ui(|ui| ui.memory.sizes.get(&content_id).map(|size| size.y)).unwrap_or(remaining);
            content.max(list.y)
        };
        let alloc = ui.ui_alloc(UiVec::new(UiFloat::ZERO, UiFloat::value(height)));
        let rect = alloc.rect;
        let style = ui.ui_style();
        let y_up = ui.ui_current().y_up;
        let (gap, bar, line) = (ui.ui_world(&style.padding) * 1.5, ui.ui_world(&style.scroll.bar), ui.ui_world(&style.line));
        let scrolled = self.scroll && list.y > rect.size.y;
        let needed = (list.x + if scrolled { bar } else { 0. }).min(rect.size.x * 0.45);
        // The width chosen, in pixels.
        let split_id = id.child_hint(UiID::hash_hint("split"));
        let pixel_per_unit = ui.ui_resolution().pixel_per_unit.x.abs();
        let chosen = ui.with_ui(|ui| ui.memory.numbers.get(&split_id).copied()).map(|width| width / pixel_per_unit.max(1e-6));
        let limit = |width: float| {
            let min = (gap * 4.).min(rect.size.x / 2.);
            width.clamp(min, (rect.size.x - gap - min).max(min))
        };
        let mut left = chosen.map_or(needed, limit);
        // It is dragged: it moves before the rest is placed, to follow the cursor in this frame.
        let active = ui.ui_active() == Some(split_id);
        if active && let Some(cursor) = ui.ui_input().cursor.map(|cursor| ui.ui_pixel_to_world(cursor)) && ui.ui_input().delta.x != 0. {
            left = limit(cursor.x - rect.pos.x - gap / 2.);
            ui.with_ui(|ui| ui.memory.numbers.insert(split_id, left * pixel_per_unit));
        }
        let mut whole = ui.ui_push_container(UiContainer::new(id, rect, UiAxis::X, y_up, alloc.clip));

        let names_rect = Rect2::new(rect.pos, vec2(left, rect.size.y));
        whole.ui_id("names").ui_place_next(names_rect);
        let clicked = {
            let mut column = if self.scroll { whole.ui_scroll_area(UiVec::ZERO) } else { whole.ui_container(UiVec::ZERO, UiSeparatorAxis::Y) };
            column.ui_set_margin_coef(0.);
            names.show(&mut *column, |value| state.is_picked(value), |ui, value| part(ui, value, UiSectionPart::Actions)).value
        };
        let changed = pick_clicked(state, self.sections, clicked, add);

        let between = Rect2::new(vec2(rect.pos.x + left + (gap - line) / 2., rect.pos.y), vec2(line, rect.size.y));
        let handle = Rect2::new(vec2(rect.pos.x + left, rect.pos.y), vec2(gap, rect.size.y));
        let handle = UiAlloc { id: split_id, outer: handle, rect: handle, clip: whole.ui_clip_of(handle, alloc.clip), align: None };
        let split = whole.ui_interact(&handle, UiSense::DRAG);
        whole.ui_cursor_over(&split, UiCursor::ColResize);
        if split.double_clicked {
            whole.with_ui(|ui| ui.memory.numbers.remove(&split_id));
        }
        whole.ui_paint(|theme, ui, style| match split.is_hot() || split.is_down() {
            true => theme.splitter(ui, style, &split.look, handle.rect),
            false => theme.separator(ui, style, between),
        });

        let x = left + gap;
        let contents = Rect2::new(vec2(rect.pos.x + x, rect.pos.y), vec2((rect.size.x - x).max(0.), rect.size.y));
        if self.scroll {
            whole.ui_id("contents").ui_place_next(contents);
            let mut area = whole.ui_scroll_area(UiVec::ZERO);
            self.contents(&mut *area, |value| state.is_picked(value), false, false, &mut part);
        } else {
            let clip = whole.ui_clip_of(contents, alloc.clip);
            let container = UiContainer::new(content_id, contents, UiAxis::Y, y_up, clip).with_overflow(true);
            let mut column = whole.ui_push_container(container).with_on_end(remember_content_size::<D>);
            self.contents(&mut *column, |value| state.is_picked(value), false, false, &mut part);
        }
        drop(whole);
        UiOutput::new(changed, alloc.id, rect)
    }

    fn carousel<D: UiDrawer, S: UiPick<T>>(&self, ui: &mut D, state: &mut S, part: &mut impl FnMut(&mut D, &T, UiSectionPart)) -> bool {
        if self.sections.is_empty() {
            return false;
        }
        let before = self.sections.iter().position(|(value, _)| state.is_picked(value)).unwrap_or(0);
        let mut page = before;
        let style = ui.ui_style();
        let button = ui.ui_world(&style.button.size.y);
        let height_id = ui.ui_id("carousel").ui_next_id().child_hint(UiID::hash_hint("height"));
        let height = ui.with_ui(|ui| ui.memory.sizes.get(&height_id).map(|size| size.y)).unwrap_or(button * 3.);
        // At least as high as its arrows, and its dots at the bottom.
        let size = UiVec::new(UiFloat::ZERO, UiFloat::value(height.max(button) + button * 0.6));
        let mut scope = carousel(ui, size, &mut page, &UiSectionNames(self.sections));
        let (value, _) = &self.sections[page];
        // As high as this page, from the next frame.
        let current = scope.ui_current();
        let container = UiContainer::new(height_id, current.rect, UiAxis::Y, current.y_up, current.clip).with_overflow(true);
        let mut content = scope.ui_push_container(container).with_on_end(remember_content_size::<D>);
        self.contents(&mut *content, |other| std::ptr::eq(other, value), true, true, part);
        drop(content);
        drop(scope);
        if page == before {
            return false;
        }
        state.unpick_all();
        state.pick(value);
        true
    }
}

//! What is drawn over the rest of the ui, at the end of the frame ([`UiDrawer::ui_end_frame`]): the popup open (a list of
//! choices, a menu, a color picker, a calendar), the tooltip, the toasts, the focus and what is dragged.
//!
//! A drawer has no layers: what is drawn last is on top. So the popups opened by an element are kept as data in the memory, and
//! drawn at the end of the frame, in pixels. What was chosen in them is given to the element that opened them at its next frame.
use super::*;

/// An item of a menu, of a context menu, or a choice of a combo box ([`UiDrawer::ui_menu_bar`], [`UiDrawer::ui_context_menu`],
/// [`UiComboBox`]). Made of borrowed texts, to be written in a `const`:
///
/// ```ignore
/// const FILE: &[UiMenuItem] = &[UiMenuItem::new("New").with_shortcut("Ctrl+N"), UiMenuItem::SEPARATOR, UiMenuItem::new("Quit")];
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiMenuItem<'a> {
    pub label: &'a str,
    /// On its right, dimmed: its shortcut (ex: `Ctrl+S`).
    pub shortcut: &'a str,
    /// A check mark before it: `Some(true)` when it is checked.
    pub checked: Option<bool>,
    /// It can be chosen. Else, it is dimmed.
    pub enabled: bool,
    /// A line between the items, instead of an item.
    pub separator: bool,
    /// Its sub menu: it opens on the side when the item is hot.
    pub children: &'a [UiMenuItem<'a>],
}
impl<'a> UiMenuItem<'a> {
    /// A line between the items.
    pub const SEPARATOR: Self = Self { label: "", shortcut: "", checked: None, enabled: false, separator: true, children: &[] };
    pub const fn new(label: &'a str) -> Self {
        Self { label, shortcut: "", checked: None, enabled: true, separator: false, children: &[] }
    }
    pub const fn with_shortcut(self, shortcut: &'a str) -> Self {
        Self { shortcut, ..self }
    }
    /// A check mark before it.
    pub const fn with_checked(self, checked: bool) -> Self {
        Self { checked: Some(checked), ..self }
    }
    pub const fn with_enabled(self, enabled: bool) -> Self {
        Self { enabled, ..self }
    }
    /// A sub menu.
    pub const fn with_children(self, children: &'a [UiMenuItem<'a>]) -> Self {
        Self { children, ..self }
    }
    /// The item at `path` (an index in each sub menu) in `items`.
    pub fn find(items: &'a [UiMenuItem<'a>], path: &[usize]) -> Option<&'a UiMenuItem<'a>> {
        let (first, rest) = path.split_first()?;
        let item = items.get(*first)?;
        if rest.is_empty() { Some(item) } else { Self::find(item.children, rest) }
    }
}

/// An item of a [`UiOverlayKind::List`]: a [`UiMenuItem`] kept by the memory while its popup is open.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiOverlayItem {
    pub label: String,
    pub shortcut: String,
    pub checked: Option<bool>,
    pub enabled: bool,
    pub separator: bool,
    pub children: Vec<UiOverlayItem>,
}
impl From<&UiMenuItem<'_>> for UiOverlayItem {
    fn from(item: &UiMenuItem<'_>) -> Self {
        Self {
            label: item.label.to_string(),
            shortcut: item.shortcut.to_string(),
            checked: item.checked,
            enabled: item.enabled,
            separator: item.separator,
            children: item.children.iter().map(Self::from).collect(),
        }
    }
}

impl UiOverlayItem {
    /// It is shown when `search` is typed: in its label, in any case.
    fn matches(&self, search: &str) -> bool {
        search.is_empty() || (!self.separator && str::contains(&self.label.to_lowercase(), &search.to_lowercase()))
    }
    /// The items next to the one at `path`, and it.
    fn siblings<'a>(items: &'a [Self], path: &[usize]) -> &'a [Self] {
        match path {
            [first, rest @ ..] if !rest.is_empty() => items.get(*first).map_or(&[], |item| Self::siblings(&item.children, rest)),
            _ => items,
        }
    }
    /// The next one that can be chosen after `from` (before it: `back`), among the ones that match `search`. After the last one:
    /// the first one. `None`: from the start (from the end).
    fn next(items: &[Self], search: &str, from: Option<usize>, back: bool) -> Option<usize> {
        let len = items.len();
        let indexes = (1..=len).map(|step| match (from, back) {
            (Some(from), false) => (from + step) % len,
            (Some(from), true) => (from + len - step) % len,
            (None, false) => step - 1,
            (None, true) => len - step,
        });
        indexes.into_iter().find(|index| items[*index].enabled && !items[*index].separator && items[*index].matches(search))
    }
}

/// Where the keys and the cursor are in a [`UiOverlayKind::List`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiListNav {
    /// The item under the cursor, or where the arrows went: its index in each level. Empty: none.
    pub current: Vec<usize>,
    /// The text typed: only the items with it are shown. `None`: it can't be searched (a menu).
    pub search: Option<String>,
    /// How much a list higher than the screen is scrolled, in pixels.
    pub scroll: float,
    /// Scrolls to the current item in the next frame.
    pub reveal: bool,
    /// Where the mouse was when it opened, or when a key was pressed: what is under it doesn't matter until it moves.
    pub still: Option<Vec2>,
}
impl UiListNav {
    /// In a list that can be searched, from its item `selected`.
    pub fn search(selected: Option<usize>) -> Self {
        Self { current: selected.into_iter().collect(), search: Some(String::new()), reveal: true, ..Self::default() }
    }
    fn text(&self) -> &str {
        self.search.as_deref().unwrap_or_default()
    }
    /// The current item in the level of the items of `path`.
    fn current_in(&self, path: &[usize]) -> Option<usize> {
        self.current.split_last().filter(|(_, parent)| *parent == path).map(|(index, _)| *index)
    }
    /// Reads `key`. `open`: the sub menus open. Gives the item chosen.
    fn key(&mut self, key: &UiKeyPress, items: &[UiOverlayItem], selected: Option<usize>, open: &mut Vec<usize>) -> Option<Vec<usize>> {
        self.reveal = true;
        let level = UiOverlayItem::siblings(items, &self.current);
        let index = self.current.last().copied();
        let item = index.and_then(|index| level.get(index)).filter(|item| item.enabled && item.matches(self.text()));
        // In a list that can be searched, a letter is typed.
        let direction = key.direction.filter(|_| self.search.is_none() || key.text.is_none());
        let to = match (direction, key.code) {
            (Some(UiDirection::Up), _) => UiOverlayItem::next(level, self.text(), index, true),
            (Some(UiDirection::Down), _) => UiOverlayItem::next(level, self.text(), index, false),
            (_, KeyCode::Home) => UiOverlayItem::next(level, self.text(), None, false),
            (_, KeyCode::End) => UiOverlayItem::next(level, self.text(), None, true),
            (Some(UiDirection::Left), _) => {
                if self.current.len() > 1 {
                    self.current.pop();
                    open.truncate(self.current.len() - 1);
                }
                return None;
            }
            (Some(UiDirection::Right), _) | (_, KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space) if key.code != KeyCode::Space || self.text().is_empty() => {
                let item = item?;
                if !item.children.is_empty() {
                    let first = UiOverlayItem::next(&item.children, "", None, false);
                    open.clone_from(&self.current);
                    self.current.extend(first);
                    return None;
                }
                return direction.is_none().then(|| self.current.clone());
            }
            _ => {
                let search = self.search.as_mut()?;
                match (&key.text, key.code) {
                    (_, KeyCode::Backspace) => {
                        search.pop();
                    }
                    (Some(text), _) => search.extend(text.chars().filter(|c| !c.is_control())),
                    _ => return None,
                }
                // To the first one that starts with it, else to the first one with it.
                let search = self.text().to_lowercase();
                let starts = items.iter().position(|item| item.enabled && !item.separator && item.label.to_lowercase().starts_with(&search));
                let to = if search.is_empty() { selected } else { starts.or_else(|| UiOverlayItem::next(items, &search, None, false)) };
                self.current.clear();
                self.current.extend(to);
                return None;
            }
        };
        if let Some(to) = to {
            self.current.pop();
            open.truncate(self.current.len());
            self.current.push(to);
        }
        None
    }
}

/// What a popup over the rest shows.
#[derive(Clone, Debug, PartialEq)]
pub enum UiOverlayKind {
    /// A list of choices: of a combo box, of a menu, of a context menu.
    List {
        items: Vec<UiOverlayItem>,
        /// The choice highlighted: the current one of a combo box.
        selected: Option<usize>,
        /// The sub menus open: an index in each level.
        open: Vec<usize>,
        /// Its smallest width, in pixels: the width of a combo box.
        width: float,
        nav: UiListNav,
    },
    /// A color picker ([`UiColorPicker`]): of a [`UiColorButton`].
    Color { color: Color, alpha: bool },
    /// A calendar ([`UiCalendar`]): of a [`UiDatePicker`].
    Date { date: Date },
}

/// What was chosen in a popup over the rest, for the element that opened it.
#[derive(Clone, Debug, PartialEq)]
pub enum UiOverlayResult {
    /// The item chosen in a list: its index in each level of the sub menus.
    Item(Vec<usize>),
    Color(Color),
    Date(Date),
}

/// A popup over the rest of the ui, kept by the memory ([`UiMemory::overlay`]) and drawn at the end of each frame. At most one is
/// open.
#[derive(Clone, Debug, PartialEq)]
pub struct UiOverlay {
    /// The element that opened it: it gets the result.
    pub owner: UiID,
    /// The element that opened it, in pixels: the popup is placed next to it.
    pub anchor: Rect2,
    /// Placed under the anchor (a combo box, a menu of a menu bar), else at its bottom right corner (a context menu, at the
    /// cursor).
    pub below: bool,
    pub kind: UiOverlayKind,
    /// What was chosen, for the owner.
    pub result: Option<UiOverlayResult>,
    /// Closed by a choice: drawn no more, kept until the owner takes the result.
    pub closed: bool,
    /// The frame it was opened.
    pub frame: FrameIndex,
}

/// A tooltip of the frame ([`UiDrawer::ui_tooltip`]): drawn at the end of the frame, next to the cursor.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiTooltip {
    pub text: String,
    /// The cursor, in pixels.
    pub at: Vec2,
    /// Since when it is shown, in seconds: it fades in.
    pub visible: float,
}

/// A short message shown in a corner, for a moment ([`UiDrawer::ui_toast`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiToast {
    pub text: String,
    /// When it was shown, in seconds.
    pub since: float,
    /// How long it stays, in seconds.
    pub duration: float,
}
impl UiToast {
    /// The part of its time that it still stays: from `1` when it was just shown to `0`.
    pub fn time_left(&self, time: float) -> float {
        if self.duration > 0. { (1. - (time - self.since) / self.duration).clamp(0., 1.) } else { 0. }
    }
}

impl UiMemory {
    /// The popup is open, and was opened by `owner`.
    pub fn is_overlay_of(&self, owner: UiID) -> bool {
        self.overlay.as_ref().is_some_and(|overlay| overlay.owner == owner && !overlay.closed)
    }
    /// Takes what was chosen in the popup opened by `owner`. A popup closed by the choice is then removed.
    pub fn take_overlay_result(&mut self, owner: UiID) -> Option<UiOverlayResult> {
        let overlay = self.overlay.as_mut().filter(|overlay| overlay.owner == owner)?;
        let result = overlay.result.take();
        if overlay.closed {
            self.overlay = None;
        }
        result
    }
    /// Opens a popup for `owner`, at `anchor` (in pixels): instead of the one open.
    pub fn open_overlay(&mut self, owner: UiID, anchor: Rect2, below: bool, kind: UiOverlayKind) {
        self.overlay = Some(UiOverlay { owner, anchor, below, kind, result: None, closed: false, frame: self.frame });
    }
}

/// The id of an item of a popup list: `path` in the popup of `owner`.
fn item_id(owner: UiID, path: &[usize]) -> UiID {
    path.iter().fold(owner.child_hint(UiID::hash_hint("overlay")), |id, index| id.child(*index as u32))
}

/// The id of the popup list of the items of `path`.
pub(crate) fn list_id(owner: UiID, path: &[usize]) -> UiID {
    item_id(owner, path).child_hint(UiID::hash_hint("popup"))
}

/// The pixels as the world: `y` going down, from the top left corner of the window.
fn pixel_matrix(viewport: Rect2) -> Mat4 {
    let (w, h) = (viewport.size.x.max(1.), viewport.size.y.max(1.));
    let mut matrix = Mat4::IDENTITY;
    matrix[0][0] = 2. / w;
    matrix[1][1] = -2. / h;
    matrix[3][0] = -1. - 2. * viewport.pos.x / w;
    matrix[3][1] = 1. + 2. * viewport.pos.y / h;
    matrix
}

/// `rect` moved to be in `bounds`, if it can.
fn keep_in(rect: Rect2, bounds: Rect2) -> Rect2 {
    let max = bounds.pos + bounds.size - rect.size;
    let pos = vec2(rect.pos.x.min(max.x).max(bounds.pos.x), rect.pos.y.min(max.y).max(bounds.pos.y));
    Rect2::new(pos, rect.size)
}

/// Draws what goes over the rest of the ui at the end of the frame, in pixels. See [`UiDrawer::ui_end_frame`].
pub(crate) fn draw_overlays<D: UiDrawer>(ui: &mut D) {
    let viewport: Rect2 = ui.viewport().rect;
    ui.push_matrix(pixel_matrix(viewport));
    let screen = ui_screen(viewport);
    let previous = ui.with_ui(|ui| std::mem::take(&mut ui.layout.containers));
    // Taken: what goes over the rest isn't searched.
    let mut find = ui.with_ui(|ui| ui.memory.find.take());
    if let Some(find) = &mut find {
        end_find(ui, find);
    }
    {
        let mut root = ui.ui_push_container(UiContainer::new(UiID(UiID::hash_hint("overlays")), viewport, UiAxis::Y, false, screen));
        let style = root.ui_style();

        // The focus.
        if let Some(rect) = root.with_ui(|ui| ui.memory.focus_rect) {
            root.ui_paint(|theme, ui, style| theme.focus(ui, style, rect));
        }

        // What is dragged follows the cursor: unless the caller drew it there.
        let (drag, ghost_drawn, frame) = root.with_ui(|ui| (ui.memory.drag, ui.memory.drops.ghost_drawn, ui.memory.frame));
        if let Some(drag) = drag
            && drag.moved
            && ghost_drawn != Some(frame)
        {
            let rect = drag.rect();
            root.ui_paint(|theme, ui, style| theme.drag_ghost(ui, style, rect, false));
        }

        // The popup.
        let overlay = root.with_ui(|ui| ui.memory.overlay.take());
        if let Some(mut overlay) = overlay {
            let owner_seen = root.with_ui(|ui| ui.memory.visible_time(overlay.owner) > 0. || overlay.frame == ui.memory.frame);
            if owner_seen && !overlay.closed {
                draw_overlay(&mut *root, &mut overlay, viewport, &style);
            }
            if owner_seen {
                root.with_ui(|ui| {
                    // A popup opened in its place keeps it.
                    if ui.memory.overlay.is_none() {
                        ui.memory.overlay = Some(overlay);
                    }
                });
            }
        }

        // The tooltip, next to the cursor.
        if let Some(tooltip) = root.with_ui(|ui| ui.memory.tooltip.clone()) {
            let size = root.ui_world(&style.text.caption);
            let padding = root.ui_world(&UiVec::splat(style.padding));
            let text = root.text_size(&tooltip.text, size);
            let rect = keep_in(Rect2::new(tooltip.at + vec2(0., size * 1.4), text + padding * 2.), viewport);
            let fade = (tooltip.visible / style.fade_in.max(0.001)).clamp(0., 1.);
            root.ui_paint(|theme, ui, style| {
                theme.tooltip(ui, style, rect, fade);
                DrawWith::new(style.color.text.faded(fade), DrawTextUpright::new(&tooltip.text, rect.pos + padding, size)).draw_in(ui);
            });
        }

        // The toasts, in the bottom right corner, the last one at the bottom.
        let (toasts, time) = root.with_ui(|ui| (ui.memory.toasts.clone(), ui.memory.time));
        let size = root.ui_world(&style.text.body);
        let padding = root.ui_world(&UiVec::splat(style.padding));
        let mut bottom = viewport.pos.y + viewport.size.y - padding.y;
        for toast in toasts.iter().rev() {
            let text = root.text_size(&toast.text, size);
            let age = time - toast.since;
            let fade = (age / 0.2).min((toast.duration - age) / 0.4).clamp(0., 1.);
            let box_size = text + padding * 2.;
            let rect = Rect2::new(vec2(viewport.pos.x + viewport.size.x - padding.x - box_size.x, bottom - box_size.y + (1. - fade) * box_size.y * 0.5), box_size);
            root.ui_paint(|theme, ui, style| {
                theme.toast(ui, style, rect, fade);
                let height = padding.y * 0.6;
                let bar = Rect2::new(vec2(rect.pos.x, rect.pos.y + rect.size.y - height), vec2(rect.size.x * toast.time_left(time), height));
                theme.toast_time(ui, style, bar, fade);
                DrawWith::new(style.color.text.faded(fade), DrawTextUpright::new(&toast.text, rect.pos + padding, size)).draw_in(ui);
            });
            bottom -= (box_size.y + padding.y) * fade.max(0.3);
        }

        // The search.
        if let Some(mut find) = find {
            let open = draw_find(&mut *root, &mut find, viewport, screen);
            root.with_ui(|ui| {
                ui.memory.find = Some(find);
                if !open {
                    ui.memory.close_find();
                }
            });
        }
    }
    ui.with_ui(|ui| ui.layout.containers = previous);
    ui.pop_matrix();
}

/// Draws the popup open, and reads what is chosen in it.
fn draw_overlay<D: UiDrawer>(ui: &mut D, overlay: &mut UiOverlay, viewport: Rect2, style: &UiStyle) {
    let input = ui.ui_input();
    let padding = ui.ui_world(&UiVec::splat(style.padding));
    let anchor = overlay.anchor;
    // Where a popup of `size` goes: under its anchor, else over it. Or at its bottom right corner.
    let place = |size: Vec2| -> Rect2 {
        let below = if overlay.below { anchor.pos + vec2(0., anchor.size.y) } else { anchor.pos + anchor.size };
        let mut rect = Rect2::new(below, size);
        if rect.pos.y + size.y > viewport.pos.y + viewport.size.y && anchor.pos.y - size.y >= viewport.pos.y {
            rect.pos.y = if overlay.below { anchor.pos.y - size.y } else { anchor.pos.y + anchor.size.y - size.y };
        }
        keep_in(rect, viewport)
    };
    let mut rects: Vec<Rect2> = Vec::new();
    let owner = overlay.owner;
    match &mut overlay.kind {
        UiOverlayKind::List { items, selected, open, width, nav } => {
            // It can open under the mouse.
            if overlay.frame == ui.with_ui(|ui| ui.memory.frame) {
                nav.still = input.cursor;
            }
            for key in ui.with_ui(|ui| ui.memory.take_overlay_keys()) {
                nav.still = input.cursor;
                if let Some(chosen) = nav.key(&key, items, *selected, open) {
                    overlay.result = Some(UiOverlayResult::Item(chosen));
                    overlay.closed = true;
                }
            }
            let mouse = input.cursor.is_some() && input.cursor != nav.still;
            if mouse {
                nav.still = None;
            }

            // It stays at the same place while its items are searched.
            let (item_height, line) = (ui.ui_world(&style.list.item), ui.ui_world(&style.line));
            let whole = list_size(ui, items, *width, style);
            let search_height = if nav.search.is_some() { item_height + line * 5. } else { 0. };
            let whole = place(vec2(whole.x, (whole.y + search_height).min(viewport.size.y)));
            let search_height = if nav.text().is_empty() { 0. } else { search_height };
            let rows = list_offset(items, items.len(), nav.text(), item_height, line);
            let height = (rows + search_height + padding.y * 2.).min(whole.size.y);
            let over = whole.pos.y + whole.size.y <= anchor.pos.y + 1.;
            let top = if over { whole.pos.y + whole.size.y - height } else { whole.pos.y };

            // Higher than the screen: it scrolls.
            let view = height - search_height - padding.y * 2.;
            if ui.with_ui(|ui| ui.memory.scroll_hot == Some(list_id(owner, &[]))) {
                nav.scroll -= input.wheel.y * item_height * 3.;
            }
            if let Some(gesture) = ui.ui_gesture(list_id(owner, &[])) {
                nav.scroll -= gesture.scroll.y;
            }
            if std::mem::take(&mut nav.reveal)
                && let Some(index) = nav.current.first()
            {
                let top = list_offset(items, *index, nav.text(), item_height, line);
                nav.scroll = nav.scroll.min(top).max(top + item_height - view);
            }
            nav.scroll = nav.scroll.min(rows - view).max(0.);

            let mut level_rect = Rect2::new(vec2(whole.pos.x, top), vec2(whole.size.x, height));
            let mut level: &[UiOverlayItem] = items;
            let mut path: Vec<usize> = Vec::new();
            loop {
                rects.push(level_rect);
                let depth = path.len();
                let (search, search_height, scroll) = if depth == 0 { (nav.text(), search_height, nav.scroll) } else { ("", 0., 0.) };
                let list = UiListLevel {
                    items: level,
                    path: &path,
                    rect: level_rect,
                    selected: selected.filter(|_| depth == 0),
                    open: open.get(depth).copied(),
                    current: nav.current_in(&path),
                    search,
                    search_height,
                    scroll,
                };
                if let Some((index, clicked)) = list.draw(ui, owner, style)
                    && (mouse || clicked)
                    && let Some(item) = level.get(index)
                {
                    nav.current.clear();
                    nav.current.extend(path.iter().copied().chain([index]));
                    open.truncate(depth);
                    if !item.children.is_empty() {
                        open.push(index);
                    } else if clicked && item.enabled {
                        overlay.result = Some(UiOverlayResult::Item(nav.current.clone()));
                        overlay.closed = true;
                    }
                }
                let Some(&index) = open.get(depth) else { break };
                let Some(item) = level.get(index).filter(|item| !item.children.is_empty()) else {
                    open.truncate(depth);
                    break;
                };
                // The sub menu, on the side of its item.
                let top = level_rect.pos.y + list_offset(level, index, "", item_height, line) - if depth == 0 { nav.scroll } else { 0. };
                let size = list_size(ui, &item.children, 0., style);
                let mut rect = Rect2::new(vec2(level_rect.pos.x + level_rect.size.x, top), size);
                if rect.pos.x + size.x > viewport.pos.x + viewport.size.x {
                    rect.pos.x = level_rect.pos.x - size.x;
                }
                level_rect = keep_in(rect, viewport);
                path.push(index);
                level = &item.children;
            }
        }
        UiOverlayKind::Color { color, alpha } => {
            let side = ui.ui_world(&style.plot.size.y) * 1.6;
            let size = vec2(side + padding.x * 2., side * 1.45 + padding.y * 2.);
            let rect = place(size);
            rects.push(rect);
            cover(ui, owner, rect, viewport);
            ui.ui_paint(|theme, ui, style| theme.popup(ui, style, rect, None));
            let mut inside = ui.ui_push_container(UiContainer::new(owner.child_hint(UiID::hash_hint("color")), rect.crop_margin_intersect(padding), UiAxis::Y, false, ui_screen(viewport)));
            let picker = UiColorPicker::new(*color).with_alpha(*alpha);
            inside.ui_set_next_size(UiVec::ZERO);
            let output = inside.ui_add(picker);
            if output.value != *color {
                *color = output.value;
                overlay.result = Some(UiOverlayResult::Color(output.value));
            }
        }
        UiOverlayKind::Date { date } => {
            let side = ui.ui_world(&style.list.item) * 8.6;
            let size = vec2(side * 1.05 + padding.x * 2., side + UiCalendar::field_height(ui) + padding.y * 2.);
            let rect = place(size);
            rects.push(rect);
            cover(ui, owner, rect, viewport);
            ui.ui_paint(|theme, ui, style| theme.popup(ui, style, rect, None));
            let mut inside = ui.ui_push_container(UiContainer::new(owner.child_hint(UiID::hash_hint("date")), rect.crop_margin_intersect(padding), UiAxis::Y, false, ui_screen(viewport)));
            inside.ui_set_next_size(UiVec::ZERO);
            // Just opened: the date can be typed at once.
            let opened = overlay.frame == inside.with_ui(|ui| ui.memory.frame);
            let picked = UiCalendar::new(*date).show(&mut *inside, opened).value;
            if picked.changed || picked.picked {
                *date = picked.date;
                overlay.result = Some(UiOverlayResult::Date(picked.date));
                overlay.closed = picked.picked;
            }
            // Typed: the focus goes back to its button.
            if picked.picked && inside.ui_focus().is_some() {
                inside.ui_set_focus(Some(owner));
            }
        }
    }
    // A press out of it closes it (but not the one that opened it).
    if input.pressed && overlay.frame != ui.with_ui(|ui| ui.memory.frame) {
        let cursor = input.cursor.unwrap_or(Vec2::splat(-1.));
        if !rects.iter().any(|rect| contains(*rect, cursor)) && !contains(anchor, cursor) {
            overlay.closed = true;
        }
    }
}

/// The clicks, the wheel and the fingers don't go through the popup of `owner`, in `rect`.
fn cover<D: UiDrawer>(ui: &mut D, owner: UiID, rect: Rect2, viewport: Rect2) {
    let clip = ui.ui_clip_of(rect, ui_screen(viewport));
    ui.ui_interact(&UiAlloc { id: owner.child_hint(UiID::hash_hint("cover")), outer: rect, rect, clip, align: None }, UiSense { keep_focus: true, ..UiSense::COVER });
}

/// The whole viewport, in pixels.
pub(crate) fn ui_screen(viewport: Rect2) -> Rect2i {
    Rect2i::new(vec2i(viewport.pos.x.floor() as int, viewport.pos.y.floor() as int), vec2i(viewport.size.x.ceil() as int, viewport.size.y.ceil() as int))
}

/// The size of a popup list of `items`, at least `width` wide.
fn list_size<D: UiDrawer>(ui: &mut D, items: &[UiOverlayItem], width: float, style: &UiStyle) -> Vec2 {
    let padding = ui.ui_world(&UiVec::splat(style.padding));
    let item = ui.ui_world(&style.list.item);
    let line = ui.ui_world(&style.line);
    let (body, caption) = (ui.ui_world(&style.text.body), ui.ui_world(&style.text.caption));
    let mut widest: float = 0.;
    for entry in items.iter().filter(|entry| !entry.separator) {
        let label = ui.text_size(&entry.label, body).x;
        let shortcut = if entry.shortcut.is_empty() { 0. } else { ui.text_size(&entry.shortcut, caption).x + item };
        widest = widest.max(label + shortcut);
    }
    // A check mark on the left, an arrow on the right.
    let width = (widest + item * 2. + padding.x * 2.).max(width).max(ui.ui_world(&style.popup.width));
    vec2(width, list_offset(items, items.len(), "", item, line) + padding.y * 2.)
}
/// From the top of a list to its item `index`, with only the items that match `search`.
fn list_offset(items: &[UiOverlayItem], index: usize, search: &str, item: float, line: float) -> float {
    items.iter().take(index).filter(|entry| entry.matches(search)).map(|entry| if entry.separator { line * 5. } else { item }).sum()
}

/// A popup list, or one of its sub menus.
struct UiListLevel<'a> {
    items: &'a [UiOverlayItem],
    /// The items it is the sub menu of.
    path: &'a [usize],
    /// In pixels.
    rect: Rect2,
    selected: Option<usize>,
    /// Its item with its sub menu open.
    open: Option<usize>,
    current: Option<usize>,
    /// Shown at the top, in `search_height`, if it isn't empty.
    search: &'a str,
    search_height: float,
    scroll: float,
}
impl UiListLevel<'_> {
    /// Gives the item under the cursor, and if it is clicked.
    fn draw<D: UiDrawer>(&self, ui: &mut D, owner: UiID, style: &UiStyle) -> Option<(usize, bool)> {
        let rect = self.rect;
        let padding = ui.ui_world(&UiVec::splat(style.padding));
        let item_height = ui.ui_world(&style.list.item);
        let line = ui.ui_world(&style.line);
        let (body, caption) = (ui.ui_world(&style.text.body), ui.ui_world(&style.text.caption));
        let screen = ui.ui_current().clip;
        // The clicks and the wheel don't go through it.
        let id = list_id(owner, self.path);
        let clip = ui.ui_clip_of(rect, screen);
        let higher = padding.y * 2. + self.search_height + list_offset(self.items, self.items.len(), self.search, item_height, line) > rect.size.y + 0.5;
        let block = ui.ui_interact(&UiAlloc { id, outer: rect, rect, clip, align: None }, UiSense::COVER.with_pan(UiFingerAxes::new(false, higher)));
        ui.ui_paint(|theme, ui, style| theme.popup(ui, style, rect, None));
        let (left, wide) = (rect.pos.x + padding.x * 0.5, rect.size.x - padding.x);
        let text_y = |ui: &D, y: float| y + (item_height - ui.text_size("A", body).y) / 2.;

        // The text searched.
        if !self.search.is_empty() {
            let y = rect.pos.y + padding.y;
            let at = vec2(left + item_height, text_y(ui, y));
            let mut scope = ui.ui_clip(clip);
            scope.ui_paint(|theme, ui, style| {
                DrawWith::new(style.color.accent, DrawTextUpright::new(self.search, at, body)).draw_in(ui);
                let caret = at.x + ui.text_size(self.search, body).x + line;
                DrawWith::new(style.color.accent, Rect2::new(vec2(caret, y + item_height * 0.2), vec2(line, item_height * 0.6))).draw_in(ui);
                theme.separator(ui, style, Rect2::new(vec2(rect.pos.x + padding.x, y + item_height + line * 2.), vec2(rect.size.x - padding.x * 2., line)));
            });
        }

        let view = Rect2::new(rect.pos + vec2(0., padding.y + self.search_height), vec2(rect.size.x, (rect.size.y - padding.y * 2. - self.search_height).max(0.)));
        let clip = ui.ui_clip_of(view, clip);
        let mut ui = ui.ui_clip(clip);
        let ui = &mut *ui;
        let mut hot = None;
        let mut y = view.pos.y - self.scroll;
        for (index, entry) in self.items.iter().enumerate().filter(|(_, entry)| entry.matches(self.search)) {
            if entry.separator {
                let bar = Rect2::new(vec2(rect.pos.x + padding.x, y + line * 2.), vec2(rect.size.x - padding.x * 2., line));
                ui.ui_paint(|theme, ui, style| theme.separator(ui, style, bar));
                y += line * 5.;
                continue;
            }
            let row = Rect2::new(vec2(left, y), vec2(wide, item_height));
            let id = item_id(owner, self.path).child(index as u32);
            let alloc = UiAlloc { id, outer: row, rect: row, clip: ui.ui_clip_of(row, clip), align: None };
            y += item_height;
            if !alloc.is_visible() {
                continue;
            }
            // The arrows move in the list, not the focus.
            let interaction = ui.ui_interact(&alloc, UiSense { keep_focus: true, ..UiSense::BLOCK });
            if interaction.is_hot() || interaction.is_clicked() {
                hot = Some((index, interaction.is_clicked()));
            }
            let is_current = self.current == Some(index) && entry.enabled;
            let hover = ui.with_ui(|ui| ui.memory.animate(id, is_current as u8 as float, style.hover_time));
            let look = UiLook { hot: is_current, hover, active: interaction.look.active && entry.enabled, ..interaction.look };
            let highlighted = self.selected == Some(index) || self.open == Some(index);
            ui.ui_paint(|theme, ui, style| theme.list_item(ui, style, &look, row, highlighted));
            if let Some(checked) = entry.checked {
                let side = body * 0.7;
                let mark = Rect2::new(row.pos + Vec2::splat((item_height - side) / 2.), Vec2::splat(side));
                ui.ui_paint(|theme, ui, style| theme.checkbox(ui, style, &look, mark, if checked { 1. } else { 0. }));
            }
            let color = if entry.enabled { style.color.text } else { style.color.text_dim };
            let at = vec2(row.pos.x + item_height, text_y(ui, row.pos.y));
            ui.ui_paint(|_, ui, _| DrawWith::new(color, DrawTextUpright::new(&entry.label, at, body)).draw_in(ui));
            if !entry.shortcut.is_empty() {
                let width = ui.text_size(&entry.shortcut, caption).x;
                let caption_height = ui.text_size("A", caption).y;
                let right = row.pos.x + row.size.x - item_height * if entry.children.is_empty() { 0.4 } else { 1. } - width;
                ui.ui_paint(|_, ui, style| DrawWith::new(style.color.text_dim, DrawTextUpright::new(&entry.shortcut, vec2(right, row.pos.y + (item_height - caption_height) / 2.), caption)).draw_in(ui));
            }
            if !entry.children.is_empty() {
                let (c, h) = (vec2(row.pos.x + row.size.x - item_height * 0.5, row.center().y), item_height * 0.18);
                ui.ui_paint(|theme, ui, style| theme.arrow(ui, style, &look, [c + vec2(-h, -h * 1.3), c + vec2(-h, h * 1.3), c + vec2(h, 0.)]));
            }
        }
        // Where it is scrolled.
        let rows = y + self.scroll - view.pos.y;
        if rows > view.size.y + 1. {
            let bar = ui.ui_world(&UiVec::splat(style.scroll.bar)).x;
            let track = Rect2::new(vec2(view.pos.x + view.size.x - bar, view.pos.y), vec2(bar, view.size.y));
            let thumb = Rect2::new(track.pos + vec2(0., self.scroll / rows * view.size.y), vec2(bar, view.size.y * view.size.y / rows));
            ui.ui_paint(|theme, ui, style| theme.scrollbar(ui, style, &UiLook { hot: false, hover: 0., active: false, ..block.look }, track, thumb));
        }
        hot
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items() -> Vec<UiOverlayItem> {
        const RECENT: &[UiMenuItem] = &[UiMenuItem::new("Island"), UiMenuItem::new("Cave")];
        let items = [UiMenuItem::new("New"), UiMenuItem::SEPARATOR, UiMenuItem::new("Open").with_enabled(false), UiMenuItem::new("Recent").with_children(RECENT), UiMenuItem::new("Close")];
        items.iter().map(UiOverlayItem::from).collect()
    }

    #[test]
    fn the_arrows_move_in_a_menu() {
        let (items, mut nav, mut open) = (items(), UiListNav::default(), Vec::new());
        let mut press = |nav: &mut UiListNav, key: UiKeyPress| nav.key(&key, &items, None, &mut open);
        let (up, down) = (UiKeyPress::direction(UiDirection::Up), UiKeyPress::direction(UiDirection::Down));
        press(&mut nav, down.clone());
        assert_eq!(nav.current, [0]);
        // Over the separator and the disabled item. A menu isn't searched: a letter is a direction too.
        press(&mut nav, UiKeyPress { text: Some("s".into()), ..down.clone() });
        assert_eq!(nav.current, [3]);
        press(&mut nav, UiKeyPress::direction(UiDirection::Right));
        press(&mut nav, down.clone());
        assert_eq!(nav.current, [3, 1]);
        assert_eq!(press(&mut nav, UiKeyPress::key(KeyCode::Enter)), Some(vec![3, 1]));
        press(&mut nav, UiKeyPress::direction(UiDirection::Left));
        assert_eq!(nav.current, [3]);
        press(&mut nav, UiKeyPress::key(KeyCode::End));
        press(&mut nav, down);
        assert_eq!(nav.current, [0]);
        press(&mut nav, up);
        assert_eq!(nav.current, [4]);
        assert!(open.is_empty());
        // A menu isn't searched.
        assert_eq!(nav.key(&UiKeyPress::text("n"), &items, None, &mut open), None);
        assert_eq!(nav.current, [4]);
    }

    #[test]
    fn a_text_typed_searches_in_a_list() {
        let items = ["Linear", "Ease in", "Ease in out", "Bounce in"].map(|label| UiOverlayItem { label: label.into(), enabled: true, ..Default::default() });
        let (mut nav, mut open) = (UiListNav::search(Some(3)), Vec::new());
        let shown = |nav: &UiListNav| items.iter().filter(|item| item.matches(nav.text())).count();
        nav.key(&UiKeyPress::text("IN"), &items, Some(3), &mut open);
        assert_eq!((shown(&nav), &nav.current[..]), (4, &[0][..]));
        nav.key(&UiKeyPress::text(" "), &items, Some(3), &mut open);
        assert_eq!((shown(&nav), &nav.current[..]), (1, &[2][..]));
        assert_eq!(nav.key(&UiKeyPress::key(KeyCode::Enter), &items, Some(3), &mut open), Some(vec![2]));
        nav.key(&UiKeyPress::text("z"), &items, Some(3), &mut open);
        assert_eq!((shown(&nav), nav.key(&UiKeyPress::key(KeyCode::Enter), &items, Some(3), &mut open)), (0, None));
        // Without a text, back to the selected one.
        for _ in 0..4 {
            nav.key(&UiKeyPress::key(KeyCode::Backspace), &items, Some(3), &mut open);
        }
        assert_eq!((shown(&nav), &nav.current[..]), (4, &[3][..]));
    }
}
